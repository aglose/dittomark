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
//! - a cycle is reported at the first reference lint recorded for its last member.
//!
//! Not reproduced: `<string name="x">@string</string>` (a reference with nothing after the type)
//! makes lint throw in `substring`; lintel reports nothing for it. And the order of a module's
//! source sets, which lint takes from the build (main first) and lintel from their paths: it
//! decides which of two definitions of one resource a cycle is reported at.

use crate::rules::prelude::*;
use std::borrow::Cow;
use std::cmp::Ordering;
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

/// Issues of this detector that lintel does not report, with the reason for each.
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
        // The resource type a file of this folder is, which is also the only type of reference
        // the attribute visitor follows in it. Values files have none: there the elements say.
        let primary: &[u8] = match f.kind {
            XmlKind::Layout => b"layout",
            XmlKind::Drawable => b"drawable",
            XmlKind::Color => b"color",
            XmlKind::Font => b"font",
            _ => b"",
        };
        let stem = f.stem().as_bytes();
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
                        let v = f.attr_value(a);
                        if v.starts_with(b"@layout/") {
                            // The whole value is handed on, so it never equals the layout's name
                            // here; the attribute visitor below reports the self include.
                            reference(e, a.name_start, b"layout", stem, v, seq, out);
                        }
                    }
                }
                tag @ (b"color" | b"string" | b"dimen") => value_text(f, e, tag, seq, out),
                b"font" => {
                    if let Some(a) = f.android(e, b"font") {
                        let v = f.attr_value(a);
                        if v.starts_with(b"@font/") {
                            reference(e, a.name_start, b"font", stem, &trim(v)[6..], seq, out);
                        }
                    }
                }
                _ => {}
            }
            if primary.is_empty() {
                continue;
            }
            for a in f.attrs(e) {
                let v = f.attr_value(a);
                if v.len() <= primary.len() + 1 || v[0] != b'@' || !v[1..].starts_with(primary) {
                    continue;
                }
                let Some((ty, name)) = parse_url(v) else { continue };
                if ty != primary || f.prefix(a) == b"tools" {
                    continue;
                }
                // lint meets an element's attributes in the order of their names (its DOM keeps
                // them sorted), after the element itself.
                let rank = f.attrs(e).iter().filter(|o| f.attr_name(o) < f.attr_name(a)).count() as u64;
                reference(e, a.name_start, primary, stem, name, seq | 0x8000 | rank, out);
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
        // lint's order: a module at a time, folders by name, files by name, then as visited.
        let mut refs: Vec<&Fact> = facts.iter().collect();
        refs.sort_by(|x, y| {
            p.module(x.file).cmp(&p.module(y.file)).then_with(|| visit_order(p.path(x.file), p.path(y.file))).then(x.n.cmp(&y.n))
        });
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
/// a drawable file: reported at the element.
fn file_item(f: &XmlFile, e: u32, ty: &[u8], prefix: &[u8], stem: &[u8], seq: u64, out: &mut Sink) {
    if let Some(v) = f.android_str(e, ty) {
        if v.starts_with(prefix) {
            reference(e, f.elem(e).start, ty, stem, &v[prefix.len()..], seq, out);
        }
    }
}

/// `<item type="string" name="a">@string/b</item>`: an alias. lint records it without asking
/// whether it points at itself.
fn alias_item(f: &XmlFile, e: u32, seq: u64, out: &mut Sink) {
    let Some(ty) = f.attr_str(e, b"type") else { return };
    if !is_resource_type(ty) {
        return;
    }
    let Some(name) = f.attr_str(e, b"name") else { return };
    let mut k = 0;
    text_nodes(f, e, |off, raw| {
        let text = decode(raw);
        if text.first() == Some(&b'@') && text[1..].starts_with(ty) {
            out.fact(REFERENCE, e, off, ty, name, trim(&text), seq | k);
        }
        k += 1;
        true
    });
}

/// `<color name="a">@color/b</color>`, and the same for `string` and `dimen`.
fn value_text(f: &XmlFile, e: u32, tag: &[u8], seq: u64, out: &mut Sink) {
    let el = f.elem(e);
    if el.content_end == el.open_end {
        return;
    }
    let mut k = 0;
    text_nodes(f, e, |off, raw| {
        let text = decode(raw);
        if text.first() == Some(&b'@') && text[1..].starts_with(tag) {
            let t = trim(&text);
            // lint takes what follows `@color/` by position; with nothing there it throws.
            if t.len() >= tag.len() + 2 {
                reference(e, off, tag, f.attr_str(e, b"name").unwrap_or(b""), &t[tag.len() + 2..], seq | k, out);
            }
        }
        k += 1;
        true
    });
}

fn style(f: &XmlFile, e: u32, seq: u64, out: &mut Sink) {
    let name_attr = f.attr(e, b"name");
    let parent_attr = f.attr(e, b"parent");
    if let (Some(pa), Some(na)) = (parent_attr, name_attr) {
        let (name, parent) = (f.attr_value(na), f.attr_value(pa));
        if parent.starts_with(b"@style/") && parent[7..].starts_with(name) && parent[7 + name.len()..].starts_with(b".") {
            out.report_attr(
                &RESOURCE_CYCLE,
                e,
                pa,
                format!(
                    "Potential cycle: `{}` is the implied parent of `{}` and this defines the opposite",
                    String::from_utf8_lossy(name),
                    String::from_utf8_lossy(&parent[7..])
                ),
            );
            // lint returns here, and so never looks at this style's items.
            return;
        }
        if !parent.is_empty() && !parent.starts_with(b"@android:style/") {
            let parent_name = match parent.iter().rposition(|&b| b == b'/') {
                Some(i) => &parent[i + 1..],
                None => parent,
            };
            reference(e, pa.name_start, b"style", name, parent_name, seq, out);
            if parent[0] == b'@' && !contains(parent, b"style/") {
                out.report_attr(&RESOURCE_CYCLE, e, pa, INVALID_PARENT_MESSAGE);
                out.fact(INVALID_PARENT, e, pa.name_start, b"", b"", b"", 0);
            }
        }
    } else if let Some(na) = name_attr {
        // No parent attribute: `A.B` extends `A`.
        let name = f.attr_value(na);
        if let Some(i) = name.iter().rposition(|&b| b == b'.') {
            if i > 0 {
                out.fact(REFERENCE, e, na.name_start, b"style", name, &name[..i], seq);
            }
        }
    }
    for item in f.children(e) {
        if f.attr_str(item, b"name") == Some(b"android:id") {
            crash_item(f, item, out);
        }
    }
}

/// `<item name="android:id">@+id/x</item>` in a style.
fn crash_item(f: &XmlFile, item: u32, out: &mut Sink) {
    text_nodes(f, item, |_, raw| {
        if raw.is_empty() {
            return true;
        }
        let text = decode(raw);
        // Anything else at the start of a text node, whitespace included, ends lint's look at
        // the item.
        if !text.starts_with(b"@+id/") {
            return false;
        }
        let name = String::from_utf8_lossy(&trim(&text)[5..]).into_owned();
        out.report_elem(
            &AAPT_CRASH,
            f,
            item,
            format!(
                "This construct can potentially crash `aapt` during a build. Change `@+id/{name}` to `@id/{name}` and define the id explicitly using `<item type=\"id\" name=\"{name}\"/>` instead."
            ),
        );
        // The next character is `+`, which ends the scan of this node; later nodes are scanned.
        true
    });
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

/// The order in which lint visits two resource files: folders sorted by name (`values` before
/// `values-v21`), then the files of a folder sorted by name.
pub(super) fn visit_order(a: &str, b: &str) -> Ordering {
    fn split(p: &str) -> (&str, &str) {
        match p.rfind('/') {
            Some(i) => (&p[..i], &p[i + 1..]),
            None => ("", p),
        }
    }
    if a == b {
        return Ordering::Equal;
    }
    split(a).cmp(&split(b))
}

/// The text nodes directly inside an element, as a DOM has them: runs of characters between
/// child elements, comments, processing instructions and CDATA sections (which are nodes of
/// their own, and not text to lint). `each` gets a node's offset and raw text, and says whether
/// to go on.
pub(super) fn text_nodes(f: &XmlFile, e: u32, mut each: impl FnMut(u32, &[u8]) -> bool) {
    let el = f.elem(e);
    let (mut i, end) = (el.open_end as usize, el.content_end as usize);
    let src = f.src;
    let mut child = e + 1;
    while i < end {
        let j = src[i..end].iter().position(|&b| b == b'<').map_or(end, |d| i + d);
        if j > i && !each(i as u32, &src[i..j]) {
            return;
        }
        if j >= end {
            break;
        }
        let rest = &src[j..end];
        let skip = |close: &[u8]| rest.windows(close.len()).position(|w| w == close).map_or(end, |d| j + d + close.len());
        i = if rest.starts_with(b"<!--") {
            skip(b"-->")
        } else if rest.starts_with(b"<![CDATA[") {
            skip(b"]]>")
        } else if rest.starts_with(b"<?") {
            skip(b"?>")
        } else if rest.starts_with(b"<!") {
            skip(b">")
        } else if child < el.end && f.elem(child).start as usize == j {
            let c = f.elem(child);
            child = c.end;
            c.close_end as usize
        } else {
            j + 1
        };
    }
}

/// Text as a DOM gives it: character and predefined entity references replaced.
pub(super) fn decode(raw: &[u8]) -> Cow<'_, [u8]> {
    if !raw.contains(&b'&') {
        return Cow::Borrowed(raw);
    }
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'&' {
            if let Some(len) = raw[i..].iter().take(12).position(|&b| b == b';') {
                let name = &raw[i + 1..i + len];
                let ch = match name {
                    b"amp" => Some('&'),
                    b"lt" => Some('<'),
                    b"gt" => Some('>'),
                    b"quot" => Some('"'),
                    b"apos" => Some('\''),
                    [b'#', b'x', hex @ ..] => std::str::from_utf8(hex).ok().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32),
                    [b'#', dec @ ..] => std::str::from_utf8(dec).ok().and_then(|d| d.parse().ok()).and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = ch {
                    out.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
                    i += len + 1;
                    continue;
                }
            }
        }
        out.push(raw[i]);
        i += 1;
    }
    Cow::Owned(out)
}

/// Java's `String.trim`: characters up to and including the space are whitespace.
pub(super) fn trim(mut t: &[u8]) -> &[u8] {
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

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `ResourceUrl.parse`, as far as its type and name: `@[+][*][namespace:]type/name` or
/// `?[namespace:][type/]name`. The parser takes the first `/` as the end of the type and the first
/// `:` as the end of the namespace, in either order, and the name is what follows the later one.
pub(super) fn parse_url(url: &[u8]) -> Option<(&[u8], &[u8])> {
    let len = url.len();
    let mut pos = 1;
    let theme = match *url.first()? {
        b'?' => true,
        b'@' => {
            if *url.get(pos)? == b'+' {
                pos += 1;
            }
            false
        }
        _ => return None,
    };
    if *url.get(pos)? == b'*' {
        pos += 1;
    }
    let mut name_begin = pos;
    let mut ty: Option<(usize, usize)> = None;
    let mut namespace = false;
    while (ty.is_none() || !namespace) && pos < len {
        match url[pos] {
            b'/' if ty.is_none() => {
                ty = Some((name_begin, pos));
                name_begin = pos + 1;
            }
            b':' if !namespace => {
                if name_begin == pos {
                    return None;
                }
                namespace = true;
                name_begin = pos + 1;
            }
            b'[' => {
                while url[pos] != b']' && pos < len - 1 {
                    pos += 1;
                }
            }
            _ => {}
        }
        pos += 1;
    }
    if len <= name_begin {
        return None;
    }
    let name = &url[name_begin..];
    match ty {
        Some((s, e)) if e > s => {
            let ty = &url[s..e];
            is_resource_type(ty).then_some((ty, name))
        }
        _ if theme => Some((b"attr", name)),
        _ => None,
    }
}

/// `ResourceType.fromXmlValue(…) != null`.
pub(super) fn is_resource_type(ty: &[u8]) -> bool {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn urls() {
        let name = |u: &'static [u8]| parse_url(u).map(|(ty, name)| (std::str::from_utf8(ty).unwrap(), std::str::from_utf8(name).unwrap()));
        assert_eq!(name(b"@layout/main"), Some(("layout", "main")));
        assert_eq!(name(b"@+id/x"), Some(("id", "x")));
        assert_eq!(name(b"@+android:id/x"), Some(("id", "x")));
        assert_eq!(name(b"@*android:id/x"), Some(("id", "x")));
        assert_eq!(name(b"@dimen/pkg:named"), Some(("dimen", "named")));
        assert_eq!(name(b"?attr/x"), Some(("attr", "x")));
        assert_eq!(name(b"?x"), Some(("attr", "x")));
        assert_eq!(name(b"@macro/x"), Some(("macro", "x")));
        for bad in [&b"foo"[..], b"@", b"@+", b"@id", b"@string/", b"@:id/x", b"@foo/bar", b"@declare-styleable/x", b"@{a.b}"] {
            assert_eq!(parse_url(bad), None, "{}", String::from_utf8_lossy(bad));
        }
    }

    #[test]
    fn order_and_text() {
        assert_eq!(visit_order("res/values/a.xml", "res/values-v21/a.xml"), Ordering::Less);
        assert_eq!(visit_order("res/layout/z.xml", "res/values/a.xml"), Ordering::Less);
        assert_eq!(visit_order("res/values/b.xml", "res/values/a.xml"), Ordering::Greater);
        assert_eq!(&*decode(b"&#64;color/a&amp;b&#x32;"), b"@color/a&b2");
        assert_eq!(trim(b" \n@a \t"), b"@a");
    }
}
