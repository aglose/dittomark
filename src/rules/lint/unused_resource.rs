//! lint's `UnusedResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnusedResourceDetector.kt`, and the model it
//! drives, sdk-common's `com.android.ide.common.resources.usage.ResourceUsageModel` (with
//! `ResourceStore`, `ResourcesUtil.findUnusedResources`, `ResourceUrl`, `ResourceType`).
//! Issues: UnusedResources, UnusedIds (off by default).
//!
//! lint builds a graph: every resource a file declares is a node, every `@type/name` inside the
//! declaration of another resource is an edge from that resource, and the manifest, code
//! (`R.type.name`) and a few special cases mark nodes reachable. What is declared and cannot be
//! reached from a reachable node is unused. A second pass then looks at the declarations of the
//! unused ones only: one that is suppressed there (`tools:ignore`, or a `<!--suppress Id -->`
//! comment on the line before) is kept, *and so is everything
//! it refers to*; the others are reported, once, at the declaration in the folder with the
//! shortest name.
//!
//! lintel's threads meet files in no order, and lint's model is in a few places sensitive to it
//! (a lookup finds only what was added before). So each file notes what lint would have done to
//! the model as a list of events, and `finish` replays them in the order lint visits files: the
//! manifest, then `res` folders and their files by name, then code.
//!
//! What a project is. Run on a folder without a Gradle build file, the whole folder is one
//! application, as for lint's command line. In a Gradle build lint reports only for application
//! modules (`skip-libraries`), a module at a time; lintel has no Gradle model, so:
//! - a module is an application when its `build.gradle.kts` assigns `applicationId` or names the
//!   plugin `com.android.application`; other modules (libraries, modules configured elsewhere,
//!   Groovy scripts) are not reported on;
//! - of an application's resources only those under `src/main/res` (or `res`) are reported: which
//!   other source sets belong to the variant lint analysed is the build's knowledge;
//! - with `checkDependencies = true` lint merges the models of the modules the application
//!   depends on: lintel counts the uses in every module, and reports the resources of the modules
//!   reached through `project(":a:b")` dependencies whose directory is `a/b`.
//! Each of these errs towards reporting less.
//!
//! Not seen, because lintel does not read the files: uses in Java sources, and the references
//! lint finds inside `res/raw` HTML, CSS, JavaScript and other non-XML files (`android_res/…`
//! URLs, `href`/`src` file names). Resources made by `resValue(…)` in a build script are not
//! known either (lint reports unused ones at the build file).
//!
//! Binding classes (`ActivityMainBinding`) stand for their layout: lint resolves the class and
//! checks that it extends `ViewDataBinding`/`ViewBinding`; lintel goes by the name being written
//! anywhere in the module's Kotlin. For ids, lint marks the id named like a field read off a
//! binding object; lintel, in a module that has binding classes, takes any `.name` in code.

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

/// Issues of this detector that lintel does not report, with the reason for each.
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
    /// The part before the colon; empty if there is none.
    namespace: &'a [u8],
    create: bool,
}

impl Url<'_> {
    fn is_framework(&self) -> bool {
        self.namespace == b"android"
    }
}

/// `ResourceUrl.parse(String)`, step for step. Its quirks: the name is whatever follows the last
/// separator found, unvalidated (spaces and all); the type and the namespace are looked for in
/// either order, so in `@string/a:b` the namespace is `a` and the name `b`; `?name` is an `attr`.
fn parse_url(v: &[u8]) -> Option<Url<'_>> {
    let n = v.len();
    let (mut i, theme, create) = match *v.first()? {
        b'?' => (1, true, false),
        b'@' => {
            if n == 1 {
                return None;
            }
            if v[1] == b'+' {
                (2, false, true)
            } else {
                (1, false, false)
            }
        }
        _ => return None,
    };
    if i == n {
        return None;
    }
    if v[i] == b'*' {
        i += 1;
    }
    const NONE: usize = usize::MAX;
    let mut token = i;
    let (mut type_begin, mut type_end) = (NONE, NONE);
    let (mut ns_begin, mut ns_end) = (NONE, NONE);
    while (type_begin == NONE || ns_begin == NONE) && i < n {
        match v[i] {
            b'/' if type_begin == NONE => {
                type_begin = token;
                type_end = i;
                token = i + 1;
            }
            b':' if ns_begin == NONE => {
                ns_begin = token;
                ns_end = i;
                if ns_begin == ns_end {
                    return None;
                }
                token = i + 1;
            }
            b'[' => {
                let mut c = b'[';
                while c != b']' && i < n - 1 {
                    i += 1;
                    c = v[i];
                }
            }
            _ => {}
        }
        i += 1;
    }
    if n <= token {
        return None;
    }
    let ty = if type_begin != NONE && type_end > type_begin {
        type_from_value(&v[type_begin..type_end])?
    } else if theme {
        ATTR
    } else {
        return None;
    };
    let namespace = if ns_begin != NONE && ns_begin < ns_end { &v[ns_begin..ns_end] } else { &v[..0] };
    Some(Url { ty, name: &v[token..], namespace, create })
}

/// Java's `String.trim()`: everything up to and including U+0020 goes.
fn java_trim(mut t: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = t {
        if *first <= b' ' {
            t = rest;
        } else {
            break;
        }
    }
    while let [rest @ .., last] = t {
        if *last <= b' ' {
            t = rest;
        } else {
            break;
        }
    }
    t
}

/// `Character.isJavaIdentifierPart`, for a byte: letters, digits, `_`, `$`, the ignorable control
/// characters, and (taken as letters) everything outside ASCII.
fn is_java_identifier_part(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80 || b <= 8 || (0x0e..=0x1b).contains(&b) || b == 0x7f
}

const SUPPRESS_PREFIX: &[u8] = b"<!--suppress ";
/// The prefix Studio's inspections put before a lint id.
const STUDIO_ID_PREFIX: &[u8] = b"AndroidLint";

/// `Character.isWhitespace`.
fn is_java_whitespace(c: char) -> bool {
    matches!(c, '\t'..='\r' | '\x1c'..='\x1f') || (c.is_whitespace() && !matches!(c, '\u{85}' | '\u{a0}' | '\u{2007}' | '\u{202f}'))
}

/// `Context.getSuppressionDirective` for the element that starts at `start`: what follows
/// `<!--suppress ` on the last line before the element's line that is not blank, to the start of
/// the element's line. The prefix may be anywhere on that line, and an element on the first line
/// of the file, or right after an empty first line, has none.
fn suppression_directive(src: &[u8], start: usize) -> Option<&[u8]> {
    if start == 0 || start >= src.len() {
        return None;
    }
    let line_start = src[..=start].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    if line_start <= 1 {
        return None;
    }
    // `findPrefixOnPreviousLine`: backwards from the last character of the line before.
    let mut seen_non_whitespace = false;
    let mut offset = line_start - 1;
    while offset > 0 {
        offset -= 1;
        let c = src[offset];
        if c & 0xc0 == 0x80 {
            continue;
        }
        if seen_non_whitespace && c == b'\n' {
            return None;
        }
        if !seen_non_whitespace {
            let ch = if c < 0x80 {
                c as char
            } else {
                let len = if c >= 0xf0 { 4 } else if c >= 0xe0 { 3 } else { 2 };
                src.get(offset..offset + len).and_then(|b| std::str::from_utf8(b).ok()).and_then(|t| t.chars().next()).unwrap_or('?')
            };
            seen_non_whitespace = !is_java_whitespace(ch);
        }
        if c == b'<' && src[offset..].starts_with(SUPPRESS_PREFIX) {
            let from = offset + SUPPRESS_PREFIX.len();
            return (from < line_start).then(|| &src[from..line_start]);
        }
    }
    None
}

/// `Context.isSuppressedWithComment(line, issue)`: the line names the issue, `all`, or the
/// issue's category, as a word and whatever the case. (Neither issue has aliases.)
fn comment_names(line: &[u8], issue: &RuleMeta) -> bool {
    line_contains_id(line, issue.id.as_bytes()) || line_contains_id(line, b"all") || line_contains_id(line, issue.set.as_bytes())
}

/// `Context.lineContainsId`.
fn line_contains_id(line: &[u8], id: &[u8]) -> bool {
    let mut from = 0;
    while from + id.len() <= line.len() {
        let Some(index) = (from..=line.len() - id.len()).find(|&i| line[i..i + id.len()].eq_ignore_ascii_case(id)) else { return false };
        let end = index + id.len();
        let word = if end < line.len() && is_java_identifier_part(line[end]) {
            false
        } else if index > 0 && is_java_identifier_part(line[index - 1]) {
            // `AndroidLintUnusedResources`, as Studio writes it.
            let n = STUDIO_ID_PREFIX.len();
            index >= n && &line[index - n..index] == STUDIO_ID_PREFIX && (index == n || !is_java_identifier_part(line[index - n - 1]))
        } else {
            true
        };
        if word {
            return true;
        }
        from = end;
    }
    false
}

/// `LintDriver.matches(issue, id)`, for one id of a `tools:ignore` list: the issue's id, `all` or
/// the issue's category, whatever the case, or the id after `AndroidLint`.
fn ignore_names(id: &[u8], issue: &RuleMeta) -> bool {
    let name = issue.id.as_bytes();
    id.eq_ignore_ascii_case(name)
        || id.eq_ignore_ascii_case(b"all")
        || id.eq_ignore_ascii_case(issue.set.as_bytes())
        || id.strip_prefix(STUDIO_ID_PREFIX).is_some_and(|rest| rest.eq_ignore_ascii_case(name))
}

/// `SdkUtils.fileNameToResourceName`: the name up to the last dot, or to `.9.png`.
fn file_resource_name(file_name: &str) -> &str {
    match file_name.rfind('.') {
        None | Some(0) => file_name,
        Some(dot) => {
            if file_name.ends_with(".9.png") && file_name.len() > 6 {
                &file_name[..file_name.len() - 6]
            } else {
                &file_name[..dot]
            }
        }
    }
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

// --- events -----------------------------------------------------------------------------------

/// What a file does to lint's model, in the order it does it. A fact's `n` is
/// `kind | type1 << 8 | type2 << 16 | flags << 24 | sequence << 32`; `a` and `b` are names.
const EVENT: u16 = 1;
/// A module's build script: `n` is `MODULE_*` bits.
const MODULE: u16 = 2;
/// A module's build script depends on `project(a)`.
const DEPENDENCY: u16 = 3;

/// Resource `type1`/`a` is declared here. Flags: `F_PUBLIC`, `F_REACHABLE`, `F_SUPPRESSED`.
const DECLARE: u64 = 1;
/// Resource `type1`/`a` refers to `type2`/`b`.
const REFER: u64 = 2;
/// The same, but only if `type2`/`b` is already known to the model (lint's `getResource`).
const REFER_KNOWN: u64 = 3;
/// Resource `type1`/`a` is reachable.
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
/// A `<!--suppress -->` comment before the declaring element, or one around it, names the issue.
const F_SUPPRESSED: u64 = 4;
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
    /// `Context.containsCommentSuppress`: the text has `<!--suppress ` somewhere.
    suppress_comments: bool,
}

/// Whether the document is one of Wear's Watch Face Format: `<WatchFaces>` or `<WatchFace>`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WatchFace {
    No,
    Shapes,
    Face,
}

impl Walk<'_> {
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
    /// an element that has one, else the node.
    fn declare(&mut self, f: &XmlFile, e: u32, off: u32, ty: u8, name: &[u8], mut flags: u64) {
        if name.is_empty() {
            return;
        }
        if ty == RAW && is_keep_file(f, name) {
            flags |= F_REACHABLE;
        } else if ty == XML && is_watch_face_entry(f, e) {
            flags |= F_REACHABLE;
        }
        if self.suppress_comments {
            // `LintDriver.isSuppressed(XmlContext, Issue, Node)`, the half that reads comments:
            // the element and each one around it. (The `tools:ignore` half is in the fact.)
            let issue = if ty == ID { &UNUSED_IDS } else { &UNUSED_RESOURCES };
            let mut at = Some(e);
            while let Some(el) = at {
                if suppression_directive(f.src, f.elem(el).start as usize).is_some_and(|line| comment_names(line, issue)) {
                    flags |= F_SUPPRESSED;
                    break;
                }
                at = f.parent(el);
            }
        }
        self.event(DECLARE, e, off, ty, &field_name(name), 0, b"", flags);
    }

    /// `recordManifestUsages`: every attribute value and every text that is a resource URL makes
    /// its resource reachable.
    fn manifest(&mut self, f: &XmlFile) {
        for e in f.elems() {
            let el = f.elem(e);
            for a in f.attrs(e) {
                let v = f.attr_value(a);
                if let Some(url) = parse_url(v) {
                    if !url.is_framework() {
                        self.reach(a.value_start, url.ty, url.name);
                    }
                }
            }
            if el.content_end > el.open_end {
                each_child(f, e, |f, child| {
                    // Text only: lint does not look inside CDATA here.
                    if let Child::Text(start, end) = child {
                        if let Some(url) = parse_url(java_trim(&f.src[start as usize..end as usize])) {
                            if !url.is_framework() {
                                self.reach(start, url.ty, url.name);
                            }
                        }
                    }
                });
            }
        }
    }

    /// `recordResourceReferences(folderType, node, from)` for an element.
    fn element(&mut self, f: &XmlFile, e: u32, from: Option<&Res>) {
        let tag = f.name(e);
        let el = f.elem(e);
        if let Some(from) = from {
            // Resources inlined with `<aapt:attr>`: aapt names them after the file and a counter.
            if tag == b"aapt:attr" {
                for _ in f.children(e) {
                    let mut name = from.name.to_vec();
                    name.push(b'_');
                    name.extend_from_slice(self.inlined.to_string().as_bytes());
                    self.inlined += 1;
                    self.event(REFER, u32::MAX, el.start, from.ty, &from.name, from.ty, &name, 0);
                }
            }
            let attrs = f.attrs(e);
            if attrs.iter().filter(|a| f.attr_value(a).starts_with(b"@+")).count() > 1 {
                // More than one attribute may declare a resource: which declaration is the
                // first matters, and lint's DOM hands attributes out sorted by name.
                let mut sorted: Vec<&Attr> = attrs.iter().collect();
                sorted.sort_by_key(|a| f.attr_name(a));
                for a in sorted {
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
                each_child(f, e, |f, child| {
                    if let Child::Text(start, end) | Child::CData(start, end) = child {
                        text.extend_from_slice(&f.src[start as usize..end as usize]);
                    }
                });
                if !text.is_empty() {
                    self.event(REFER_KNOWN, u32::MAX, el.start, from.ty, &from.name, RAW, java_trim(&text), 0);
                }
            }
        } else {
            // Where nothing is being declared, only the shrinker's attributes are read.
            for a in f.attrs(e) {
                if f.prefix(a) == b"tools" {
                    self.tools_attribute(f, a);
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
                b"item" => f.attr_str(e, b"type").filter(|t| !t.is_empty()).and_then(type_from_class),
                _ => type_from_tag(local),
            };
            if let Some(t) = ty {
                let name_attr = f.attr(e, b"name");
                let name = name_attr.map(|a| f.attr_value(a)).unwrap_or(b"");
                if name.is_empty() {
                    // A quirk: an element that would define a resource but has no name ends the
                    // walk of its subtree.
                    return;
                }
                let off = name_attr.map(|a| a.name_start).unwrap_or(el.start);
                if t == PUBLIC {
                    // <public type="string" name="x"/> declares the resource it publishes.
                    ty = f.attr_str(e, b"type").filter(|t| !t.is_empty()).and_then(type_from_value);
                    if let Some(t) = ty {
                        self.declare(f, e, off, t, name, F_PUBLIC);
                        definition = Some(Res { ty: t, name: field_name(name) });
                    }
                } else {
                    self.declare(f, e, off, t, name, 0);
                    definition = Some(Res { ty: t, name: field_name(name) });
                }
            }
            let from = definition.as_ref().or(from);
            if ty == Some(STRING) {
                // Only the text of a string counts, not the markup inside it.
                each_child(f, e, |f, child| {
                    if let Child::Text(start, end) | Child::CData(start, end) = child {
                        self.text(f, start, end, from);
                    }
                });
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
                if let Some(name) = f.android_str(e, b"name") {
                    if !name.is_empty() && !name.starts_with(b"android:") {
                        let style = f.parent(e).unwrap();
                        let style_name = f.attr_str(style, b"name").unwrap_or(b"");
                        if !style_name.is_empty() {
                            let style_res = Res { ty: STYLE, name: field_name(style_name) };
                            self.event(REFER_KNOWN, u32::MAX, el.start, STYLE, &style_res.name, ATTR, name, 0);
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

    fn children(&mut self, f: &XmlFile, e: u32, from: Option<&Res>) {
        let el = f.elem(e);
        if el.content_end <= el.open_end {
            return;
        }
        if !el.has_child_elems && from.is_none() {
            // Text counts only as a reference from something.
            return;
        }
        each_child(f, e, |f, child| match child {
            Child::Element(c) => self.element(f, c, from),
            Child::Text(start, end) | Child::CData(start, end) => self.text(f, start, end, from),
        });
    }

    /// A text node: a resource URL, after the whole text went through `resourceNameToFieldName`
    /// (a quirk: so `@android:color/x` becomes `@android_color/x`, which is no URL at all).
    fn text(&mut self, f: &XmlFile, start: u32, end: u32, from: Option<&Res>) {
        let Some(from) = from else { return };
        let t = java_trim(&f.src[start as usize..end as usize]);
        if !matches!(t.first(), Some(b'@' | b'?')) {
            return;
        }
        let t = field_name(t);
        if let Some(url) = parse_url(&t) {
            if !url.is_framework() {
                self.event(REFER, u32::MAX, start, from.ty, &from.name, url.ty, url.name, 0);
            }
        }
    }

    fn tools_attribute(&mut self, f: &XmlFile, a: &Attr) {
        let kind = match f.local(a) {
            b"keep" => KEEP,
            b"discard" => DISCARD,
            _ => return,
        };
        self.event(kind, u32::MAX, a.name_start, 0, f.attr_value(a), 0, b"", 0);
    }

    /// One attribute of an element inside the declaration of `from`.
    fn attribute(&mut self, f: &XmlFile, e: u32, a: &Attr, from: &Res) {
        if f.prefix(a) == b"tools" {
            // tools:keep and tools:discard are noted, and then the attribute is read like any
            // other: `tools:text="@string/x"` is a use of the string.
            self.tools_attribute(f, a);
        }
        let v = f.attr_value(a);
        let Some(&first) = v.first() else { return };
        if first != b'@' && first != b'?' {
            if f.local(a) == b"constraint_referenced_ids" {
                for id in v.split(|&b| b == b',') {
                    let id = java_trim(id);
                    if !id.is_empty() {
                        self.reach(a.value_start, ID, id);
                    }
                }
            } else if self.watch_face != WatchFace::No {
                self.watch_face_attribute(f, a, from);
            }
            return;
        }
        match parse_url(v) {
            Some(url) if !url.is_framework() => {
                if url.create {
                    let is_id = f.local(a) == b"id";
                    if is_id && (self.root_is_layout || (self.root_is_navigation && f.name(e) == b"action")) {
                        // The ids of a data binding layout are fields of its binding class, and
                        // those of navigation actions are used by generated code: reachable, and
                        // (not being declared) never reported.
                        self.reach(a.value_start, url.ty, url.name);
                    } else {
                        self.declare(f, e, a.name_start, url.ty, url.name, 0);
                        if !is_id || !f.is_android(a) {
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
                    self.binding_expression(f, e, a, from);
                }
            }
        }
    }

    /// Wear's Watch Face Format names resources bare, without `@type/`: in `<WatchFaces>`
    /// (`res/xml/watch_face_shapes.xml`) a `file` is a raw resource; in a `<WatchFace>` document
    /// `resource`, `icon` and `defaultImageResource` are drawables (unless an `[expression]`),
    /// `family` a font (unless `SYNC_TO_DEVICE`), `displayName` and `screenReaderText` strings.
    fn watch_face_attribute(&mut self, f: &XmlFile, a: &Attr, from: &Res) {
        let v = java_trim(f.attr_value(a));
        let name = f.local(a);
        // `ResourceUrl.isValidName`: a Java identifier, dots allowed after the first character.
        let valid = |n: &[u8]| match n.split_first() {
            Some((&c, rest)) => (c.is_ascii_alphabetic() || c == b'_' || c == b'$' || c >= 0x80) && rest.iter().all(|&b| is_java_identifier_part(b) || b == b'.'),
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
    fn binding_expression(&mut self, f: &XmlFile, e: u32, a: &Attr, from: &Res) {
        let v = f.attr_value(a);
        let n = v.len();
        let skip = if v.starts_with(b"@={") { 3 } else { 2 };
        let mut i = skip;
        while let Some(at) = v[i.min(n)..].iter().position(|&b| b == b'@').map(|p| p + i) {
            let mut end = at + 1;
            while end < n && (is_java_identifier_part(v[end]) || matches!(v[end], b'.' | b'/' | b'+')) {
                end += 1;
            }
            if let Some(url) = parse_url(&v[at..end]) {
                if !url.is_framework() {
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
            if is_java_identifier_part(v[at - 1]) {
                i = at + 2;
                continue;
            }
            while end < n && (is_java_identifier_part(v[end]) || v[end] == b'.') {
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
        if let Some(parent) = f.attr_str(e, b"parent") {
            if parent.is_empty() || parent.starts_with(b"@android:style/") || parent.starts_with(b"android:") {
                return;
            }
            let mut url: Vec<u8> = Vec::with_capacity(parent.len() + 7);
            if !parent.starts_with(b"@style/") {
                url.extend_from_slice(if parent.starts_with(b"style/") { b"@" } else { b"@style/" });
            }
            url.extend_from_slice(parent);
            let url = field_name(&url);
            if let Some(u) = parse_url(&url) {
                if !u.is_framework() {
                    self.event(REFER, u32::MAX, off, def.ty, &def.name, u.ty, u.name, 0);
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

/// lint leaves alone a raw resource that is the shrinker's keep file: one named `keep`, or one
/// declared in a document whose root is empty and carries a `tools:keep`, `tools:discard` or
/// `tools:shrinkMode` before any attribute that is neither `xmlns:` nor `tools:`. A quirk:
/// "before" is in the order of lint's DOM, which keeps attributes sorted by name, so
/// `<resources version="1" tools:keep="…"/>` is a keep file and `<resources a="1" tools:keep="…"/>`
/// is not.
fn is_keep_file(f: &XmlFile, name: &[u8]) -> bool {
    if name == b"keep" {
        return true;
    }
    let Some(root) = f.root() else { return false };
    let el = f.elem(root);
    if el.content_end > el.open_end {
        return false;
    }
    let attrs = f.attrs(root);
    let ordinary = |n: &[u8]| !n.starts_with(b"xmlns:") && !n.starts_with(b"tools:");
    // The first, by name, of the attributes that end the search with "no".
    let stop = attrs.iter().map(|a| f.attr_name(a)).filter(|n| ordinary(n)).min();
    attrs.iter().map(|a| f.attr_name(a)).any(|n| {
        !ordinary(n) && (n.ends_with(b"shrinkMode") || n.ends_with(b"discard") || n.ends_with(b"keep")) && stop.map_or(true, |s| n < s)
    })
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

/// A DOM child of an element, as lint's parser makes them: text is cut at child elements,
/// comments, processing instructions and CDATA sections.
enum Child {
    Element(u32),
    Text(u32, u32),
    CData(u32, u32),
}

fn each_child(f: &XmlFile, e: u32, mut each: impl FnMut(&XmlFile, Child)) {
    let el = f.elem(e);
    let mut at = el.open_end as usize;
    let gap = |from: usize, to: usize, each: &mut dyn FnMut(&XmlFile, Child)| {
        let src = f.src;
        let mut text = from;
        let mut i = from;
        while i < to {
            if src[i] != b'<' {
                i += 1;
                continue;
            }
            let (kind, close): (u8, &[u8]) = if src[i..to].starts_with(b"<!--") {
                (0, b"-->")
            } else if src[i..to].starts_with(b"<![CDATA[") {
                (1, b"]]>")
            } else if src[i..to].starts_with(b"<?") {
                (0, b"?>")
            } else {
                i += 1;
                continue;
            };
            if i > text {
                each(f, Child::Text(text as u32, i as u32));
            }
            let open = if kind == 1 { 9 } else { 2 };
            let end = find(&src[..to], i + open, close).unwrap_or(to);
            if kind == 1 {
                each(f, Child::CData((i + 9) as u32, end as u32));
            }
            i = (end + close.len()).min(to);
            text = i;
        }
        if to > text {
            each(f, Child::Text(text as u32, to as u32));
        }
    };
    if el.has_child_elems {
        for c in f.children(e) {
            let ce = f.elem(c);
            gap(at, ce.start as usize, &mut each);
            each(f, Child::Element(c));
            at = ce.close_end as usize;
        }
    }
    gap(at, el.content_end as usize, &mut each);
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
        let mut w = Walk {
            out,
            seq: 0,
            values: false,
            root_is_layout: false,
            root_is_navigation: false,
            inlined: 1,
            watch_face: WatchFace::No,
            suppress_comments: find(f.src, 0, SUPPRESS_PREFIX).is_some(),
        };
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
        let name = file_resource_name(file_name).as_bytes();
        let off = f.attr(root, b"name").map(|a| a.name_start).unwrap_or(f.elem(root).start);
        w.declare(f, root, off, ty, name, 0);
        let from = Res { ty, name: field_name(name) };
        w.element(f, root, Some(&from));
        if ty == XML {
            // `android_res/type/name` anywhere in the text of an xml resource is a use.
            let mut i = 0;
            while let Some(at) = find(f.src, i, b"android_res/") {
                let begin = at + 12;
                if let Some(len) = f.src[begin..].iter().position(|&b| b != b'/' && !is_java_identifier_part(b)) {
                    let mut url = Vec::with_capacity(len + 1);
                    url.push(b'@');
                    url.extend_from_slice(&f.src[begin..begin + len]);
                    if let Some(u) = parse_url(&url) {
                        if !u.is_framework() {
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
                let custom = f
                    .children(root)
                    .filter(|&c| f.name(c) == b"data")
                    .filter_map(|c| f.attr_str(c, b"class"))
                    .find(|c| !c.is_empty())
                    .map(|c| &c[c.iter().rposition(|&b| b == b'.').map(|i| i + 1).unwrap_or(0)..]);
                match custom {
                    Some(class) if class.ends_with(b"Binding") => w.event(BINDING, u32::MAX, 0, 0, class, 0, resource.as_bytes(), F_DATA_BINDING),
                    // A class of any other name: lintel only notes the names in code that end in
                    // `Binding`, so it takes this one as used.
                    Some(_) => w.reach(0, LAYOUT, resource.as_bytes()),
                    None => w.event(BINDING, u32::MAX, 0, 0, &binding_class(resource), 0, resource.as_bytes(), F_DATA_BINDING),
                }
            } else if f.attr_str(root, b"tools:viewBindingIgnore") != Some(b"true") {
                w.event(BINDING, u32::MAX, 0, 0, &binding_class(resource), 0, resource.as_bytes(), 0);
            }
        }
    }

    // --- Kotlin ---------------------------------------------------------------------------

    fn wants_kt_file(&self) -> bool {
        true
    }

    /// `R.type.name`, as lint's `ResourceReference` reads it off a qualified name: the last three
    /// parts, whatever comes before; a framework resource when what comes before is `android`
    /// (or the file imports `android.R`), and then not this project's.
    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let toks = f.toks();
        let n = toks.len();
        // Other names `R` goes by in this file (`import a.b.R as AppR`), and whether each is
        // android's.
        let mut aliases: Vec<(&[u8], bool)> = Vec::new();
        let mut imports_android_r = false;
        for i in 0..n {
            let t = toks[i];
            if t.kind != T::Ident {
                continue;
            }
            let text = t.text(f.src);
            let is_r = text == b"R";
            let alias = if is_r || aliases.is_empty() { None } else { aliases.iter().find(|(a, _)| *a == text) };
            if !is_r && alias.is_none() {
                if text.len() > 7 && text.ends_with(b"Binding") {
                    out.fact(EVENT, u32::MAX, t.start, text, b"", b"", BINDING_USE | (i as u64) << 32);
                }
                continue;
            }
            // What comes before: `android.` and nothing more is the framework's R.
            let qualified = i >= 2 && toks[i - 1].kind == T::Dot && toks[i - 2].kind == T::Ident;
            let android = qualified && toks[i - 2].text(f.src) == b"android" && !(i >= 3 && toks[i - 3].kind == T::Dot);
            if is_r && i + 1 < n && toks[i + 1].kind != T::Dot && toks[i + 1].kind != T::SafeAccess {
                if i + 2 < n && toks[i + 1].kind == T::As && toks[i + 2].kind == T::Ident {
                    aliases.push((toks[i + 2].text(f.src), android));
                } else if android && i >= 3 && toks[i - 3].kind == T::Ident && toks[i - 3].soft() == Soft::Import {
                    imports_android_r = true;
                }
                continue;
            }
            // `R?.string?.name` is the same qualified name to lint.
            let dot = |k: T| k == T::Dot || k == T::SafeAccess;
            if !(i + 4 < n && dot(toks[i + 1].kind) && toks[i + 2].kind == T::Ident && dot(toks[i + 3].kind) && toks[i + 4].kind == T::Ident) {
                continue;
            }
            let framework = match alias {
                Some(&(_, android_alias)) => android_alias,
                None => android || (!qualified && imports_android_r),
            };
            if framework {
                continue;
            }
            let Some(ty) = type_from_class(toks[i + 2].text(f.src)) else { continue };
            let mut name = toks[i + 4].text(f.src);
            if name.len() > 2 && name[0] == b'`' {
                name = &name[1..name.len() - 1];
            }
            out.fact(EVENT, u32::MAX, t.start, name, b"", b"", REACH | (ty as u64) << 8 | (i as u64) << 32);
        }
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
                            if !url.is_framework() {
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
        // The events of each file, together.
        let mut files: Vec<FileEvents> = Vec::new();
        for (i, e) in events.iter().enumerate() {
            match files.last_mut() {
                Some(last) if last.file == e.file => last.end = i,
                _ => files.push(FileEvents { file: e.file, start: i, end: i, asset: usize::MAX }),
            }
        }
        for (i, a) in assets.iter().enumerate() {
            files.push(FileEvents { file: a.fact.file, start: 0, end: 0, asset: i });
        }

        let modules = p.modules.len();
        let mut reported: HashSet<(u32, u32)> = HashSet::new();
        if modules == 0 {
            // No Gradle build: one application, as for lint's command line.
            let unit = Unit { uses: None, reports: None, gradle: false };
            run_unit(p, out, events, &assets, &files, &unit, &mut reported);
            return;
        }
        let mut flags = vec![0u64; modules];
        for fact in p.own(MODULE) {
            let m = p.module(fact.file);
            if m != u32::MAX {
                flags[m as usize] |= fact.n;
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
            run_unit(p, out, events, &assets, &files, &unit, &mut reported);
        }
    }
}

/// The path in `project(":a:b")`, when the call is a dependency of the module's main code:
/// `implementation`/`api`/`compileOnly`/`runtimeOnly` in the script's own `dependencies { }`, or
/// in those of the `commonMain`/`androidMain` source sets of a multiplatform module. Test and
/// build-type configurations are left out: they are not what an application is built from, or
/// not in every variant.
fn main_dependency<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    let path = plain_string(f, arg_expression(f, value_args(f, call).next()?)?)?;
    let arg = tree.parent_of(call)?;
    let list = tree.parent_of(arg)?;
    let configuration = tree.parent_of(list)?;
    if tree.k(arg) != K::ValueArgument || tree.k(configuration) != K::Call {
        return None;
    }
    if !matches!(callee_name(f, configuration)?, b"implementation" | b"api" | b"compileOnly" | b"runtimeOnly") {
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
    Some(Asset { fact, ty, name: field_name(file_resource_name(file_name).as_bytes()) })
}

/// The events of one file (`events[start..=end]`), or one asset.
struct FileEvents {
    file: u32,
    start: usize,
    end: usize,
    asset: usize,
}

/// What lint analyses as one application.
struct Unit {
    /// The modules whose files count as uses and declarations (`None`: every file).
    uses: Option<Vec<bool>>,
    /// The modules whose resources are reported (`None`: every file).
    reports: Option<Vec<bool>>,
    gradle: bool,
}

/// A resource in lint's model.
struct Node<'p> {
    ty: u8,
    name: &'p [u8],
    declared: bool,
    reachable: bool,
    public: bool,
    /// One of its declarations is under a `<!--suppress -->` comment for its issue.
    suppressed: bool,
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
        self.nodes.push(Node { ty, name, declared: false, reachable: false, public: false, suppressed: false, refs: Vec::new(), declarations: Vec::new() });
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

/// The path of a resource file, in the parts lint orders its visits by.
struct ResPath<'a> {
    /// `…/src/main/res`.
    root: &'a str,
    /// `values-es`.
    dir: &'a str,
    name: &'a str,
}

fn res_path(path: &str) -> ResPath<'_> {
    let (rest, name) = path.rsplit_once('/').unwrap_or(("", path));
    let (root, dir) = rest.rsplit_once('/').unwrap_or(("", rest));
    ResPath { root, dir, name }
}

fn run_unit<'p>(p: &'p Project, out: &mut ProjectSink, events: &'p [Fact], assets: &'p [Asset<'p>], files: &[FileEvents], unit: &Unit, reported: &mut HashSet<(u32, u32)>) {
    // lint's order: the manifest; then each `res` folder, its folders by name and their files
    // by name; then code.
    let mut order: Vec<&FileEvents> = files
        .iter()
        .filter(|fe| match &unit.uses {
            None => true,
            Some(uses) => {
                let m = p.module(fe.file);
                m != u32::MAX && uses[m as usize]
            }
        })
        .collect();
    let class = |fe: &FileEvents| -> u8 {
        match p.files[fe.file as usize].kind {
            FileKind::Xml(XmlKind::Manifest) => 0,
            FileKind::Xml(_) | FileKind::Asset => 1,
            _ => 2,
        }
    };
    order.sort_by(|a, b| {
        let (ca, cb) = (class(a), class(b));
        ca.cmp(&cb).then_with(|| {
            let (pa, pb) = (p.path(a.file), p.path(b.file));
            if ca != 1 {
                return pa.cmp(pb);
            }
            let (ra, rb) = (res_path(pa), res_path(pb));
            // `main` before the other source sets.
            let main = |r: &str| !r.ends_with("src/main/res");
            (p.module(a.file), main(ra.root), ra.root, ra.dir, ra.name).cmp(&(p.module(b.file), main(rb.root), rb.root, rb.dir, rb.name))
        })
    });

    let mut model = Model { nodes: Vec::new(), index: HashMap::new() };
    let mut keep: Vec<&[u8]> = Vec::new();
    let mut discard: Vec<&[u8]> = Vec::new();
    let mut bindings: Vec<(&[u8], &[u8], bool)> = Vec::new();
    let mut binding_uses: HashSet<&[u8]> = HashSet::new();
    let mut in_order: Vec<&Fact> = Vec::new();
    for fe in order {
        if fe.asset != usize::MAX {
            let a = &assets[fe.asset];
            let i = model.add(a.ty, &a.name) as usize;
            model.nodes[i].declared = true;
            model.nodes[i].declarations.push(a.fact);
            // res/raw/keep.xml is the shrinker's keep file whatever is in it; so is keep.png.
            if a.ty == RAW && &*a.name == b"keep" {
                model.nodes[i].reachable = true;
            }
            continue;
        }
        in_order.clear();
        in_order.extend(&events[fe.start..=fe.end]);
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
                    node.suppressed |= flags & F_SUPPRESSED != 0;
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
                if url.is_framework() {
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

    // The second pass: an unused resource suppressed where it is declared is kept, and what it
    // refers to with it.
    let issue_of = |ty: u8| if ty == ID { &UNUSED_IDS } else { &UNUSED_RESOURCES };
    let suppressed = |fact: &Fact, issue: &RuleMeta| {
        let ignore = p.s(fact.ignore);
        !ignore.is_empty() && ignore.split(|&b| b == b',').any(|id| ignore_names(id, issue))
    };
    let kept: Vec<u32> = unused
        .iter()
        .copied()
        .filter(|&i| {
            let n = &model.nodes[i as usize];
            n.suppressed || n.declarations.iter().any(|d| suppressed(d, issue_of(n.ty)))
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
            let len = res_path(p.path(d.file)).dir.len();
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
                if module == u32::MAX || !reports[module as usize] {
                    continue;
                }
                // Only the source set every variant has.
                let path = p.path(d.file);
                let in_module = path[p.modules[module as usize].len()..].trim_start_matches('/');
                if !(in_module.starts_with("src/main/res/") || in_module.starts_with("src/androidMain/res/") || in_module.starts_with("res/")) {
                    continue;
                }
            }
            if reported.insert((d.file, d.off)) {
                out.report(issue_of(node.ty), d, format!("The resource `R.{}.{}` appears to be unused", TYPES[node.ty as usize], String::from_utf8_lossy(node.name)));
            }
        }
    }
}
