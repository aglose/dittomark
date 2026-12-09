//! lint's `UnusedResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnusedResourceDetector.kt`, and the model it
//! drives, sdk-common's `com.android.ide.common.resources.usage.ResourceUsageModel` (with
//! `ResourceStore`, `ResourcesUtil.findUnusedResources`, `ResourceUrl`, `ResourceType`), and
//! lint-api's `ResourceReference` (what a code reference to a resource is).
//! Issues: UnusedResources, UnusedIds (off by default).
//!
//! lint builds a graph: every resource a file declares is a node, every `@type/name` inside the
//! declaration of another resource is an edge from that resource, and the manifest, code
//! (`R.type.name`) and a few special cases mark nodes reachable. What is declared and cannot be
//! reached from a reachable node is unused. A second pass then looks at the declarations of the
//! unused ones only: one that is suppressed there (`tools:ignore`, or a `<!--suppress Id -->`
//! comment on the line before) is kept, *and so is everything it refers to*; the others are
//! reported, once per module, at the declaration in the folder with the shortest name.
//!
//! greenlight's threads meet files in no order, and lint's model is in a few places sensitive to it
//! (a lookup finds only what was added before). So each file notes what lint would have done to
//! the model as a list of events, and `finish` replays them in the order lint visits files: the
//! manifest, then `res` folders and their files by name (`Project::lint_rank`), then code.
//!
//! Code. lint asks `ResourceReference.get` of every reference expression: a qualified name whose
//! last three parts are `R.type.name` is a resource reference without resolving anything (its
//! `asQualifiedPath` sees through parentheses around a receiver, not through calls, `this` or
//! `!!`); any other name counts only if it resolves to a field of an `R` class. On lint's command
//! line (a folder without a Gradle build) there is no `R` class to resolve to, so only those
//! qualified names count; a Kotlin import alias of an `R` field is one more quirk (used anywhere in
//! its file, it counts). In a Gradle build `R` resolves, so a field imported by name (Kotlin
//! `import a.R.string.x`, Java `import static`), a type of `R` imported (`import a.R.string`), an
//! alias of `R` and star imports of them count when the code uses them. Java sources (which the
//! engine lists but does not parse) are read here and scanned the same way. A name that resolves
//! to `android.R` is the framework's: `android.R.type.name`, or `R.type.name` in a file that
//! imports `android.R` (lint asks the SDK whether the field exists there; code that compiles only
//! names fields that do).
//!
//! What a project is. Run on a folder without a Gradle build file, the whole folder is one
//! application, as for lint's command line. In a Gradle build lint reports only for application
//! modules (`skip-libraries`), a module at a time, for one variant (`lintDebug`):
//! - a module is an application when the Gradle model says so (`Project::module_info`), or its
//!   `build.gradle.kts` assigns `applicationId` or names the plugin `com.android.application`;
//!   other modules (libraries, modules configured by convention plugins) are not reported on;
//! - the variant is `debug`: `main` and `debug` (`commonMain`, `androidMain` in a multiplatform
//!   module) are in it, and the tests' code counts as uses; `release` source sets are not, nor
//!   are the tests' resources. Other source sets (flavors, other build types) are the build's
//!   knowledge: their code and resources count as uses, their resources are not reported;
//! - with `checkDependencies = true` lint merges the models of the modules the application
//!   depends on: greenlight counts the uses in every module, and reports the resources of the modules
//!   reached through `project(":a:b")` dependencies whose directory is `a/b`.
//!
//! Each of these errs towards reporting less.
//!
//! Not seen, because greenlight does not read the files: the references lint finds inside `res/raw`
//! HTML, CSS, JavaScript and other non-XML files (`android_res/…` URLs, `href`/`src` file
//! names). Resources made by `resValue(…)` in a build script are not known either (lint reports
//! unused ones at the build file, once per component).
//!
//! Binding classes (`ActivityMainBinding`) stand for their layout: lint resolves the class and
//! checks that it extends `ViewDataBinding`/`ViewBinding`; greenlight goes by the name being written
//! anywhere in the module's Kotlin. For ids, lint marks the id named like a field read off a
//! binding object; greenlight, in a module that has binding classes, takes any `.name` in code.

use crate::engine::FileKind;
use crate::rules::prelude::*;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static UNUSED_RESOURCES: RuleMeta = RuleMeta {
    id: "UnusedResources",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_IDS: RuleMeta = RuleMeta {
    id: "UnusedIds",
    origin: Origin::Lint,
    set: "Performance",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNUSED_RESOURCES, &UNUSED_IDS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

// --- resource types, as `com.android.resources.ResourceType` ----------------------------------

/// `ResourceType.getName()` by index. The first 24 are the real types (the classes of `R`).
const TYPES: [&str; 30] = [
    "anim", "animator", "array", "attr", "bool", "color", "dimen", "drawable", "font", "fraction", "id", "integer", "interpolator", "layout", "menu",
    "mipmap", "navigation", "plurals", "raw", "string", "style", "styleable", "transition", "xml", "public", "_aapt", "overlayable", "item",
    "sample", "macro",
];
const ARRAY: u8 = 2;
const ATTR: u8 = 3;
const DRAWABLE: u8 = 7;
const FONT: u8 = 8;
const ID: u8 = 10;
const LAYOUT: u8 = 13;
const RAW: u8 = 18;
const STRING: u8 = 19;
const STYLE: u8 = 20;
const STYLEABLE: u8 = 21;
const XML: u8 = 23;
const PUBLIC: u8 = 24;
const OVERLAYABLE: u8 = 26;
const MACRO: u8 = 29;
const REAL_TYPES: usize = 24;

const AAPT_URI: &[u8] = b"http://schemas.android.com/aapt";

/// `ResourceType.fromClassName`: the name of a class of `R`.
fn type_from_class(name: &[u8]) -> Option<u8> {
    TYPES[..REAL_TYPES].iter().position(|t| t.as_bytes() == name).map(|i| i as u8)
}

/// `ResourceType.fromXmlValue`: the type part of `@type/name`. A styleable cannot be referenced.
fn type_from_value(name: &[u8]) -> Option<u8> {
    match name {
        b"declare-styleable" | b"styleable" => None,
        b"sample" => Some(28),
        b"_aapt" => Some(25),
        b"overlayable" => Some(OVERLAYABLE),
        b"macro" => Some(MACRO),
        _ => type_from_class(name),
    }
}

/// `ResourceType.fromXmlTag` without the `<item type=…>` case: the type an element of a values
/// file defines, from its local name.
fn type_from_tag(local: &[u8]) -> Option<u8> {
    match local {
        b"declare-styleable" => Some(STYLEABLE),
        b"public" => Some(PUBLIC),
        b"overlayable" => Some(OVERLAYABLE),
        b"macro" => Some(MACRO),
        b"string-array" | b"integer-array" => Some(ARRAY),
        b"styleable" => None,
        _ => type_from_class(local),
    }
}

/// The resource type the files of a folder are (`FolderTypeRelationship`): `None` for `values`
/// and for folders that are not resource folders, which lint skips.
fn folder_type(folder_type: &str) -> Option<u8> {
    match folder_type {
        "anim" | "animator" | "color" | "drawable" | "font" | "interpolator" | "layout" | "menu" | "mipmap" | "navigation" | "raw" | "transition"
        | "xml" => type_from_class(folder_type.as_bytes()),
        _ => None,
    }
}

// --- resource URLs ----------------------------------------------------------------------------

struct Url<'a> {
    ty: u8,
    name: &'a [u8],
    framework: bool,
    create: bool,
}

/// `ResourceUrl.parse(String)` (the shared `parse_ref`), with the type as a `ResourceType`.
fn parse_url(v: &[u8]) -> Option<Url<'_>> {
    let r = parse_ref(v)?;
    Some(Url { ty: type_from_value(r.ty)?, name: r.name, framework: r.is_framework(), create: r.create })
}

/// Guava's `Splitter.trimResults()`: `CharMatcher.whitespace()` off both ends.
fn guava_trim(t: &[u8]) -> &[u8] {
    let s = std::str::from_utf8(t).unwrap_or("");
    let ws = |c: char| {
        matches!(c, '\t'..='\r' | ' ' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
    };
    if s.len() != t.len() {
        return t;
    }
    s.trim_matches(ws).as_bytes()
}

/// `SdkUtils.isBitmapFile`.
fn is_bitmap(file_name: &str) -> bool {
    let lower = file_name.as_bytes();
    [".png", ".gif", ".jpeg", ".jpg", ".bmp", ".webp", ".avif"].iter().any(|ext| {
        lower.len() >= ext.len() && lower[lower.len() - ext.len()..].eq_ignore_ascii_case(ext.as_bytes())
    })
}

/// `SdkUtils.isServiceKey`: values that Google services' generated configuration files define.
fn is_service_key(name: &[u8]) -> bool {
    matches!(
        name,
        b"gcm_defaultSenderId"
            | b"google_app_id"
            | b"google_api_key"
            | b"google_storage_bucket"
            | b"ga_trackingID"
            | b"default_web_client_id"
            | b"firebase_database_url"
            | b"google_crash_reporting_api_key"
    )
}

/// A `tools:keep`/`tools:discard` pattern against a name, as `SdkUtils.globToRegexp` makes it:
/// `*` is any run of characters and, a quirk, `?` is one character *or none* (`.?`).
fn glob(pattern: &[u8], name: &[u8]) -> bool {
    match pattern.split_first() {
        None => name.is_empty(),
        Some((b'*', rest)) => (0..=name.len()).any(|i| glob(rest, &name[i..])),
        Some((b'?', rest)) => glob(rest, name) || (!name.is_empty() && glob(rest, &name[1..])),
        Some((c, rest)) => name.first() == Some(c) && glob(rest, &name[1..]),
    }
}

/// `Character.isJavaIdentifierPart` of the character that starts at `b[i]` (UTF-8).
fn ident_part_at(b: &[u8], i: usize) -> bool {
    let c = b[i];
    if c < 0x80 {
        return java::is_java_identifier_part(c as char);
    }
    let len = if c >= 0xf0 { 4 } else if c >= 0xe0 { 3 } else { 2 };
    b.get(i..i + len).and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.chars().next()).is_some_and(java::is_java_identifier_part)
}

// --- events -----------------------------------------------------------------------------------

/// What a file does to lint's model, in the order it does it. A fact's `n` is
/// `kind | type1 << 8 | type2 << 16 | flags << 24 | sequence << 32`; `a` and `b` are names.
const EVENT: u16 = 1;
/// A module's build script: `n` is `MODULE_*` bits.
const MODULE: u16 = 2;
/// A module's build script depends on `project(a)`.
const DEPENDENCY: u16 = 3;

/// Resource `type1`/`a` is declared here. Flags: `F_PUBLIC`, `F_REACHABLE`.
const DECLARE: u64 = 1;
/// Resource `type1`/`a` refers to `type2`/`b`.
const REFER: u64 = 2;
/// The same, but only if `type2`/`b` is already known to the model (lint's `getResource`).
const REFER_KNOWN: u64 = 3;
/// Resource `type1`/`a` is reachable. Flag `F_RESOLVED`: only where `R` resolves (Gradle).
const REACH: u64 = 4;
/// `tools:keep="a"`.
const KEEP: u64 = 5;
/// `tools:discard="a"`.
const DISCARD: u64 = 6;
/// Binding class `a` stands for layout `b`. Flag `F_DATA_BINDING`: a data binding layout, whose
/// class exists whatever the build says; otherwise only where view binding is on.
const BINDING: u64 = 7;
/// Kotlin code names `a`, which looks like a binding class.
const BINDING_USE: u64 = 8;

const F_PUBLIC: u64 = 1;
const F_REACHABLE: u64 = 2;
/// A code reference that lint makes by resolving a name to a field of `R`: in a Gradle build only.
const F_RESOLVED: u64 = 8;
const F_DATA_BINDING: u64 = 1;

const MODULE_APP: u64 = 1;
const MODULE_CHECK_DEPENDENCIES: u64 = 2;

/// A resource while its file is walked: type and name as a field of `R`.
struct Res<'a> {
    ty: u8,
    name: Cow<'a, [u8]>,
}

/// The walk of one XML document.
struct Walk<'s> {
    out: &'s mut Sink,
    seq: u64,
    values: bool,
    /// The document element is `<layout>`: a data binding layout.
    root_is_layout: bool,
    /// The document element is `<navigation>`.
    root_is_navigation: bool,
    /// The number lint gives the next resource inlined with `<aapt:attr>`.
    inlined: u32,
    watch_face: WatchFace,
}

/// Whether the document is one of Wear's Watch Face Format: `<WatchFaces>` or `<WatchFace>`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WatchFace {
    No,
    Shapes,
    Face,
}

impl Walk<'_> {
    #[allow(clippy::too_many_arguments)]
    fn event(&mut self, kind: u64, node: u32, off: u32, t1: u8, a: &[u8], t2: u8, b: &[u8], flags: u64) {
        self.seq += 1;
        self.out.fact(EVENT, node, off, a, b, b"", kind | (t1 as u64) << 8 | (t2 as u64) << 16 | flags << 24 | self.seq << 32);
    }

    fn refer(&mut self, off: u32, from: &Res, ty: u8, name: &[u8]) {
        self.event(REFER, u32::MAX, off, from.ty, &from.name, ty, &field_name(name), 0);
    }

    fn reach(&mut self, off: u32, ty: u8, name: &[u8]) {
        self.event(REACH, u32::MAX, off, ty, &field_name(name), 0, b"", 0);
    }

    /// `declareResource(type, name, node)` of lint's subclass of the model, in an XML file. The
    /// place is where the second pass would put the finding: the `name` attribute if the node is
    /// an element that has one, else the node. The fact is noted on the element, so the engine
    /// records the suppressions there (`tools:ignore`, `<!--suppress -->`, on it and around it)
    /// for the second pass.
    fn declare(&mut self, f: &XmlFile, e: u32, off: u32, ty: u8, name: &[u8], mut flags: u64) {
        if name.is_empty() {
            return;
        }
        if (ty == RAW && is_keep_file(f, name)) || (ty == XML && is_watch_face_entry(f, e)) {
            flags |= F_REACHABLE;
        }
        self.event(DECLARE, e, off, ty, &field_name(name), 0, b"", flags);
    }

    /// `recordManifestUsages`: every attribute value and every text that is a resource URL makes
    /// its resource reachable.
    fn manifest(&mut self, f: &XmlFile) {
        for e in f.elems() {
            let el = f.elem(e);
            for a in f.attrs(e) {
                if let Some(url) = parse_url(&f.value(a)) {
                    if !url.framework {
                        self.reach(a.value_start, url.ty, url.name);
                    }
                }
            }
            if el.content_end > el.open_end {
                // Text only: lint does not look inside CDATA here.
                for t in f.text_nodes(e).filter(|t| !t.cdata) {
                    if let Some(url) = parse_url(java_trim(&f.node_value(&t))) {
                        if !url.framework {
                            self.reach(t.start, url.ty, url.name);
                        }
                    }
                }
            }
        }
    }

    /// `recordResourceReferences(folderType, node, from)` for an element.
    fn element(&mut self, f: &XmlFile, e: u32, from: Option<&Res>) {
        let tag = f.name(e);
        let el = f.elem(e);
        if let Some(from) = from {
            // Resources inlined with `<aapt:attr>` (local name `attr` in the aapt namespace): aapt
            // names them after the file and a counter.
            if is_aapt_attr(f, e) {
                for _ in f.children(e) {
                    let mut name = from.name.to_vec();
                    name.push(b'_');
                    name.extend_from_slice(self.inlined.to_string().as_bytes());
                    self.inlined += 1;
                    self.event(REFER, u32::MAX, el.start, from.ty, &from.name, from.ty, &name, 0);
                }
            }
            let attrs = f.attrs(e);
            if attrs.iter().filter(|a| f.value(a).starts_with(b"@+")).count() > 1 {
                // More than one attribute may declare a resource: which declaration is the
                // first matters, and lint's DOM hands attributes out sorted by name.
                for a in f.attrs_lint_order(e) {
                    self.attribute(f, e, a, from);
                }
            } else {
                for a in attrs {
                    self.attribute(f, e, a, from);
                }
            }
            // Android Wear: <rawPathResId>name</rawPathResId> names a raw resource. A quirk: lint
            // looks the resource up (by the name as written) and so sees it only if it is already
            // in the model.
            if tag == b"rawPathResId" {
                let mut text = Vec::new();
                for t in f.text_nodes(e) {
                    text.extend_from_slice(&f.node_value(&t));
                }
                if !text.is_empty() {
                    self.event(REFER_KNOWN, u32::MAX, el.start, from.ty, &from.name, RAW, java_trim(&text), 0);
                }
            }
        } else {
            // Where nothing is being declared, only the shrinker's attributes are read
            // (`getAttributeNodeNS(TOOLS_URI, …)`).
            for local in [&b"keep"[..], b"discard"] {
                if let Some(a) = f.tools_attr(e, local) {
                    self.tools_attribute(f, e, a);
                }
            }
        }

        let mut definition: Option<Res> = None;
        if self.values {
            let local = match tag.iter().position(|&b| b == b':') {
                Some(i) => &tag[i + 1..],
                None => tag,
            };
            let mut ty = match local {
                b"eat-comment" => None,
                b"item" => f.value_of(e, b"type").filter(|t| !t.is_empty()).and_then(|t| type_from_class(&t)),
                _ => type_from_tag(local),
            };
            if let Some(t) = ty {
                let name_attr = f.attr(e, b"name");
                let name = name_attr.map(|a| f.value(a)).unwrap_or(Cow::Borrowed(b""));
                if name.is_empty() {
                    // A quirk: an element that would define a resource but has no name ends the
                    // walk of its subtree.
                    return;
                }
                let off = name_attr.map(|a| a.name_start).unwrap_or(el.start);
                if t == PUBLIC {
                    // <public type="string" name="x"/> declares the resource it publishes.
                    ty = f.value_of(e, b"type").filter(|t| !t.is_empty()).and_then(|t| type_from_value(&t));
                    if let Some(t) = ty {
                        self.declare(f, e, off, t, &name, F_PUBLIC);
                        definition = Some(Res { ty: t, name: Cow::Owned(field_name(&name).into_owned()) });
                    }
                } else {
                    self.declare(f, e, off, t, &name, 0);
                    definition = Some(Res { ty: t, name: Cow::Owned(field_name(&name).into_owned()) });
                }
            }
            let from = definition.as_ref().or(from);
            if ty == Some(STRING) {
                // Only the text of a string counts, not the markup inside it.
                for t in f.text_nodes(e) {
                    self.text(f, &t, from);
                }
                return;
            }
            if tag == b"style" {
                if let Some(def) = &definition {
                    self.style_parents(f, e, def);
                }
            }
            if tag == b"item" && definition.is_none() && f.parent(e).map(|p| f.name(p)) == Some(b"style") {
                // A style item naming its attribute with android:name (not `name`): the style
                // refers to that attr, if lint already knows both.
                if let Some(name) = f.attr_uri(e, ANDROID_URI, b"name").map(|a| f.value(a)) {
                    if !name.is_empty() && !name.starts_with(b"android:") {
                        let style = f.parent(e).unwrap();
                        let style_name = f.value_of(style, b"name").unwrap_or(Cow::Borrowed(b""));
                        if !style_name.is_empty() {
                            let style_res = Res { ty: STYLE, name: Cow::Owned(field_name(&style_name).into_owned()) };
                            self.event(REFER_KNOWN, u32::MAX, el.start, STYLE, &style_res.name, ATTR, &name, 0);
                            self.children(f, e, Some(&style_res));
                            return;
                        }
                    }
                }
            }
            self.children(f, e, from);
            return;
        }
        self.children(f, e, from);
    }

    /// The child nodes of an element in document order: elements, and (only as a reference from
    /// something) text and CDATA.
    fn children(&mut self, f: &XmlFile, e: u32, from: Option<&Res>) {
        let el = f.elem(e);
        if el.content_end <= el.open_end {
            return;
        }
        if from.is_none() {
            // Text counts only as a reference from something.
            if el.has_child_elems {
                for c in f.children(e) {
                    self.element(f, c, None);
                }
            }
            return;
        }
        let mut texts = f.text_nodes(e).peekable();
        if el.has_child_elems {
            for c in f.children(e) {
                let start = f.elem(c).start;
                while let Some(t) = texts.next_if(|t| t.start < start) {
                    self.text(f, &t, from);
                }
                self.element(f, c, from);
            }
        }
        for t in texts {
            self.text(f, &t, from);
        }
    }

    /// A text node: a resource URL, after the whole text went through `resourceNameToFieldName`
    /// (a quirk: so `@android:color/x` becomes `@android_color/x`, which is no URL at all).
    fn text(&mut self, f: &XmlFile, n: &TextNode, from: Option<&Res>) {
        let Some(from) = from else { return };
        let value = f.node_value(n);
        let t = java_trim(&value);
        if !matches!(t.first(), Some(b'@' | b'?')) {
            return;
        }
        let t = field_name(t);
        if let Some(url) = parse_url(&t) {
            if !url.framework {
                self.event(REFER, u32::MAX, n.start, from.ty, &from.name, url.ty, url.name, 0);
            }
        }
    }

    /// `recordToolsAttributes`: an attribute in the tools namespace, by its local name.
    fn tools_attribute(&mut self, f: &XmlFile, e: u32, a: &Attr) {
        if f.attr_ns_uri(e, a) != Some(TOOLS_URI) {
            return;
        }
        let kind = match f.dom_local_name(a) {
            Some(b"keep") => KEEP,
            Some(b"discard") => DISCARD,
            _ => return,
        };
        self.event(kind, u32::MAX, a.name_start, 0, &f.value(a), 0, b"", 0);
    }

    /// One attribute of an element inside the declaration of `from`.
    fn attribute(&mut self, f: &XmlFile, e: u32, a: &Attr, from: &Res) {
        // tools:keep and tools:discard are noted, and then the attribute is read like any other:
        // `tools:text="@string/x"` is a use of the string.
        self.tools_attribute(f, e, a);
        let v = f.value(a);
        let Some(&first) = v.first() else { return };
        if first != b'@' && first != b'?' {
            if f.dom_local_name(a) == Some(b"constraint_referenced_ids") {
                for id in v.split(|&b| b == b',') {
                    let id = guava_trim(id);
                    if !id.is_empty() {
                        // `addResource(ID, id)`: the name as written, not a field name.
                        self.event(REACH, u32::MAX, a.value_start, ID, id, 0, b"", 0);
                    }
                }
            } else if self.watch_face != WatchFace::No {
                self.watch_face_attribute(f, a, &v, from);
            }
            return;
        }
        match parse_url(&v) {
            Some(url) if !url.framework => {
                if url.create {
                    let is_id = f.dom_local_name(a) == Some(b"id");
                    if is_id && (self.root_is_layout || (self.root_is_navigation && f.name(e) == b"action")) {
                        // The ids of a data binding layout are fields of its binding class, and
                        // those of navigation actions are used by generated code: reachable, and
                        // (not being declared) never reported.
                        self.reach(a.value_start, url.ty, url.name);
                    } else {
                        self.declare(f, e, a.name_start, url.ty, url.name, 0);
                        if !is_id || f.attr_ns_uri(e, a) != Some(ANDROID_URI) {
                            // `@+id/x` anywhere but in android:id is also a use of the id.
                            self.refer(a.value_start, from, url.ty, url.name);
                        } else if matches!(f.name(e), b"fragment" | b"androidx.fragment.app.FragmentContainerView") {
                            self.reach(a.value_start, url.ty, url.name);
                        }
                    }
                } else {
                    self.refer(a.value_start, from, url.ty, url.name);
                }
            }
            _ => {
                if v.starts_with(b"@{") || v.starts_with(b"@={") {
                    self.binding_expression(f, e, a, &v, from);
                }
            }
        }
    }

    /// Wear's Watch Face Format names resources bare, without `@type/`: in `<WatchFaces>`
    /// (`res/xml/watch_face_shapes.xml`) a `file` is a raw resource; in a `<WatchFace>` document
    /// `resource`, `icon` and `defaultImageResource` are drawables (unless an `[expression]`),
    /// `family` a font (unless `SYNC_TO_DEVICE`), `displayName` and `screenReaderText` strings.
    fn watch_face_attribute(&mut self, f: &XmlFile, a: &Attr, value: &[u8], from: &Res) {
        let v = java_trim(value);
        let name = f.local(a);
        // `ResourceUrl.isValidName`: a Java identifier, dots allowed after the first character.
        let valid = |n: &[u8]| match n.split_first() {
            Some((&c, rest)) => {
                (c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80) && (0..rest.len()).all(|i| rest[i] == b'.' || rest[i] >= 0x80 || ident_part_at(rest, i))
            }
            None => false,
        };
        if self.watch_face == WatchFace::Shapes {
            if name == b"file" && valid(v) {
                self.refer(a.value_start, from, RAW, v);
            }
            return;
        }
        if v.is_empty() {
            return;
        }
        if matches!(name, b"resource" | b"icon" | b"defaultImageResource") && !v.starts_with(b"[") {
            self.refer(a.value_start, from, DRAWABLE, v);
        } else if name == b"family" && v != b"SYNC_TO_DEVICE" {
            self.refer(a.value_start, from, FONT, v);
        } else if matches!(name, b"displayName" | b"screenReaderText") && valid(&field_name(v)) {
            self.refer(a.value_start, from, STRING, v);
        }
    }

    /// A data binding expression: the `@type/name` and `R.type.name` inside it.
    fn binding_expression(&mut self, f: &XmlFile, e: u32, a: &Attr, v: &[u8], from: &Res) {
        let n = v.len();
        let skip = if v.starts_with(b"@={") { 3 } else { 2 };
        let mut i = skip;
        while let Some(at) = v[i.min(n)..].iter().position(|&b| b == b'@').map(|p| p + i) {
            let mut end = at + 1;
            while end < n && (ident_part_at(v, end) || matches!(v[end], b'_' | b'.' | b'/' | b'+')) {
                end += 1;
            }
            if let Some(url) = parse_url(&v[at..end]) {
                if !url.framework {
                    if url.create {
                        self.declare(f, e, a.name_start, url.ty, url.name, 0);
                    }
                    self.refer(a.value_start, from, url.ty, url.name);
                }
            }
            i = end;
        }
        let mut i = skip;
        while let Some(at) = find(v, i, b"R.") {
            let mut end = at + 2;
            if ident_part_at(v, at - 1) {
                i = at + 2;
                continue;
            }
            while end < n && (ident_part_at(v, end) || v[end] == b'.') {
                end += 1;
            }
            let mut parts = v[at + 2..end].split(|&b| b == b'.');
            // Java's split drops trailing empty strings.
            let (ty, name, rest) = (parts.next(), parts.next(), parts.all(|p| p.is_empty()));
            if let (Some(ty), Some(name), true) = (ty, name, rest) {
                if !name.is_empty() {
                    if let Some(ty) = type_from_class(ty) {
                        self.refer(a.value_start, from, ty, name);
                    }
                }
            }
            i = end;
        }
    }

    /// What a `<style>` inherits from: its `parent`, or without one the styles its dotted name
    /// starts with. A quirk: lint cuts the name at each `_` once the dots have become `_`, so
    /// `Widget_Big.Bold` has the parents `Widget_Big` *and* `Widget`.
    fn style_parents(&mut self, f: &XmlFile, e: u32, def: &Res) {
        let off = f.elem(e).start;
        if let Some(parent) = f.value_of(e, b"parent") {
            if parent.is_empty() || parent.starts_with(b"@android:style/") || parent.starts_with(b"android:") {
                return;
            }
            let mut url: Vec<u8> = Vec::with_capacity(parent.len() + 7);
            if !parent.starts_with(b"@style/") {
                url.extend_from_slice(if parent.starts_with(b"style/") { b"@" } else { b"@style/" });
            }
            url.extend_from_slice(&parent);
            let url = field_name(&url);
            if let Some(u) = parse_url(&url) {
                if !u.framework {
                    self.event(REFER, u32::MAX, off, def.ty, &def.name, u.ty, &field_name(u.name), 0);
                }
            }
        } else {
            let mut name: &[u8] = &def.name;
            while let Some(i) = name.iter().rposition(|&b| b == b'_') {
                name = &name[..i];
                if !name.is_empty() {
                    self.event(REFER, u32::MAX, off, def.ty, &def.name, STYLE, name, 0);
                }
            }
        }
    }
}

fn find(hay: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from >= hay.len() {
        return None;
    }
    hay[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// An element whose local name is `attr` in the aapt namespace (`<aapt:attr>`, whatever prefix).
fn is_aapt_attr(f: &XmlFile, e: u32) -> bool {
    let tag = f.name(e);
    let (prefix, local) = match tag.iter().position(|&b| b == b':') {
        Some(i) => (&tag[..i], &tag[i + 1..]),
        None => (&tag[..0], tag),
    };
    local == b"attr" && f.ns_uri(e, prefix) == Some(AAPT_URI)
}

/// lint leaves alone a raw resource that is the shrinker's keep file: one named `keep`, or one
/// declared in a document whose root has no child node and whose attributes, in the order of
/// lint's DOM (sorted by name), reach a `…shrinkMode`, `…discard` or `…keep` among the tools
/// ones before any other: an attribute whose name starts with neither `xmlns:` nor `tools` (a
/// quirk: no colon) and that is not in the tools namespace ends the search with "no". So
/// `<resources version="1" tools:keep="…"/>` is a keep file and `<resources a="1"
/// tools:keep="…"/>` is not.
fn is_keep_file(f: &XmlFile, name: &[u8]) -> bool {
    if name == b"keep" {
        return true;
    }
    let Some(root) = f.root() else { return false };
    let el = f.elem(root);
    if el.content_end > el.open_end {
        return false;
    }
    for a in f.attrs_lint_order(root) {
        let n = f.attr_name(a);
        if !n.starts_with(b"xmlns:") && !n.starts_with(b"tools") && f.attr_ns_uri(root, a) != Some(TOOLS_URI) {
            return false;
        }
        if n.ends_with(b"shrinkMode") || n.ends_with(b"discard") || n.ends_with(b"keep") {
            return true;
        }
    }
    false
}

/// Wear OS reads `res/xml/watch_face_info.xml` (`<WatchFaceInfo>`) and `watch_face_shapes.xml`
/// (`<WatchFaces>`) by name: an `xml` resource declared in one is used.
fn is_watch_face_entry(f: &XmlFile, e: u32) -> bool {
    let file = f.path.rsplit('/').next().unwrap_or("");
    let tag = match file {
        "watch_face_info.xml" => &b"WatchFaceInfo"[..],
        "watch_face_shapes.xml" => &b"WatchFaces"[..],
        _ => return false,
    };
    f.root().map(|r| f.name(r)) == Some(tag) || f.name(e) == tag
}

/// `String.toClassName("Binding")` of the detector, copied from data binding: the parts between
/// `_` and `-`, each capitalised.
fn binding_class(resource: &str) -> Vec<u8> {
    let mut parts: Vec<&str> = resource.split(['_', '-']).collect();
    while parts.last() == Some(&"") {
        parts.pop();
    }
    let mut out = Vec::with_capacity(resource.len() + 7);
    for p in parts {
        let mut chars = p.chars();
        if let Some(c) = chars.next() {
            let mut buf = [0u8; 4];
            for u in c.to_uppercase() {
                out.extend_from_slice(u.encode_utf8(&mut buf).as_bytes());
            }
            out.extend_from_slice(chars.as_str().as_bytes());
        }
    }
    out.extend_from_slice(b"Binding");
    out
}

// --- references in code -------------------------------------------------------------------------

/// What a token is to a qualified name, in either language.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Pk {
    Ident,
    /// `.` or Kotlin's `?.`.
    Dot,
    LPar,
    RPar,
    /// A token after which `(` starts arguments: `]`, `this`, `super`, a closing quote.
    CallPrev,
    Other,
}

/// A qualified name `q.….X.s1[.s2]` around the receiver token `X` at `i`, as `asQualifiedPath`
/// reads one: the receivers may be wrapped in parentheses (`(R).string.x`, `(a.R.string).x`),
/// but every part is a simple name: no call, `this`, `!!` or indexing in it.
struct QualifiedPath {
    /// The selectors after the receiver (`s2` is `s1` when there is one).
    s1: usize,
    s2: usize,
    /// How many names come before the receiver, and the first of them.
    qualifiers: usize,
    first: usize,
}

/// `selectors` is 1 or 2. `call_after(i)`: the token after `i` starts the arguments of a call to
/// it (then the last selector is a call and the whole is no qualified name).
fn qualified_path(len: usize, kind: &dyn Fn(usize) -> Pk, call_after: &dyn Fn(usize) -> bool, i: usize, selectors: usize) -> Option<QualifiedPath> {
    let mut j = i + 1;
    let mut closes = 0;
    let mut sel = [0usize; 2];
    for s in sel.iter_mut().take(selectors) {
        while j < len && kind(j) == Pk::RPar {
            closes += 1;
            j += 1;
        }
        if j + 1 >= len || kind(j) != Pk::Dot || kind(j + 1) != Pk::Ident {
            return None;
        }
        *s = j + 1;
        j += 2;
    }
    let last = sel[selectors - 1];
    if call_after(last) {
        return None;
    }
    let mut p = i;
    let mut qualifiers = 0;
    while p >= 1 && kind(p - 1) == Pk::Dot {
        let mut q = p - 1;
        while q >= 1 && kind(q - 1) == Pk::RPar {
            closes += 1;
            q -= 1;
        }
        if q == 0 || kind(q - 1) != Pk::Ident {
            return None;
        }
        p = q - 1;
        qualifiers += 1;
    }
    let first = p;
    // The parentheses that close after a receiver open in front of the name.
    let mut opens = 0;
    while opens < closes && p >= 1 && kind(p - 1) == Pk::LPar {
        opens += 1;
        p -= 1;
    }
    if opens < closes {
        return None;
    }
    if closes > 0 && p >= 1 && matches!(kind(p - 1), Pk::Ident | Pk::RPar | Pk::CallPrev) {
        // `f(R).string.x`: those are a call's parentheses.
        return None;
    }
    Some(QualifiedPath { s1: sel[0], s2: sel[selectors - 1], qualifiers, first })
}

/// What a file imports from an `R` class, for the references that lint makes by resolving.
#[derive(Default)]
struct RImports<'a> {
    /// `import a.R as X`: the alias, and whether it is `android.R`.
    aliases: Vec<(&'a [u8], bool)>,
    /// `import android.R`.
    android_r: bool,
    /// `import a.R.*` (Java `import a.R.*;`, `import static a.R.*;`).
    star_r: bool,
    /// `import a.R.string [as S]`: the name it goes by, the type.
    types: Vec<(&'a [u8], u8)>,
    /// `import a.R.string.*`.
    star_types: Vec<u8>,
    /// `import a.R.string.x [as A]`: the name it goes by, the type, the field, whether aliased.
    fields: Vec<(&'a [u8], u8, &'a [u8], bool)>,
}

impl<'a> RImports<'a> {
    fn is_empty(&self) -> bool {
        self.aliases.is_empty() && !self.star_r && self.types.is_empty() && self.star_types.is_empty() && self.fields.is_empty()
    }

    /// One import: the dotted path, whether it ends in `.*`, its alias.
    fn add(&mut self, path: &'a [u8], star: bool, alias: Option<&'a [u8]>) {
        let mut segs: [&[u8]; 4] = [b""; 4];
        let mut count = 0;
        for s in path.rsplit(|&b| b == b'.') {
            if count == 4 {
                break;
            }
            segs[count] = s.trim_ascii();
            count += 1;
        }
        // segs[0] is the last segment.
        let Some(r) = (0..count.min(3)).find(|&k| segs[k] == b"R") else { return };
        // The package: what comes before `R`.
        let r_start = path.len() - path.rsplit(|&b| b == b'.').take(r + 1).map(|s| s.len() + 1).sum::<usize>() + 1;
        let package = if r_start >= 1 { path[..r_start - 1].trim_ascii() } else { b"" };
        let android = package == b"android";
        match r {
            0 if star => self.star_r |= !android,
            0 => match alias {
                Some(a) => self.aliases.push((a, android)),
                None => self.android_r |= android,
            },
            1 if !android => {
                if let Some(ty) = type_from_class(segs[0]) {
                    if star {
                        self.star_types.push(ty);
                    } else {
                        self.types.push((alias.unwrap_or(segs[0]), ty));
                    }
                }
            }
            2 if !android && !star => {
                if let Some(ty) = type_from_class(segs[1]) {
                    self.fields.push((alias.unwrap_or(segs[0]), ty, segs[0], alias.is_some()));
                }
            }
            _ => {}
        }
    }
}

/// The references to resources in a file's code from `start` on: `each(type, name, resolved,
/// token)`, where `resolved` says lint makes it only by resolving a name to `R` (Gradle builds).
fn code_refs<'a>(
    len: usize,
    start: usize,
    kind: &dyn Fn(usize) -> Pk,
    text: &dyn Fn(usize) -> &'a [u8],
    call_after: &dyn Fn(usize) -> bool,
    imports: &RImports<'a>,
    each: &mut dyn FnMut(u8, &'a [u8], bool, usize),
) {
    let resolving = !imports.is_empty();
    for i in start..len {
        if kind(i) != Pk::Ident {
            continue;
        }
        let name = text(i);
        if name == b"R" {
            let Some(p) = qualified_path(len, kind, call_after, i, 2) else { continue };
            // The package is what comes before `R`: `android` is the framework's. So is a plain
            // `R` where the file imports `android.R`.
            let framework = if p.qualifiers == 0 { imports.android_r } else { p.qualifiers == 1 && text(p.first) == b"android" };
            if framework {
                continue;
            }
            if let Some(ty) = type_from_class(text(p.s1)) {
                each(ty, text(p.s2), false, i);
            }
            continue;
        }
        if !resolving || (i >= 1 && kind(i - 1) == Pk::Dot) {
            continue;
        }
        // A simple name that resolves to `R`, one of its classes or one of its fields.
        if let Some(&(_, android)) = imports.aliases.iter().find(|(a, _)| *a == name) {
            if let Some(p) = qualified_path(len, kind, call_after, i, 2) {
                if !android {
                    if let Some(ty) = type_from_class(text(p.s1)) {
                        each(ty, text(p.s2), true, i);
                    }
                }
            }
            continue;
        }
        let class = imports.types.iter().find(|(local, _)| *local == name).map(|&(_, ty)| ty).or_else(|| if imports.star_r { type_from_class(name) } else { None });
        if let Some(ty) = class {
            if let Some(p) = qualified_path(len, kind, call_after, i, 1) {
                each(ty, text(p.s1), true, i);
                continue;
            }
        }
        for &(local, ty, field, aliased) in &imports.fields {
            if local == name {
                // A quirk of lint's command line, where `R` does not resolve: an alias of a field
                // of `R` still counts.
                each(ty, field, !aliased, i);
            }
        }
        for &ty in &imports.star_types {
            each(ty, name, true, i);
        }
    }
}

fn kt_kind(f: &KtFile, i: usize) -> Pk {
    match f.toks()[i].kind {
        T::Ident => Pk::Ident,
        T::Dot | T::SafeAccess => Pk::Dot,
        T::LPar => Pk::LPar,
        T::RPar => Pk::RPar,
        T::RBracket | T::This | T::Super | T::CloseQuote => Pk::CallPrev,
        _ => Pk::Other,
    }
}

// --- Java -------------------------------------------------------------------------------------

/// A Java token, as far as qualified names go.
#[derive(Clone, Copy)]
struct JTok {
    kind: Pk,
    start: u32,
    end: u32,
    /// `;` or `*`, which import declarations need.
    punct: u8,
}

/// Java's tokens, without comments, string, text block, character and number literals. Unicode
/// escapes are translated first, as the Java compiler does (`R.string.a_b` is `a_b`).
fn java_tokens(src: &[u8], buf: &mut Vec<u8>, toks: &mut Vec<JTok>) {
    buf.clear();
    toks.clear();
    unicode_unescape(src, buf);
    let s = &buf[..];
    let n = s.len();
    let mut i = 0;
    while i < n {
        let c = s[i];
        match c {
            b' ' | b'\t' | b'\n' | b'\r' | 0x0c => i += 1,
            b'/' if s.get(i + 1) == Some(&b'/') => {
                i = s[i..].iter().position(|&b| b == b'\n' || b == b'\r').map_or(n, |p| i + p);
            }
            b'/' if s.get(i + 1) == Some(&b'*') => {
                i = find(s, i + 2, b"*/").map_or(n, |p| p + 2);
            }
            b'"' if s[i..].starts_with(b"\"\"\"") => {
                let mut j = i + 3;
                while j < n && !s[j..].starts_with(b"\"\"\"") {
                    j += if s[j] == b'\\' { 2 } else { 1 };
                }
                i = (j + 3).min(n);
            }
            b'"' | b'\'' => {
                let mut j = i + 1;
                while j < n && s[j] != c && s[j] != b'\n' {
                    j += if s[j] == b'\\' { 2 } else { 1 };
                }
                i = (j + 1).min(n);
            }
            b'0'..=b'9' => {
                i += 1;
                while i < n && (s[i].is_ascii_alphanumeric() || s[i] == b'_' || (s[i] == b'.' && s.get(i + 1).is_some_and(|d| d.is_ascii_digit())) || (matches!(s[i], b'+' | b'-') && matches!(s[i - 1], b'e' | b'E' | b'p' | b'P'))) {
                    i += 1;
                }
                toks.push(JTok { kind: Pk::Other, start: i as u32, end: i as u32, punct: 0 });
            }
            b'.' if s.get(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                i += 1;
                while i < n && (s[i].is_ascii_alphanumeric() || s[i] == b'_') {
                    i += 1;
                }
                toks.push(JTok { kind: Pk::Other, start: i as u32, end: i as u32, punct: 0 });
            }
            _ if c >= 0x80 || c == b'_' || c == b'$' || c.is_ascii_alphabetic() => {
                let start = i;
                while i < n && (s[i] >= 0x80 || ident_part_at(s, i)) {
                    i += 1;
                }
                let word = &s[start..i];
                let kind = if word == b"this" || word == b"super" { Pk::CallPrev } else { Pk::Ident };
                toks.push(JTok { kind, start: start as u32, end: i as u32, punct: 0 });
            }
            _ => {
                let kind = match c {
                    b'.' => Pk::Dot,
                    b'(' => Pk::LPar,
                    b')' => Pk::RPar,
                    b']' => Pk::CallPrev,
                    _ => Pk::Other,
                };
                toks.push(JTok { kind, start: i as u32, end: i as u32 + 1, punct: if c == b';' || c == b'*' { c } else { 0 } });
                i += 1;
            }
        }
    }
}

/// Java's translation of `\uXXXX` escapes (a backslash preceded by an even number of backslashes;
/// any number of `u`s).
fn unicode_unescape(src: &[u8], out: &mut Vec<u8>) {
    if find(src, 0, b"\\u").is_none() {
        out.extend_from_slice(src);
        return;
    }
    let mut i = 0;
    let mut backslashes = 0;
    while i < src.len() {
        let b = src[i];
        if b == b'\\' && backslashes % 2 == 0 && src.get(i + 1) == Some(&b'u') {
            let mut j = i + 1;
            while src.get(j) == Some(&b'u') {
                j += 1;
            }
            let hex = src.get(j..j + 4).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32);
            if let Some(c) = hex {
                let mut tmp = [0u8; 4];
                out.extend_from_slice(c.encode_utf8(&mut tmp).as_bytes());
                i = j + 4;
                backslashes = 0;
                continue;
            }
        }
        backslashes = if b == b'\\' { backslashes + 1 } else { 0 };
        out.push(b);
        i += 1;
    }
}

/// The resource references in a Java file: `each(type, name, resolved)`.
fn java_refs(src: &[u8], buf: &mut Vec<u8>, toks: &mut Vec<JTok>, each: &mut dyn FnMut(u8, &[u8], bool)) {
    java_tokens(src, buf, toks);
    let s = &buf[..];
    let toks = &toks[..];
    let text = |i: usize| &s[toks[i].start as usize..toks[i].end as usize];
    // The package and import declarations: `import [static] a.b.c[.*];`.
    let mut imports = RImports::default();
    let mut at = 0;
    while at < toks.len() && toks[at].kind == Pk::Ident && matches!(text(at), b"package" | b"import") {
        let is_import = text(at) == b"import";
        let mut j = at + 1;
        if j < toks.len() && toks[j].kind == Pk::Ident && text(j) == b"static" {
            j += 1;
        }
        let first = j;
        let mut star = false;
        while j < toks.len() && toks[j].punct != b';' {
            star |= toks[j].punct == b'*';
            j += 1;
        }
        if is_import && first < j {
            let last = if star { j.saturating_sub(3) } else { j - 1 };
            if last >= first && last < toks.len() {
                imports.add(&s[toks[first].start as usize..toks[last].end as usize], star, None);
            }
        }
        at = j + 1;
    }
    let kind = |i: usize| toks[i].kind;
    let call_after = |i: usize| i + 1 < toks.len() && toks[i + 1].kind == Pk::LPar;
    code_refs(toks.len(), at.min(toks.len()), &kind, &text, &call_after, &imports, &mut |ty, name, resolved, _| each(ty, name, resolved));
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    // --- XML ------------------------------------------------------------------------------

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_XML
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        // lint skips documents without a root element.
        let Some(root) = f.root() else { return };
        let mut w = Walk { out, seq: 0, values: false, root_is_layout: false, root_is_navigation: false, inlined: 1, watch_face: WatchFace::No };
        if f.kind == XmlKind::Manifest {
            w.manifest(f);
            return;
        }
        let file_name = f.path.rsplit('/').next().unwrap_or("");
        let folder = split_folder(f.folder()).0;
        if folder == "values" {
            // Google Analytics' configuration file is read by name, not through R.
            if file_name == "analytics.xml" {
                return;
            }
            w.values = true;
            w.element(f, root, None);
            return;
        }
        let Some(ty) = folder_type(folder) else { return };
        let root_tag = f.name(root);
        w.root_is_layout = root_tag == b"layout";
        w.root_is_navigation = root_tag == b"navigation";
        w.watch_face = match root_tag {
            b"WatchFaces" => WatchFace::Shapes,
            b"WatchFace" => WatchFace::Face,
            _ => WatchFace::No,
        };
        // The file is a resource: found, if unused, at its root element, or (a quirk of asking
        // any declaring node for its `name` attribute first) at the root's attribute `name`.
        let name = resource_name(file_name).as_bytes();
        let off = f.attr(root, b"name").map(|a| a.name_start).unwrap_or(f.elem(root).start);
        w.declare(f, root, off, ty, name, 0);
        let from = Res { ty, name: field_name(name) };
        w.element(f, root, Some(&from));
        if ty == XML {
            // `android_res/type/name` anywhere in the text of an xml resource is a use.
            let mut i = 0;
            while let Some(at) = find(f.src, i, b"android_res/") {
                let begin = at + 12;
                if let Some(len) = (begin..f.src.len()).position(|k| f.src[k] != b'/' && !ident_part_at(f.src, k) && f.src[k] < 0x80) {
                    let mut url = Vec::with_capacity(len + 1);
                    url.push(b'@');
                    url.extend_from_slice(&f.src[begin..begin + len]);
                    if let Some(u) = parse_url(&url) {
                        if !u.framework {
                            w.reach(at as u32, u.ty, u.name);
                        }
                    }
                }
                i = begin;
            }
        }
        if ty == LAYOUT {
            // The binding class of the layout. The resource name is the file's up to its first dot.
            let resource = match file_name.find('.') {
                Some(i) if i > 0 => &file_name[..i],
                _ => file_name,
            };
            if w.root_is_layout {
                // <data class="com.example.Custom"> names the class; the first <data> that has one.
                let custom = f.children(root).filter(|&c| f.name(c) == b"data").filter_map(|c| f.value_of(c, b"class")).find(|c| !c.is_empty());
                let custom = custom.as_deref().map(|c| &c[c.iter().rposition(|&b| b == b'.').map(|i| i + 1).unwrap_or(0)..]);
                match custom {
                    Some(class) if class.ends_with(b"Binding") => w.event(BINDING, u32::MAX, 0, 0, class, 0, resource.as_bytes(), F_DATA_BINDING),
                    // A class of any other name: greenlight only notes the names in code that end in
                    // `Binding`, so it takes this one as used.
                    Some(_) => w.reach(0, LAYOUT, resource.as_bytes()),
                    None => w.event(BINDING, u32::MAX, 0, 0, &binding_class(resource), 0, resource.as_bytes(), F_DATA_BINDING),
                }
            } else if f.tools_attr(root, b"viewBindingIgnore").map(|a| f.value(a)).as_deref() != Some(b"true") {
                w.event(BINDING, u32::MAX, 0, 0, &binding_class(resource), 0, resource.as_bytes(), 0);
            }
        }
    }

    // --- Kotlin ---------------------------------------------------------------------------

    fn wants_kt_file(&self) -> bool {
        true
    }

    /// The references lint's `ResourceReference` finds in the file's code (see the header), and
    /// the names that look like binding classes.
    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let toks = f.toks();
        let n = toks.len();
        for (i, t) in toks.iter().enumerate() {
            if t.kind == T::Ident {
                let text = t.text(f.src);
                if text.len() > 7 && text.ends_with(b"Binding") {
                    out.fact(EVENT, u32::MAX, t.start, text, b"", b"", BINDING_USE | (i as u64) << 32);
                }
            }
        }
        let mut r_imports = RImports::default();
        for imp in imports(f) {
            r_imports.add(imp.path, imp.star, imp.alias);
        }
        // Imports are not expressions: the code starts after them.
        let start = f.tree.child(0, K::ImportList).map_or(0, |l| f.tok_range(l).end as usize);
        let kind = |i: usize| kt_kind(f, i);
        let text = |i: usize| {
            let t = toks[i].text(f.src);
            if t.len() > 2 && t[0] == b'`' {
                &t[1..t.len() - 1]
            } else {
                t
            }
        };
        // `x(…)` is a call when `(` is on the same line.
        let call_after = |i: usize| i + 1 < n && toks[i + 1].kind == T::LPar && !f.src[toks[i].end as usize..toks[i + 1].start as usize].contains(&b'\n');
        code_refs(n, start, &kind, &text, &call_after, &r_imports, &mut |ty, name, resolved, i| {
            let flags = if resolved { F_RESOLVED } else { 0 };
            out.fact(EVENT, u32::MAX, toks[i].start, name, b"", b"", REACH | (ty as u64) << 8 | flags << 24 | (i as u64) << 32);
        });
    }

    // --- Gradle ---------------------------------------------------------------------------

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::File, K::Call]
    }

    /// What kind of module a build script makes, as far as the script itself says.
    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !(f.path == "build.gradle.kts" || f.path.ends_with("/build.gradle.kts")) {
            return;
        }
        if f.tree.k(n) == K::Call {
            if callee_name(f, n) == Some(b"project") {
                if let Some(path) = main_dependency(f, n) {
                    out.fact(DEPENDENCY, u32::MAX, f.span(n).0, path, b"", b"", 0);
                }
            }
            return;
        }
        let toks = f.toks();
        let n = toks.len();
        let mut flags = 0;
        for i in 0..n {
            let t = toks[i];
            match t.kind {
                T::Ident => {
                    let text = t.text(f.src);
                    let next = if i + 1 < n { toks[i + 1].kind } else { T::Eof };
                    if text == b"applicationId" && next == T::Eq {
                        flags |= MODULE_APP;
                    } else if (text == b"checkDependencies" || text == b"isCheckDependencies") && next == T::Eq && i + 2 < n && toks[i + 2].kind == T::True {
                        flags |= MODULE_CHECK_DEPENDENCIES;
                    }
                }
                T::StrPart if i >= 1 && i + 1 < n && toks[i - 1].kind == T::OpenQuote && toks[i + 1].kind == T::CloseQuote => {
                    let text = t.text(f.src);
                    if text == b"com.android.application" {
                        flags |= MODULE_APP;
                    } else if text.first() == Some(&b'@') {
                        // A manifest placeholder's value that is a resource URL is a use.
                        if let Some(url) = parse_url(text) {
                            if !url.framework {
                                out.fact(EVENT, u32::MAX, t.start, &field_name(url.name), b"", b"", REACH | (url.ty as u64) << 8 | (i as u64) << 32);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out.fact(MODULE, u32::MAX, 0, b"", b"", b"", flags);
    }

    // --- the project ----------------------------------------------------------------------

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let events = p.own(EVENT);
        // Resources that are files but not XML: the engine notes each as a definition.
        let mut assets: Vec<Asset> = Vec::new();
        for fact in p.core(core::RES_DEF) {
            if fact.n & res_flags::FILE != 0 && p.files[fact.file as usize].kind == FileKind::Asset {
                if let Some(a) = asset(p, fact) {
                    assets.push(a);
                }
            }
        }
        if events.is_empty() && assets.is_empty() {
            return;
        }
        // Java sources: the engine lists them; their references are read here.
        let mut java = JavaRefs::default();
        let java_files = p.core(core::JAVA_FILE);
        if !java_files.is_empty() && events.iter().any(|e| e.n & 0xff == DECLARE) || !assets.is_empty() && !java_files.is_empty() {
            let (mut buf, mut toks, mut src) = (Vec::new(), Vec::new(), Vec::new());
            for jf in java_files {
                src.clear();
                if let Ok(mut file) = std::fs::File::open(p.root.join(p.path(jf.file))) {
                    let _ = std::io::Read::read_to_end(&mut file, &mut src);
                }
                let from = java.refs.len();
                let bytes = &mut java.bytes;
                let refs = &mut java.refs;
                java_refs(&src, &mut buf, &mut toks, &mut |ty, name, resolved| {
                    let name = field_name(name);
                    refs.push((ty, bytes.len() as u32, name.len() as u32, resolved));
                    bytes.extend_from_slice(&name);
                });
                java.files.push((jf.file, from, java.refs.len()));
            }
        }
        // The events of each file, together.
        let mut files: Vec<FileEvents> = Vec::new();
        for (i, e) in events.iter().enumerate() {
            match files.last_mut() {
                Some(FileEvents { file, what: What::Events(_, end) }) if *file == e.file => *end = i,
                _ => files.push(FileEvents { file: e.file, what: What::Events(i, i) }),
            }
        }
        for (i, a) in assets.iter().enumerate() {
            files.push(FileEvents { file: a.fact.file, what: What::Asset(i) });
        }
        for (i, &(file, _, _)) in java.files.iter().enumerate() {
            files.push(FileEvents { file, what: What::Java(i) });
        }

        let modules = p.modules.len();
        let mut reported: HashSet<(u32, u32)> = HashSet::new();
        if modules == 0 {
            // No Gradle build: one application, as for lint's command line.
            let unit = Unit { uses: None, reports: None, gradle: false };
            run_unit(p, out, events, &assets, &java, &files, &unit, &mut reported);
            return;
        }
        let mut flags = vec![0u64; modules];
        for fact in p.own(MODULE) {
            let m = p.module(fact.file);
            if m != u32::MAX {
                flags[m as usize] |= fact.n;
            }
        }
        for (m, mi) in p.module_info.iter().enumerate() {
            if mi.kind == ModuleKind::Application {
                flags[m] |= MODULE_APP;
            }
        }
        for app in 0..modules {
            if flags[app] & MODULE_APP == 0 {
                continue;
            }
            let mut reports = vec![false; modules];
            reports[app] = true;
            let uses = if flags[app] & MODULE_CHECK_DEPENDENCIES != 0 {
                // The modules the application is built from, as far as `project(":a:b")` says.
                let deps = p.own(DEPENDENCY);
                let mut todo = vec![app];
                while let Some(m) = todo.pop() {
                    for d in deps.iter().filter(|d| p.module(d.file) == m as u32) {
                        let dir = p.str(d.a).trim_start_matches(':').replace(':', "/");
                        if let Ok(i) = p.modules.binary_search(&dir) {
                            if !reports[i] {
                                reports[i] = true;
                                todo.push(i);
                            }
                        }
                    }
                }
                None
            } else {
                Some(reports.clone())
            };
            let unit = Unit { uses, reports: Some(reports), gradle: true };
            run_unit(p, out, events, &assets, &java, &files, &unit, &mut reported);
        }
    }
}

/// The path in `project(":a:b")`, when the call is a dependency of the module's main code or of
/// its debug build type: `implementation`/`api`/`compileOnly`/`runtimeOnly` (or `debug…`) in the
/// script's own `dependencies { }`, or in those of the `commonMain`/`androidMain` source sets of a
/// multiplatform module. Test and release configurations are left out: they are not what the
/// variant lint analyses is built from.
fn main_dependency<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    let path = plain_string(f, arg_expression(f, value_args(f, call).next()?)?)?;
    let arg = tree.parent_of(call)?;
    let list = tree.parent_of(arg)?;
    let configuration = tree.parent_of(list)?;
    if tree.k(arg) != K::ValueArgument || tree.k(configuration) != K::Call {
        return None;
    }
    let conf = callee_name(f, configuration)?;
    let conf = conf.strip_prefix(b"debug").map_or(conf, |rest| rest);
    if !matches!(conf, b"implementation" | b"api" | b"compileOnly" | b"runtimeOnly" | b"Implementation" | b"Api" | b"CompileOnly" | b"RuntimeOnly") {
        return None;
    }
    if conf[0].is_ascii_uppercase() && callee_name(f, configuration)? == conf {
        return None;
    }
    // The `dependencies { }` the configuration call is a statement of.
    let mut n = tree.parent_of(configuration)?;
    while matches!(tree.k(n), K::Block | K::FunctionLiteral | K::Lambda | K::LambdaArgument) {
        n = tree.parent_of(n)?;
    }
    if tree.k(n) != K::Call || callee_name(f, n) != Some(b"dependencies") {
        return None;
    }
    let is_main = |name: &[u8]| name == b"commonMain" || name == b"androidMain";
    let parent = tree.parent_of(n)?;
    match tree.k(parent) {
        // A statement of the build script: in a script's `ScriptInitializer`, or (a script read
        // as a plain file) in the `Error` that holds a statement at the top level of a file.
        K::File | K::ScriptInitializer => Some(path),
        K::Error if tree.parent_of(parent).map(|g| tree.k(g)) == Some(K::File) => Some(path),
        // commonMain.dependencies { … }
        K::DotQualified => {
            let receiver = tree.first_child(parent)?;
            (tree.k(receiver) == K::NameRef && is_main(f.text(receiver))).then_some(path)
        }
        // val androidMain by getting { dependencies { … } }
        _ => {
            let property = tree.ancestor(n, &[K::Property])?;
            f.name(property).is_some_and(is_main).then_some(path)
        }
    }
}

/// A resource file that is not XML.
struct Asset<'p> {
    fact: &'p Fact,
    ty: u8,
    name: Cow<'p, [u8]>,
}

/// `checkBinaryResource`: lint looks at bitmaps, and at any file in `raw` and `font` folders,
/// except editors' and file managers' droppings.
fn asset<'p>(p: &'p Project, fact: &'p Fact) -> Option<Asset<'p>> {
    let path = p.path(fact.file);
    let mut parts = path.rsplit('/');
    let file_name = parts.next()?;
    let ty = folder_type(split_folder(parts.next()?).0)?;
    if !(is_bitmap(file_name) || ty == RAW || ty == FONT) {
        return None;
    }
    if file_name.starts_with('.') || file_name.ends_with('~') || file_name == "Thumbs.db" {
        return None;
    }
    Some(Asset { fact, ty, name: field_name(resource_name(file_name).as_bytes()) })
}

/// The references read from the project's Java files: per file, a range of `refs`, each a type,
/// a name in `bytes`, and whether it needs resolution.
#[derive(Default)]
struct JavaRefs {
    bytes: Vec<u8>,
    refs: Vec<(u8, u32, u32, bool)>,
    files: Vec<(u32, usize, usize)>,
}

/// What one entry of lint's visit is.
enum What {
    /// A file's events, `events[start..=end]`.
    Events(usize, usize),
    Asset(usize),
    Java(usize),
}

struct FileEvents {
    file: u32,
    what: What,
}

/// What lint analyses as one application.
struct Unit {
    /// The modules whose files count as uses and declarations (`None`: every file).
    uses: Option<Vec<bool>>,
    /// The modules whose resources are reported (`None`: every file).
    reports: Option<Vec<bool>>,
    /// A Gradle build: `R` resolves, and only the variant's source sets are analysed.
    gradle: bool,
}

/// Where a file is, to the debug variant lint analyses in a Gradle build.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SourceSet {
    /// `main`, `debug` (`commonMain`, `androidMain`), or a module's `res/` without `src/`.
    Variant,
    /// A test source set: its code counts, its resources are another component's.
    Test,
    /// `release…`: not in the variant.
    Excluded,
    /// Product flavors, other build types, other targets' source sets: the build's knowledge.
    Other,
}

fn source_set(p: &Project, file: u32) -> SourceSet {
    let m = p.module(file);
    let path = p.path(file);
    let inner = if m == u32::MAX { path } else { path[p.modules[m as usize].len()..].trim_start_matches('/') };
    let Some(rest) = inner.strip_prefix("src/") else { return SourceSet::Variant };
    match rest.split('/').next().unwrap_or("") {
        "main" | "debug" | "commonMain" | "androidMain" => SourceSet::Variant,
        s if s.starts_with("release") || s.contains("Release") => SourceSet::Excluded,
        s if s.starts_with("test") || s.starts_with("androidTest") || s.ends_with("Test") => SourceSet::Test,
        _ => SourceSet::Other,
    }
}

/// A resource in lint's model.
struct Node<'p> {
    ty: u8,
    name: &'p [u8],
    declared: bool,
    reachable: bool,
    public: bool,
    refs: Vec<u32>,
    /// Where it is declared, in the order lint meets the declarations.
    declarations: Vec<&'p Fact>,
}

struct Model<'p> {
    nodes: Vec<Node<'p>>,
    index: HashMap<(u8, &'p [u8]), u32>,
}

impl<'p> Model<'p> {
    /// `addResource`: the resource of this type and name, new if need be.
    fn add(&mut self, ty: u8, name: &'p [u8]) -> u32 {
        if let Some(&i) = self.index.get(&(ty, name)) {
            return i;
        }
        let i = self.nodes.len() as u32;
        self.nodes.push(Node { ty, name, declared: false, reachable: false, public: false, refs: Vec::new(), declarations: Vec::new() });
        self.index.insert((ty, name), i);
        i
    }

    fn get(&self, ty: u8, name: &[u8]) -> Option<u32> {
        self.index.get(&(ty, name)).copied()
    }

    /// Everything reachable from the roots becomes reachable.
    fn visit(&mut self, roots: Vec<u32>) {
        let mut seen = vec![false; self.nodes.len()];
        let mut stack = roots;
        while let Some(i) = stack.pop() {
            if std::mem::replace(&mut seen[i as usize], true) {
                continue;
            }
            self.nodes[i as usize].reachable = true;
            stack.extend(self.nodes[i as usize].refs.iter().copied().filter(|&r| !seen[r as usize]));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn run_unit<'p>(
    p: &'p Project,
    out: &mut ProjectSink,
    events: &'p [Fact],
    assets: &'p [Asset<'p>],
    java: &'p JavaRefs,
    files: &[FileEvents],
    unit: &Unit,
    reported: &mut HashSet<(u32, u32)>,
) {
    let is_res = |file: u32| matches!(p.files[file as usize].kind, FileKind::Xml(k) if k != XmlKind::Manifest) || p.files[file as usize].kind == FileKind::Asset;
    let mut order: Vec<&FileEvents> = files
        .iter()
        .filter(|fe| {
            if !unit.gradle {
                return true;
            }
            let m = p.module(fe.file);
            if let Some(uses) = &unit.uses {
                if m == u32::MAX || !uses[m as usize] {
                    return false;
                }
            }
            match source_set(p, fe.file) {
                SourceSet::Excluded => false,
                SourceSet::Test => !is_res(fe.file),
                _ => true,
            }
        })
        .collect();
    // lint's order: the manifest; then the resources, folders by name and their files by name;
    // then code.
    let class = |fe: &FileEvents| -> u8 {
        match p.files[fe.file as usize].kind {
            FileKind::Xml(XmlKind::Manifest) => 0,
            FileKind::Xml(_) | FileKind::Asset => 1,
            _ => 2,
        }
    };
    order.sort_by_key(|fe| (class(fe), p.lint_rank(fe.file)));

    let mut model = Model { nodes: Vec::new(), index: HashMap::new() };
    let mut keep: Vec<&[u8]> = Vec::new();
    let mut discard: Vec<&[u8]> = Vec::new();
    let mut bindings: Vec<(&[u8], &[u8], bool)> = Vec::new();
    let mut binding_uses: HashSet<&[u8]> = HashSet::new();
    let mut in_order: Vec<&Fact> = Vec::new();
    for fe in order {
        let (start, end) = match fe.what {
            What::Asset(i) => {
                let a = &assets[i];
                let i = model.add(a.ty, &a.name) as usize;
                model.nodes[i].declared = true;
                model.nodes[i].declarations.push(a.fact);
                // res/raw/keep.xml is the shrinker's keep file whatever is in it; so is keep.png.
                if a.ty == RAW && &*a.name == b"keep" {
                    model.nodes[i].reachable = true;
                }
                continue;
            }
            What::Java(i) => {
                let (_, from, to) = java.files[i];
                for &(ty, s, len, resolved) in &java.refs[from..to] {
                    if resolved && !unit.gradle {
                        continue;
                    }
                    let i = model.add(ty, &java.bytes[s as usize..(s + len) as usize]);
                    model.nodes[i as usize].reachable = true;
                }
                continue;
            }
            What::Events(start, end) => (start, end),
        };
        in_order.clear();
        in_order.extend(&events[start..=end]);
        in_order.sort_by_key(|e| e.n >> 32);
        for &e in &in_order {
            let (kind, t1, t2, flags) = (e.n & 0xff, (e.n >> 8) as u8, (e.n >> 16) as u8, (e.n >> 24) & 0xff);
            match kind {
                DECLARE => {
                    let i = model.add(t1, p.s(e.a)) as usize;
                    let node = &mut model.nodes[i];
                    node.declared = true;
                    node.public |= flags & F_PUBLIC != 0;
                    node.reachable |= flags & F_REACHABLE != 0;
                    node.declarations.push(e);
                }
                REFER => {
                    let from = model.add(t1, p.s(e.a));
                    let to = model.add(t2, p.s(e.b));
                    model.nodes[from as usize].refs.push(to);
                }
                REFER_KNOWN => {
                    let from = model.add(t1, p.s(e.a));
                    if let Some(&to) = model.index.get(&(t2, p.s(e.b))) {
                        model.nodes[from as usize].refs.push(to);
                    }
                }
                REACH => {
                    if flags & F_RESOLVED != 0 && !unit.gradle {
                        continue;
                    }
                    let i = model.add(t1, p.s(e.a));
                    model.nodes[i as usize].reachable = true;
                }
                KEEP => keep.push(p.s(e.a)),
                DISCARD => discard.push(p.s(e.a)),
                BINDING => bindings.push((p.s(e.a), p.s(e.b), flags & F_DATA_BINDING != 0)),
                BINDING_USE => {
                    binding_uses.insert(p.s(e.a));
                }
                _ => {}
            }
        }
    }

    // Binding classes. A view binding class exists only where the build turns view binding on,
    // which outside Gradle nothing does.
    let mut has_bindings = false;
    for &(class, layout, data_binding) in &bindings {
        if !(data_binding || unit.gradle) {
            continue;
        }
        if binding_uses.contains(class) {
            has_bindings = true;
            if let Some(i) = model.get(LAYOUT, layout) {
                model.nodes[i as usize].reachable = true;
            }
        }
    }
    if has_bindings {
        // A field read off a binding object is the id of that name.
        for node in &mut model.nodes {
            if node.ty == ID && !node.reachable && p.mentioned(node.name) {
                node.reachable = true;
            }
        }
    }

    // `processToolsAttributes`: tools:keep makes its resources reachable, then tools:discard
    // makes its own not.
    for (patterns, reachable) in [(&keep, true), (&discard, false)] {
        for value in patterns.iter() {
            for pattern in value.split(|&b| b == b',') {
                let pattern = java_trim(pattern);
                let Some(url) = parse_url(pattern) else { continue };
                if url.framework {
                    continue;
                }
                if url.name.contains(&b'*') || url.name.contains(&b'?') {
                    let name = field_name(url.name);
                    for node in &mut model.nodes {
                        if node.ty == url.ty && glob(&name, node.name) {
                            node.reachable = reachable;
                        }
                    }
                } else if let Some(i) = model.get(url.ty, url.name) {
                    // A quirk: a plain name is looked up as written, so `@string/a.b` keeps nothing.
                    model.nodes[i as usize].reachable = reachable;
                }
            }
        }
    }

    // Wear OS: without a (reachable) watch_face_shapes.xml, raw/watchface.xml is the watch face.
    if model.get(XML, b"watch_face_shapes").map(|i| model.nodes[i as usize].reachable) != Some(true) {
        if let Some(i) = model.get(RAW, b"watchface") {
            model.nodes[i as usize].reachable = true;
        }
    }

    let roots: Vec<u32> = (0..model.nodes.len() as u32).filter(|&i| model.nodes[i as usize].reachable || model.nodes[i as usize].public).collect();
    model.visit(roots);
    let unused: Vec<u32> = (0..model.nodes.len() as u32)
        .filter(|&i| {
            let n = &model.nodes[i as usize];
            !n.reachable && n.declared && !matches!(n.ty, PUBLIC | ATTR | STYLEABLE) && !is_service_key(n.name)
        })
        .collect();
    if unused.is_empty() {
        return;
    }

    // The second pass: an unused resource suppressed where it is declared (`tools:ignore` or a
    // `<!--suppress -->` comment, on the element or one around it) is kept, and what it refers
    // to with it.
    let issue_of = |ty: u8| if ty == ID { &UNUSED_IDS } else { &UNUSED_RESOURCES };
    let kept: Vec<u32> = unused
        .iter()
        .copied()
        .filter(|&i| {
            let n = &model.nodes[i as usize];
            n.declarations.iter().any(|d| out.suppressed_at(issue_of(n.ty), d))
        })
        .collect();
    model.visit(kept);

    for i in unused {
        let node = &model.nodes[i as usize];
        if node.reachable {
            continue;
        }
        // One place per module: the first declaration lint meets, unless a later one is in a
        // folder with a shorter name (`values` rather than `values-es`).
        let mut places: Vec<(u32, &Fact, usize)> = Vec::new();
        for &d in &node.declarations {
            let module = p.module(d.file);
            let path = p.path(d.file);
            let dir = path.rsplit('/').nth(1).unwrap_or("");
            let len = dir.len();
            match places.iter_mut().find(|(m, _, _)| *m == module) {
                Some(place) => {
                    if len < place.2 {
                        *place = (module, d, len);
                    }
                }
                None => places.push((module, d, len)),
            }
        }
        for (module, d, _) in places {
            if let Some(reports) = &unit.reports {
                if module == u32::MAX || !reports[module as usize] || source_set(p, d.file) != SourceSet::Variant {
                    continue;
                }
            }
            if reported.insert((d.file, d.off)) {
                out.report(issue_of(node.ty), d, format!("The resource `R.{}.{}` appears to be unused", TYPES[node.ty as usize], String::from_utf8_lossy(node.name)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn java(src: &str) -> Vec<(String, bool)> {
        let (mut buf, mut toks) = (Vec::new(), Vec::new());
        let mut v = Vec::new();
        java_refs(src.as_bytes(), &mut buf, &mut toks, &mut |ty, name, resolved| v.push((format!("{}.{}", TYPES[ty as usize], String::from_utf8_lossy(name)), resolved)));
        v
    }

    #[test]
    fn java_references() {
        let src = "package a;\nimport static a.R.string.st;\nimport a.R.color;\nclass C {\n int x = R.string.plain + a.R.dimen.q + st + color.c;\n // R.string.comment\n String s = \"R.string.str\";\n int y = this.R.string.no + (R).string.paren + R.string.call();\n}\n";
        assert_eq!(
            java(src),
            vec![
                ("string.plain".to_string(), false),
                ("dimen.q".to_string(), false),
                ("string.st".to_string(), true),
                ("color.c".to_string(), true),
                ("string.paren".to_string(), false),
            ]
        );
        assert_eq!(java("class C { int x = R.string.a\\u005fb; }"), vec![("string.a_b".to_string(), false)]);
        assert!(java("import android.R;\nclass C { int x = R.string.ok + android.R.color.c; }").is_empty());
    }
}
