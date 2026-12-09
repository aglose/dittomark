//! lint's `RelativeOverlapDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RelativeOverlapDetector.java`.
//! Issues:
//! - RelativeOverlap: Overlapping items in RelativeLayout (xml-local)
//!
//! lint sorts the children of a RelativeLayout into those at the top and those at the bottom,
//! follows `toLeftOf`/`toRightOf` chains, and warns about a left-most and a right-most child of
//! one row when one of them, or a view chained to it, has text that can grow.
//!
//! Three things in lint's implementation decide details of what is reported, and are kept:
//! - A child without an id is named `Tag-N`, where N is its position among *all* the DOM nodes of
//!   the layout: text between the tags (the line breaks, usually), comments and CDATA sections
//!   count, processing instructions do not. The name appears in the message.
//! - The children are kept in a `java.util.HashMap` keyed by that name, so two children with one
//!   id are one entry (the later one), and the children are processed in the map's iteration
//!   order, which decides the outcome when alignments refer to each other in a circle. The order
//!   is computed here from Java's `String.hashCode`, as the map would.
//! - An `@+id/x` and an `@id/x` are the same name: lint drops the first `@+`'s plus sign.
//!
//! Names are compared as written: an id spelled with a character reference in one place and
//! without it in another (`@id/b&#65;` and `@id/bA`) is two names here and one in lint.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static RELATIVE_OVERLAP: RuleMeta = RuleMeta {
    id: "RelativeOverlap",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RELATIVE_OVERLAP];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["RelativeLayout", "android.support.percent.PercentRelativeLayout"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // It takes two children to overlap.
        let mut children = f.children(e);
        if children.next().is_none() || children.next().is_none() {
            return;
        }
        let mut nodes = collect(f, e);
        if nodes.len() < 2 {
            return;
        }
        let order = iteration_order(&nodes);
        for &i in &order {
            process(f, &mut nodes, i);
        }
        let (mut grow_left, mut grow_right) = (Vec::new(), Vec::new());
        for &right in &order {
            if !nodes[right].last_left || skip(f, &nodes[right]) {
                continue;
            }
            grow_left.clear();
            can_grow(f, &nodes, right, false, &mut grow_left);
            for &left in &order {
                if left == right || !nodes[left].last_right || skip(f, &nodes[left]) || nodes[left].bucket != nodes[right].bucket {
                    continue;
                }
                grow_right.clear();
                can_grow(f, &nodes, left, true, &mut grow_right);
                if grow_left.is_empty() && grow_right.is_empty() {
                    continue;
                }
                for &n in &grow_left {
                    if !grow_right.contains(&n) {
                        grow_right.push(n);
                    }
                }
                // The one on the right is blamed unless only the one on the left can grow.
                let (blame, other) = if !grow_right.contains(&right) && grow_right.contains(&left) { (left, right) } else { (right, left) };
                let mut message = String::with_capacity(96);
                message.push('`');
                nodes[blame].key.write(&mut message);
                message.push_str("` can overlap `");
                nodes[other].key.write(&mut message);
                message.push_str("` if ");
                for (k, &n) in grow_right.iter().enumerate() {
                    if k > 0 {
                        message.push_str(", ");
                    }
                    // A view is named by its text, if it has one.
                    match f.android_str(nodes[n].elem, b"text") {
                        Some(text) if !text.is_empty() => uniform(text).write(&mut message),
                        _ => nodes[n].key.write(&mut message),
                    }
                }
                message.push_str(if grow_right.len() > 1 { " grow" } else { " grows" });
                message.push_str(" due to localized text expansion");
                let at = nodes[blame].elem;
                out.report(&RELATIVE_OVERLAP, at, element_location(f, at), message);
            }
        }
    }
}

const TOP: u8 = 1;
const BOTTOM: u8 = 2;
const SKIP: u8 = 3;
const NONE: usize = usize::MAX;

/// The name lint knows a child by: its `android:id` with the plus of `@+` removed (the two
/// pieces around the plus), or its tag and its position among the layout's DOM nodes.
#[derive(Clone, Copy)]
enum Key<'a> {
    Id(&'a [u8], &'a [u8]),
    Anonymous(&'a [u8], u32),
}

impl Key<'_> {
    /// The name's bytes, to `f`; stops early when `f` says so.
    fn each(&self, mut f: impl FnMut(u8) -> bool) -> bool {
        let mut digits = [0u8; 10];
        let (a, b, c) = self.parts(&mut digits);
        a.iter().chain(b).chain(c).all(|&c| f(c))
    }

    /// The name in three pieces; `digits` is room for the position of an anonymous child.
    fn parts<'b>(&'b self, digits: &'b mut [u8; 10]) -> (&'b [u8], &'b [u8], &'b [u8]) {
        match *self {
            Key::Id(a, b) => (a, b, &[]),
            Key::Anonymous(tag, index) => {
                let mut at = digits.len();
                let mut n = index;
                loop {
                    at -= 1;
                    digits[at] = b'0' + (n % 10) as u8;
                    n /= 10;
                    if n == 0 {
                        break;
                    }
                }
                (tag, b"-", &digits[at..])
            }
        }
    }

    fn same(&self, other: &Key) -> bool {
        let (mut d1, mut d2) = ([0u8; 10], [0u8; 10]);
        let (a, b, c) = self.parts(&mut d1);
        let (x, y, z) = other.parts(&mut d2);
        a.len() + b.len() + c.len() == x.len() + y.len() + z.len() && a.iter().chain(b).chain(c).eq(x.iter().chain(y).chain(z))
    }

    /// Java's `String.hashCode`: over UTF-16 code units.
    fn java_hash(&self) -> i32 {
        let mut h: i32 = 0;
        let mut add = |unit: u32| h = h.wrapping_mul(31).wrapping_add(unit as i32);
        let (mut code, mut more) = (0u32, 0u8);
        self.each(|b| {
            if b < 0x80 {
                add(b as u32);
            } else if b >= 0xC0 {
                more = if b >= 0xF0 { 3 } else if b >= 0xE0 { 2 } else { 1 };
                code = (b as u32) & (0x3F >> more);
            } else if more > 0 {
                code = (code << 6) | (b as u32 & 0x3F);
                more -= 1;
                if more == 0 {
                    if code >= 0x10000 {
                        let c = code - 0x10000;
                        add(0xD800 + (c >> 10));
                        add(0xDC00 + (c & 0x3FF));
                    } else {
                        add(code);
                    }
                }
            }
            true
        });
        h
    }

    /// The name as text, for a message: entities resolved, as lint's parser has done.
    fn write(&self, out: &mut String) {
        let mut bytes = Vec::with_capacity(32);
        self.each(|b| {
            bytes.push(b);
            true
        });
        let text = String::from_utf8_lossy(&bytes);
        if text.contains('&') {
            unescape(&text, out);
        } else {
            out.push_str(&text);
        }
    }
}

/// The predefined and numeric character references of an attribute value.
fn unescape(text: &str, out: &mut String) {
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';') else { break };
        let name = &rest[1..end];
        let c = match name {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => {
                let code = match name.strip_prefix("#x") {
                    Some(hex) => u32::from_str_radix(hex, 16).ok(),
                    None => name.strip_prefix('#').and_then(|d| d.parse().ok()),
                };
                code.and_then(char::from_u32)
            }
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
}

/// lint's `uniformId`: `value.replaceFirst("@\\+", "@")`.
fn uniform(value: &[u8]) -> Key<'_> {
    match value.windows(2).position(|w| w == b"@+") {
        Some(i) => Key::Id(&value[..i + 1], &value[i + 2..]),
        None => Key::Id(value, &value[..0]),
    }
}

struct Node<'a> {
    key: Key<'a>,
    elem: u32,
    processed: bool,
    /// 0 until known, then `TOP`, `BOTTOM` or `SKIP`.
    bucket: u8,
    to_left: usize,
    to_right: usize,
    last_left: bool,
    last_right: bool,
}

/// The layout's children as lint's map holds them: one per name, in the order the names were
/// first seen, a later child of the same name taking the place of the earlier one.
fn collect<'a>(f: &XmlFile<'a>, parent: u32) -> Vec<Node<'a>> {
    let mut nodes: Vec<Node<'a>> = Vec::new();
    let src = f.src;
    let mut index = 0u32;
    let mut at = f.elem(parent).open_end as usize;
    for child in f.children(parent) {
        let el = f.elem(child);
        index += dom_nodes(src.get(at..el.start as usize).unwrap_or(&[]));
        at = el.close_end as usize;
        let key = match f.android_str(child, b"id") {
            Some(id) if !id.is_empty() => uniform(id),
            _ => Key::Anonymous(f.name(child), index),
        };
        index += 1;
        match nodes.iter_mut().find(|n| n.key.same(&key)) {
            Some(n) => n.elem = child,
            None => nodes.push(Node { key, elem: child, processed: false, bucket: 0, to_left: NONE, to_right: NONE, last_left: true, last_right: true }),
        }
    }
    nodes
}

/// How many DOM nodes lint's parser makes of what stands between two elements: one for each
/// comment, one for each CDATA section that is not empty, and one for each run of text between
/// them. A processing instruction makes none and does not end a run of text.
fn dom_nodes(gap: &[u8]) -> u32 {
    let mut count = 0;
    let mut text = false;
    let mut i = 0;
    while i < gap.len() {
        if gap[i] != b'<' {
            text = true;
            i += 1;
            continue;
        }
        let rest = &gap[i..];
        let (skip, close): (usize, &[u8]) = if rest.starts_with(b"<!--") {
            (4, b"-->")
        } else if rest.starts_with(b"<![CDATA[") {
            (9, b"]]>")
        } else if rest.starts_with(b"<?") {
            (2, b"?>")
        } else {
            text = true;
            i += 1;
            continue;
        };
        let body = &rest[skip..];
        let end = body.windows(close.len()).position(|w| w == close).unwrap_or(body.len());
        if skip != 2 {
            count += text as u32;
            text = false;
            if skip == 4 || end > 0 {
                count += 1;
            }
        }
        i += skip + end + close.len();
    }
    count + text as u32
}

/// The order in which a `java.util.HashMap` holding these names iterates: by bucket of the
/// table, and within a bucket in the order the names went in.
fn iteration_order(nodes: &[Node]) -> Vec<usize> {
    // The table starts with 16 buckets and doubles whenever it is more than three quarters full.
    let mut capacity = 16usize;
    while nodes.len() > capacity / 4 * 3 {
        capacity *= 2;
    }
    let mut order: Vec<(usize, usize)> = nodes
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let h = n.key.java_hash() as u32;
            (((h ^ (h >> 16)) as usize) & (capacity - 1), i)
        })
        .collect();
    order.sort_unstable();
    order.into_iter().map(|(_, i)| i).collect()
}

fn has(f: &XmlFile, n: &Node, name: &[u8]) -> bool {
    f.android(n.elem, name).is_some()
}

fn is_true(f: &XmlFile, n: &Node, name: &[u8]) -> bool {
    f.android_str(n.elem, name) == Some(b"true")
}

/// The child an attribute such as `layout_toLeftOf` names.
fn named(f: &XmlFile, nodes: &[Node], i: usize, attr: &[u8]) -> usize {
    match f.android_str(nodes[i].elem, attr) {
        Some(v) if !v.is_empty() => {
            let key = uniform(v);
            nodes.iter().position(|n| n.key.same(&key)).unwrap_or(NONE)
        }
        _ => NONE,
    }
}

/// lint's `LayoutNode.processNode`: which row the child is in, and what is beside it.
fn process(f: &XmlFile, nodes: &mut [Node], i: usize) {
    if nodes[i].processed {
        return;
    }
    nodes[i].processed = true;
    // lint keeps the row in a field and writes it as it goes, so a child that is asked for its
    // row from inside this loop (two children aligned to each other) sees what is there so far.
    let n = &nodes[i];
    let invisible = matches!(f.android_str(n.elem, b"visibility"), Some(b"gone") | Some(b"invisible"));
    if invisible || has(f, n, b"layout_alignRight") || has(f, n, b"layout_alignEnd") || has(f, n, b"layout_alignLeft") || has(f, n, b"layout_alignStart") {
        nodes[i].bucket = SKIP;
    } else if is_true(f, n, b"layout_alignParentTop") {
        nodes[i].bucket = TOP;
    } else if is_true(f, n, b"layout_alignParentBottom") {
        nodes[i].bucket = BOTTOM;
    } else if has(f, n, b"layout_above") || has(f, n, b"layout_below") {
        nodes[i].bucket = SKIP;
    } else {
        for attr in [&b"layout_alignTop"[..], b"layout_alignBottom", b"layout_alignBaseline"] {
            let other = named(f, nodes, i, attr);
            if other != NONE {
                process(f, nodes, other);
                // Still unknown if the other one is waiting for this one.
                nodes[i].bucket = nodes[other].bucket;
            }
        }
    }
    if nodes[i].bucket == 0 {
        nodes[i].bucket = TOP;
    }
    let mut positioned = false;
    let mut to_left = named(f, nodes, i, b"layout_toStartOf");
    if to_left == NONE {
        to_left = named(f, nodes, i, b"layout_toLeftOf");
    }
    // A circle of references takes the child out of the check.
    let mut n = to_left;
    while n != NONE {
        if n == i {
            to_left = NONE;
            nodes[i].bucket = SKIP;
            break;
        }
        n = nodes[n].to_left;
    }
    nodes[i].to_left = to_left;
    if to_left != NONE {
        nodes[to_left].last_left = false;
        nodes[i].last_right = false;
        positioned = true;
    }
    let mut to_right = named(f, nodes, i, b"layout_toEndOf");
    if to_right == NONE {
        to_right = named(f, nodes, i, b"layout_toRightOf");
    }
    let mut n = to_right;
    while n != NONE {
        if n == i {
            to_right = NONE;
            nodes[i].bucket = SKIP;
            break;
        }
        n = nodes[n].to_right;
    }
    nodes[i].to_right = to_right;
    if to_right != NONE {
        nodes[to_right].last_right = false;
        nodes[i].last_left = false;
        positioned = true;
    }
    let n = &nodes[i];
    if is_true(f, n, b"layout_alignParentEnd") || is_true(f, n, b"layout_alignParentRight") {
        nodes[i].last_right = false;
        positioned = true;
    }
    let n = &nodes[i];
    if is_true(f, n, b"layout_alignParentStart") || is_true(f, n, b"layout_alignParentLeft") {
        nodes[i].last_left = false;
        positioned = true;
    }
    // A child placed nowhere sits at the start, as if it had `layout_alignParentStart`.
    if !positioned {
        nodes[i].last_left = false;
    }
}

/// Includes and plain `View`s have no text of their own to grow.
fn skip(f: &XmlFile, n: &Node) -> bool {
    n.bucket == SKIP || matches!(f.name(n.elem), b"include" | b"View")
}

/// The children that can grow towards the other side: this one and those chained beside it
/// (lint's `canGrowLeft` follows `to_right`, `canGrowRight` follows `to_left`), farthest first.
fn can_grow(f: &XmlFile, nodes: &[Node], i: usize, right: bool, out: &mut Vec<usize>) {
    let next = if right { nodes[i].to_left } else { nodes[i].to_right };
    if next != NONE {
        can_grow(f, nodes, next, right, out);
    }
    if !fixed_width(f, nodes[i].elem) && !out.contains(&i) {
        out.push(i);
    }
}

/// Whether a view keeps its width whatever the language: anything but `wrap_content`, or
/// wrapping only fixed things. Text from a resource can grow; a view with no text is judged by
/// its tag.
fn fixed_width(f: &XmlFile, e: u32) -> bool {
    if f.android_str(e, b"layout_width") != Some(b"wrap_content") {
        return true;
    }
    if f.elem(e).has_child_elems && f.children(e).any(|c| !fixed_width(f, c)) {
        return false;
    }
    if let Some(text) = f.android_str(e, b"text") {
        if !text.is_empty() {
            return !text.starts_with(b"@") && !text.starts_with(b"?");
        }
    }
    let tag = f.name(e);
    let contains = |word: &[u8]| tag.windows(word.len()).any(|w| w == word);
    if contains(b"Image") || contains(b"Progress") || contains(b"Radio") {
        true
    } else {
        !(contains(b"Button") || contains(b"Text"))
    }
}

/// lint's `getElementLocation(element)`: the element itself (its `<`) when all of it, end tag
/// included, is on one line; otherwise only its tag name.
fn element_location(f: &XmlFile, e: u32) -> u32 {
    let el = f.elem(e);
    if f.line_of(el.start) == f.line_of(el.close_end) {
        el.start
    } else {
        el.name_start
    }
}
