//! lint's `ResourceCycleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ResourceCycleDetector.kt`.
//! Issues:
//! - AaptCrash: Potential AAPT crash (xml-local)
//! - ResourceCycle: Cycle in resource definitions (xml-cross)
//!
//! The detector reports a resource that refers to itself where it sees it, and records every
//! other reference (style → parent, layout → included layout, color → color, …) to look for
//! longer cycles when the project has been read. It then runs a second time over the files to
//! find where to report each cycle. Here every reference is a fact, and the search runs in
//! `finish`, over the facts put back in the order lint visits them.
//!
//! What lint does and this file therefore does too:
//! - a self reference in a color or drawable `<item>`, or a `<font>`, is reported twice: once by
//!   the element visitor (at the element, or for `<font>` at the attribute) and once by the
//!   attribute visitor (at the attribute);
//! - text is looked at only when it starts with the reference: leading whitespace hides it;
//! - `Invalid parent reference` has no guard against lint's second pass, so it is reported twice
//!   whenever that pass happens, which is whenever a cycle was found;
//! - the sets of the depth-first search are shared between its starting points, and the nodes of
//!   a found cycle are never taken off the `visiting` set;
//! - a cycle is reported at the first reference lint recorded for its last member;
//! - attributes are asked by namespace (`android:color` of a color `<item>`, `android:font`,
//!   and `tools:` attributes, which are skipped), values and texts are the DOM's (references
//!   decoded), a text node runs across a processing instruction, and CDATA is not text;
//! - in a layout or drawable file the attribute visitor also follows `@layout:id/x` (namespace
//!   `layout`, type `id`): `id` is among the folder's related types;
//! - `AaptCrash` looks at the first text child of the item only, and after a report stops.
//!
//! Not reproduced: `<string name="x">@string</string>` (a reference with nothing after the type)
//! makes lint throw in `substring`; greenlight reports nothing for it.

use crate::rules::prelude::*;
use std::collections::{BTreeMap, HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static AAPT_CRASH: RuleMeta = RuleMeta {
    id: "AaptCrash",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static RESOURCE_CYCLE: RuleMeta = RuleMeta {
    id: "ResourceCycle",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&AAPT_CRASH, &RESOURCE_CYCLE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A reference lint records: `a` the resource type, `b` the resource it is in, `c` what it refers
/// to, as the detector passes it to `recordReference`; `n` its place in lint's visiting order
/// within the file.
const REFERENCE: u16 = 1;
/// A style whose parent is not a style: reported again if lint makes its second pass.
const INVALID_PARENT: u16 = 2;

const INVALID_PARENT_MESSAGE: &str = "Invalid parent reference: expected a @style";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values, XmlKind::Font, XmlKind::Color, XmlKind::Drawable, XmlKind::Layout]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        // The types the attribute visitor follows in a file of this folder
        // (`FolderTypeRelationship.getRelatedResourceTypes`): the folder's own, which a value
        // must name right after its `@`, and for layouts and drawables also `id`, which a value
        // such as `@layout:id/x` (namespace `layout`, type `id`) reaches. Values files have
        // none: there the elements say.
        let (primary, with_id): (&[u8], bool) = match f.kind {
            XmlKind::Layout => (b"layout", true),
            XmlKind::Drawable => (b"drawable", true),
            XmlKind::Color => (b"color", false),
            XmlKind::Font => (b"font", false),
            _ => (b"", false),
        };
        let stem = base_name(f.path);
        for e in f.elems() {
            // lint visits an element, then its attributes, then its children: the element's
            // index, then what was seen on it, is that order.
            let seq = (e as u64) << 16;
            match f.name(e) {
                b"item" => match f.kind {
                    XmlKind::Values => alias_item(f, e, seq, out),
                    XmlKind::Color => file_item(f, e, b"color", b"@color/", stem, seq, out),
                    XmlKind::Drawable => file_item(f, e, b"drawable", b"@drawable/", stem, seq, out),
                    _ => {}
                },
                b"style" => style(f, e, seq, out),
                b"include" => {
                    if let Some(a) = f.attr(e, b"layout") {
                        let v = f.value(a);
                        if v.starts_with(b"@layout/") {
                            // The whole value is handed on, so it never equals the layout's name
                            // here; the attribute visitor below reports the self include.
                            reference(e, a.name_start, b"layout", stem, &v, seq, out);
                        }
                    }
                }
                tag @ (b"color" | b"string" | b"dimen") => value_text(f, e, tag, seq, out),
                b"font" => {
                    if let Some(a) = f.attr_uri(e, ANDROID_URI, b"font") {
                        let v = f.value(a);
                        if v.starts_with(b"@font/") {
                            reference(e, a.name_start, b"font", stem, &java_trim(&v)[6..], seq, out);
                        }
                    }
                }
                _ => {}
            }
            if primary.is_empty() {
                continue;
            }
            // lint meets an element's attributes in the order of their names, after the element.
            for (rank, a) in f.attrs_lint_order(e).enumerate() {
                let raw = f.attr_value(a);
                // Cheap test on the bytes first: a reference starts with `@` (or a reference to
                // a character that is one).
                if raw.first() != Some(&b'@') && raw.first() != Some(&b'&') {
                    continue;
                }
                let v = f.value(a);
                if v.len() < primary.len() + 1 || v[0] != b'@' || !v[1..].starts_with(primary) {
                    // (`@+id/` and `@id/` never start with a folder's type.)
                    continue;
                }
                let Some(url) = parse_ref(&v) else { continue };
                let ty: &[u8] = if url.ty == primary {
                    primary
                } else if with_id && url.ty == b"id" {
                    b"id"
                } else {
                    continue;
                };
                // tools: attributes (`tools:showIn`) are not references, by namespace.
                if f.attr_ns_uri(e, a) == Some(TOOLS_URI) {
                    continue;
                }
                reference(e, a.name_start, ty, stem, url.name, seq | 0x8000 | rank as u64, out);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(REFERENCE);
        if facts.is_empty() {
            return;
        }
        // lint's order: a module at a time, its source sets, folders by name, files by name,
        // then as visited in the file.
        let mut refs: Vec<&Fact> = facts.iter().collect();
        refs.sort_by_key(|r| (p.module(r.file), p.lint_rank(r.file), r.n));
        let mut start = 0;
        while start < refs.len() {
            let module = p.module(refs[start].file);
            let end = start + refs[start..].iter().position(|r| p.module(r.file) != module).unwrap_or(refs.len() - start);
            if cycles(p, &refs[start..end], out) {
                // lint went over the files a second time to place the cycles.
                for fact in p.own(INVALID_PARENT) {
                    if p.module(fact.file) == module {
                        out.report(&RESOURCE_CYCLE, fact, INVALID_PARENT_MESSAGE);
                    }
                }
            }
            start = end;
        }
    }
}

/// `handleReference`: a resource that refers to itself is reported here; any other reference is
/// recorded.
fn reference(e: u32, off: u32, ty: &[u8], from: &[u8], to: &[u8], seq: u64, out: &mut Sink) {
    if from == to {
        let verb = match ty {
            b"layout" => "include",
            b"style" => "extend",
            _ => "reference",
        };
        out.report(&RESOURCE_CYCLE, e, off, format!("{} `{}` should not {verb} itself", display_name(ty), String::from_utf8_lossy(to)));
    } else {
        out.fact(REFERENCE, e, off, ty, from, to, seq);
    }
}

/// `<item android:color="@color/x">` in a color file, `<item android:drawable="@drawable/x">` in
/// a drawable file (`getAttributeNS(ANDROID_URI, …)`): reported at the element.
fn file_item(f: &XmlFile, e: u32, ty: &[u8], prefix: &[u8], stem: &[u8], seq: u64, out: &mut Sink) {
    if let Some(a) = f.attr_uri(e, ANDROID_URI, ty) {
        let v = f.value(a);
        if v.starts_with(prefix) {
            reference(e, f.elem(e).start, ty, stem, &v[prefix.len()..], seq, out);
        }
    }
}

/// The element's text children (not CDATA), each with its value.
fn text_children<'a>(f: &'a XmlFile, e: u32) -> impl Iterator<Item = (TextNode, std::borrow::Cow<'a, [u8]>)> + 'a {
    f.text_nodes(e).filter(|n| !n.cdata).map(move |n| {
        let value = f.node_value(&n);
        (n, value)
    })
}

/// `<item type="string" name="a">@string/b</item>`: an alias. lint records it without asking
/// whether it points at itself.
fn alias_item(f: &XmlFile, e: u32, seq: u64, out: &mut Sink) {
    let Some(ty) = f.value_of(e, b"type") else { return };
    if !is_resource_type(&ty) {
        return;
    }
    let Some(name) = f.value_of(e, b"name") else { return };
    for (k, (node, text)) in text_children(f, e).enumerate() {
        if text.first() == Some(&b'@') && text[1..].starts_with(&ty) {
            // Where lint's `getLocation(textNode)` puts it.
            let off = f.text_location(&node).off;
            out.fact(REFERENCE, e, off, &ty, &name, java_trim(&text), seq | k as u64);
        }
    }
}

/// `<color name="a">@color/b</color>`, and the same for `string` and `dimen`.
fn value_text(f: &XmlFile, e: u32, tag: &[u8], seq: u64, out: &mut Sink) {
    let el = f.elem(e);
    if el.content_end == el.open_end {
        return;
    }
    for (k, (node, text)) in text_children(f, e).enumerate() {
        if text.first() == Some(&b'@') && text[1..].starts_with(tag) {
            let off = f.text_location(&node).off;
            let t = java_trim(&text);
            // lint takes what follows `@color/` by position; with nothing there it throws.
            if t.len() >= tag.len() + 2 {
                let name = f.value_of(e, b"name").unwrap_or_default();
                reference(e, off, tag, &name, &t[tag.len() + 2..], seq | k as u64, out);
            }
        }
    }
}

fn style(f: &XmlFile, e: u32, seq: u64, out: &mut Sink) {
    let name_attr = f.attr(e, b"name");
    let parent_attr = f.attr(e, b"parent");
    if let (Some(pa), Some(na)) = (parent_attr, name_attr) {
        let (name, parent) = (f.value(na), f.value(pa));
        if parent.starts_with(b"@style/") && parent[7..].starts_with(&name) && parent[7 + name.len()..].starts_with(b".") {
            out.report_attr(
                &RESOURCE_CYCLE,
                e,
                pa,
                format!(
                    "Potential cycle: `{}` is the implied parent of `{}` and this defines the opposite",
                    String::from_utf8_lossy(&name),
                    String::from_utf8_lossy(&parent[7..])
                ),
            );
            // lint returns here, and so never looks at this style's items.
            return;
        }
        if !parent.is_empty() && !parent.starts_with(b"@android:style/") {
            let parent_name = match parent.iter().rposition(|&b| b == b'/') {
                Some(i) => &parent[i + 1..],
                None => &parent[..],
            };
            reference(e, pa.name_start, b"style", &name, parent_name, seq, out);
            if parent[0] == b'@' && !contains(&parent, b"style/") {
                out.report_attr(&RESOURCE_CYCLE, e, pa, INVALID_PARENT_MESSAGE);
                out.fact(INVALID_PARENT, e, pa.name_start, b"", b"", b"", 0);
            }
        }
    } else if let Some(na) = name_attr {
        // No parent attribute: `A.B` extends `A`.
        let name = f.value(na);
        if let Some(i) = name.iter().rposition(|&b| b == b'.') {
            if i > 0 {
                out.fact(REFERENCE, e, na.name_start, b"style", &name, &name[..i], seq);
            }
        }
    }
    for item in f.children(e) {
        if f.value_of(item, b"name").as_deref() == Some(b"android:id") {
            crash_item(f, item, out);
        }
    }
}

/// `<item name="android:id">@+id/x</item>` in a style. lint looks at the first text child only
/// (CDATA is not text): at its first character, anything but `@+id/` ends the look, and after a
/// report the next character, `+`, ends it too.
fn crash_item(f: &XmlFile, item: u32, out: &mut Sink) {
    let Some(node) = f.text_nodes(item).find(|n| !n.cdata) else { return };
    let text = f.node_value(&node);
    if !text.starts_with(b"@+id/") {
        return;
    }
    let name = String::from_utf8_lossy(&java_trim(&text)[5..]).into_owned();
    out.report_elem(
        &AAPT_CRASH,
        f,
        item,
        format!(
            "This construct can potentially crash `aapt` during a build. Change `@+id/{name}` to `@id/{name}` and define the id explicitly using `<item type=\"id\" name=\"{name}\"/>` instead."
        ),
    );
}

/// Find the cycles among one module's references and report them. Whether there were any.
fn cycles(p: &Project, refs: &[&Fact], out: &mut ProjectSink) -> bool {
    struct Graph<'a> {
        /// A resource and what it refers to, in the order recorded. Sorted by name, as lint's
        /// `TreeMap` is.
        edges: BTreeMap<&'a [u8], Vec<&'a [u8]>>,
        /// The first reference lint's second pass records for a resource.
        first: HashMap<&'a [u8], &'a Fact>,
    }
    let mut graphs: BTreeMap<&[u8], Graph> = BTreeMap::new();
    for &r in refs {
        let g = graphs.entry(p.s(r.a)).or_insert_with(|| Graph { edges: BTreeMap::new(), first: HashMap::new() });
        let (from, to) = (p.s(r.b), p.s(r.c));
        g.first.entry(from).or_insert(r);
        // `recordReference`: framework resources are not followed; of `@type/name` the name is kept.
        if to.is_empty() || to.starts_with(b"@android:") {
            continue;
        }
        let target = match (to[0] == b'@', to.iter().position(|&b| b == b'/')) {
            (true, Some(i)) => &to[i + 1..],
            _ => to,
        };
        g.edges.entry(from).or_default().push(target);
    }
    let mut found = false;
    for (ty, g) in &graphs {
        let mut visiting: HashSet<&[u8]> = HashSet::new();
        let mut visited: HashSet<&[u8]> = HashSet::new();
        let mut seen: HashSet<&[u8]> = HashSet::new();
        for &from in g.edges.keys() {
            if seen.contains(from) {
                continue;
            }
            let Some(mut chain) = dfs(&g.edges, from, &mut visiting, &mut visited) else { continue };
            // A resource that refers to itself (an alias item, which is recorded unasked) makes a
            // chain of two, which lint leaves alone.
            if chain.len() <= 2 {
                continue;
            }
            seen.extend(chain.iter().copied());
            chain.reverse();
            found = true;
            // Each member that has a location takes the report in turn; the last one keeps it.
            let Some(at) = chain.iter().rev().find_map(|item| g.first.get(item)) else { continue };
            let mut message = format!("{} Resource definition cycle: ", display_name(ty));
            for (i, item) in chain.iter().enumerate() {
                if i > 0 {
                    message.push_str(" => ");
                }
                message.push_str(&String::from_utf8_lossy(item));
            }
            out.report(&RESOURCE_CYCLE, at, message);
        }
    }
    found
}

/// lint's depth-first search, as written: on finding a node that is being visited it returns the
/// path back to the start, and the nodes on that path stay in `visiting`.
fn dfs<'a>(
    map: &BTreeMap<&'a [u8], Vec<&'a [u8]>>,
    from: &'a [u8],
    visiting: &mut HashSet<&'a [u8]>,
    visited: &mut HashSet<&'a [u8]>,
) -> Option<Vec<&'a [u8]>> {
    visiting.insert(from);
    visited.insert(from);
    if let Some(targets) = map.get(from) {
        for &target in targets {
            if visiting.contains(target) {
                return Some(vec![target, from]);
            } else if visited.contains(target) {
                continue;
            }
            if let Some(mut chain) = dfs(map, target, visiting, visited) {
                chain.push(from);
                return Some(chain);
            }
        }
    }
    visiting.remove(from);
    None
}

/// `Lint.getBaseName` of a file: its name up to the first dot (unless the name starts with one).
fn base_name(path: &str) -> &[u8] {
    let file = path.rsplit('/').next().unwrap_or(path);
    match file.find('.') {
        Some(i) if i > 0 => file[..i].as_bytes(),
        _ => file.as_bytes(),
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `ResourceType.fromXmlValue(…) != null`.
fn is_resource_type(ty: &[u8]) -> bool {
    matches!(
        ty,
        b"anim"
            | b"animator"
            | b"array"
            | b"attr"
            | b"bool"
            | b"color"
            | b"dimen"
            | b"drawable"
            | b"font"
            | b"fraction"
            | b"id"
            | b"integer"
            | b"interpolator"
            | b"layout"
            | b"menu"
            | b"mipmap"
            | b"navigation"
            | b"plurals"
            | b"raw"
            | b"string"
            | b"style"
            | b"transition"
            | b"xml"
            | b"sample"
            | b"_aapt"
            | b"overlayable"
            | b"macro"
    )
}

/// `ResourceType.getDisplayName()`.
fn display_name(ty: &[u8]) -> &'static str {
    match ty {
        b"anim" => "Animation",
        b"animator" => "Animator",
        b"array" => "Array",
        b"attr" => "Attr",
        b"bool" => "Boolean",
        b"color" => "Color",
        b"dimen" => "Dimension",
        b"drawable" => "Drawable",
        b"font" => "Font",
        b"fraction" => "Fraction",
        b"id" => "ID",
        b"integer" => "Integer",
        b"interpolator" => "Interpolator",
        b"layout" => "Layout",
        b"menu" => "Menu",
        b"mipmap" => "Mip Map",
        b"navigation" => "Navigation",
        b"plurals" => "Plurals",
        b"raw" => "Raw",
        b"string" => "String",
        b"style" => "Style",
        b"transition" => "Transition",
        b"xml" => "XML",
        b"sample" => "Sample data",
        b"_aapt" => "Aapt Attribute",
        b"overlayable" => "Overlayable tag",
        b"macro" => "Macro resource replacement",
        _ => "",
    }
}

