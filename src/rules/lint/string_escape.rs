//! lint's `StringEscapeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StringEscapeDetector.kt`.
//! Issues:
//! - StringEscaping: Invalid string escapes (xml-local)
//!
//! The detector looks at the first text (or CDATA) node of a `<string>`, or of each child of a
//! `<string-array>` or `<plurals>`, and walks it the way aapt reads a string: the first
//! apostrophe that is neither escaped nor inside double quotes is reported, and so is a `\u`
//! escape with a character that is not a hex digit.
//!
//! Quirks kept, because lint has them:
//! - Only the first text node is read. Text after a child element or a comment is not
//!   (`ok <b>x</b> it's`), unless the element or comment comes first (`<b>x</b> it's`).
//! - The node is read with its entities decoded, so `&apos;` is an apostrophe.
//! - The place reported is `getLocation(textNode, p, …)` (`XmlFile::text_location_at`): found by
//!   counting characters of the *decoded* text from the `>` that ends the start tag before it, so
//!   an entity before the apostrophe moves the report left of it. When the node follows a child
//!   element, the count starts after that element's start tag, not after its end tag.
//! - The loop that reads the four digits of `\u` compares the position in the whole text with the
//!   length that is left, so digits are checked only near the start of a text.

use crate::java;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static STRING_ESCAPING: RuleMeta = RuleMeta {
    id: "StringEscaping",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&STRING_ESCAPING];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["string", "string-array", "plurals"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"string" {
            check(f, e, out);
        } else {
            for item in f.children(e) {
                check(f, item, out);
            }
        }
    }
}

enum Problem {
    Apostrophe,
    Unicode,
}

/// lint's `findTextNode`: the first text or CDATA child, checked.
fn check(f: &XmlFile, parent: u32, out: &mut Sink) {
    let raw = f.content(parent);
    // Only an apostrophe (written out or as an entity) or a `\u` can be reported.
    if !raw.iter().enumerate().any(|(i, &b)| b == b'\'' || b == b'&' || (b == b'\\' && raw.get(i + 1) == Some(&b'u'))) {
        return;
    }
    let Some(node) = f.text_nodes(parent).next() else { return };
    let value = f.node_value(&node);
    // lint indexes UTF-16 units; for ASCII they are the bytes. `found`: the byte index in the
    // value of what is reported.
    let found = if value.is_ascii() {
        scan(&value)
    } else {
        let text = String::from_utf8_lossy(&value);
        let units: Vec<u16> = text.encode_utf16().collect();
        scan(&units).map(|(p, problem)| {
            let mut n = 0;
            let byte = text.char_indices().find(|&(_, c)| {
                let here = n >= p;
                n += c.len_utf16();
                here
            });
            (byte.map_or(text.len(), |(i, _)| i), problem)
        })
    };
    let Some((byte, problem)) = found else { return };
    let pos = f.text_location_at(&node, byte);
    // Where lint finds no `>` to count from, it reports at the node it started from; the shared
    // helper then gives that node's column but a line past its end (see `anchor`).
    let (line, col) = match anchor(f, parent, node.start as usize) {
        Some(at) => f.line_col(at as u32),
        None => (pos.line, pos.col),
    };
    let message = match problem {
        Problem::Apostrophe => "Apostrophe not preceded by \\\\",
        Problem::Unicode => "Bad character in \\\\u unicode escape sequence",
    };
    out.report_line_col(&STRING_ESCAPING, parent, line, col, message);
}

/// The node lint's `PositionXmlParser` positions a first text node from (the last child element
/// or comment before it, at a comment's last `<`; else the parent), if lint's search from it for
/// a `>` outside double quotes finds none (a `"` inside a single-quoted attribute value, or in a
/// comment): then lint reports at that node itself.
fn anchor(f: &XmlFile, parent: u32, node_start: usize) -> Option<usize> {
    let src = f.src;
    let el = f.elem(parent);
    let (mut start, mut end) = (el.start as usize, el.close_end as usize);
    let mut children = f.children(parent);
    let mut i = el.open_end as usize;
    // Before the first text node there is only markup.
    while i < node_start {
        if src[i..].starts_with(b"<!--") {
            let e = src[i + 4..].windows(3).position(|w| w == b"-->").map_or(src.len(), |p| i + 4 + p + 3);
            start = src[i..e].iter().rposition(|&b| b == b'<').map_or(i, |d| i + d);
            end = e;
            i = e;
        } else if src[i..].starts_with(b"<?") {
            i = src[i + 2..].windows(2).position(|w| w == b"?>").map_or(src.len(), |p| i + 2 + p + 2);
        } else if src[i] == b'<' {
            let Some(c) = children.next() else { break };
            let c = f.elem(c);
            (start, end) = (c.start as usize, c.close_end as usize);
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    let mut quoted = false;
    // (Up to and including the byte after the node's end, as the parser's scan goes.)
    for &b in &src[start..(end + 1).min(src.len())] {
        match b {
            b'>' if !quoted => return None,
            b'"' => quoted = !quoted,
            _ => {}
        }
    }
    Some(start)
}

/// lint's `checkXmlEscapes`, itself a port of aapt's `stringToValue`: the index of the first
/// unescaped apostrophe outside double quotes, or of a bad character in a `\u` escape.
fn scan<T: Copy + Into<u32>>(string: &[T]) -> Option<(usize, Problem)> {
    let ch = |i: usize| -> u32 { string[i].into() };
    // Kotlin's `Char.isWhitespace`; half of a surrogate pair is not whitespace.
    let ws = |c: u32| char::from_u32(c).is_some_and(java::kotlin_is_whitespace);
    let (quote, apostrophe, backslash) = (b'"' as u32, b'\'' as u32, b'\\' as u32);
    let n = string.len();
    let mut s = 0;
    let mut len = n;
    // Leading and trailing whitespace is not part of the string.
    while len > 0 && ws(ch(s)) {
        s += 1;
        len -= 1;
    }
    while len > 0 && ws(ch(s + len - 1)) {
        len -= 1;
    }
    // But the space after a final backslash is.
    if len > 0 && ch(s + len - 1) == backslash && s + len < n {
        len += 1;
    }
    let mut quoted = 0u32;
    let mut p = s;
    while p < s + len {
        while p < s + len {
            let c = ch(p);
            if c == backslash {
                break;
            }
            if quoted == 0 && ws(c) && (c != b' ' as u32 || p == n - 1 || ws(ch(p + 1))) {
                break;
            }
            if c == quote && (quoted == 0 || quoted == quote) {
                break;
            }
            if c == apostrophe && (quoted == 0 || quoted == apostrophe) {
                return Some((p, Problem::Apostrophe));
            }
            p += 1;
        }
        if p < s + len {
            let cp = ch(p);
            if cp == quote || cp == apostrophe {
                quoted = if quoted == 0 { cp } else { 0 };
                p += 1;
            } else if ws(cp) {
                // Whitespace outside quotes collapses.
                p += 1;
                while p < s + len && ws(ch(p)) {
                    p += 1;
                }
            } else if cp == backslash {
                p += 1;
                if p < s + len {
                    if ch(p) == b'u' as u32 {
                        // lint compares the position `p` with the length left, `len`, not with
                        // the end `s + len`: once `s` has moved on, digits go unchecked.
                        let mut i = 0;
                        while i < 4 && p + 1 < len {
                            p += 1;
                            i += 1;
                            if !char::from_u32(ch(p)).is_some_and(|h| h.is_ascii_hexdigit()) {
                                return Some((p, Problem::Unicode));
                            }
                        }
                    }
                    p += 1;
                }
            }
            len -= p - s;
            s = p;
        }
    }
    None
}
