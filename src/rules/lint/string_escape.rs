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
//! - The place reported is found by counting characters of the *decoded* text from the `>` that
//!   ends the start tag before it: an entity before the apostrophe moves the report left of it.
//!   When the node follows a child element, the count starts after that element's start tag, not
//!   after its end tag; when it follows a comment, after the first `>` from the comment's last
//!   `<` (see `text_base`).
//! - The loop that reads the four digits of `\u` compares the position in the whole text with the
//!   length that is left, so digits are checked only near the start of a text.

use super::string_format::{char_at, decode_text, find, java_whitespace, kotlin_whitespace, normalize_line_ends};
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

/// Issues of this detector that lintel does not report, with the reason for each.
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

/// The node before a text node, as far as its position goes: lint's parser records where
/// elements and comments are, not where text is.
#[derive(Clone, Copy)]
enum Before {
    /// Nothing with a position: the parent's start tag is the nearest known place.
    Parent,
    /// A child element or a comment, from its `<` to its end.
    Node(usize, usize),
}

fn check(f: &XmlFile, parent: u32, out: &mut Sink) {
    let raw = f.content(parent);
    // Only an apostrophe (written out or as an entity) or a `\u` can be reported.
    if !raw.iter().enumerate().any(|(i, &b)| b == b'\'' || b == b'&' || (b == b'\\' && raw.get(i + 1) == Some(&b'u'))) {
        return;
    }
    // The first child node that is text or CDATA.
    let base = f.elem(parent).open_end as usize;
    let n = raw.len();
    let mut children = f.children(parent);
    let mut before = Before::Parent;
    let mut i = 0;
    while i < n {
        if raw[i..].starts_with(b"<!--") {
            let end = find(raw, i + 4, b"-->").map_or(n, |x| x + 3);
            // lint's parser takes the last `<` before the comment's end for its start.
            let start = raw[i..end].iter().rposition(|&b| b == b'<').map_or(i, |d| i + d);
            before = Before::Node(base + start, base + end);
            i = end;
        } else if raw[i..].starts_with(b"<![CDATA[") {
            let end = find(raw, i + 9, b"]]>").unwrap_or(n);
            let text = &raw[i + 9..end];
            if text.contains(&b'\r') {
                let mut value = Vec::with_capacity(text.len());
                normalize_line_ends(text, &mut value);
                check_text(f, parent, &value, true, before, out);
            } else {
                check_text(f, parent, text, true, before, out);
            }
            return;
        } else if raw[i..].starts_with(b"<?") {
            // Not a node at all to lint's parser.
            i = find(raw, i + 2, b"?>").map_or(n, |x| x + 2);
        } else if raw[i] == b'<' {
            let Some(child) = children.next() else { return };
            let el = f.elem(child);
            before = Before::Node(el.start as usize, el.close_end as usize);
            i = (el.close_end as usize).saturating_sub(base).max(i + 1);
        } else {
            // Text, up to the next element, comment or CDATA section; the parser does not end a
            // text node at a processing instruction.
            let mut end = i;
            let mut plain = true;
            let mut has_pi = false;
            while end < n {
                let b = raw[end];
                if b == b'<' {
                    if raw[end..].starts_with(b"<?") {
                        has_pi = true;
                        end = find(raw, end + 2, b"?>").map_or(n, |x| x + 2);
                        continue;
                    }
                    break;
                }
                plain &= b != b'&' && b != b'\r';
                end += 1;
            }
            if plain && !has_pi {
                check_text(f, parent, &raw[i..end], false, before, out);
            } else {
                let mut value = Vec::with_capacity(end - i);
                let mut j = i;
                while j < end {
                    let stop = raw[j..end].iter().position(|&b| b == b'<').map_or(end, |d| j + d);
                    decode_text(&raw[j..stop], &mut value);
                    j = if stop < end { find(raw, stop + 2, b"?>").map_or(end, |x| x + 2) } else { end };
                }
                check_text(f, parent, &value, false, before, out);
            }
            return;
        }
    }
}

/// Check one text node's value (UTF-8) and report what `scan` finds in it.
fn check_text(f: &XmlFile, parent: u32, value: &[u8], cdata: bool, before: Before, out: &mut Sink) {
    // lint indexes UTF-16 units. For ASCII they are the bytes.
    let found = if value.is_ascii() {
        scan(value)
    } else {
        let units: Vec<u16> = String::from_utf8_lossy(value).encode_utf16().collect();
        scan(&units)
    };
    let Some((p, problem)) = found else { return };
    let off = text_offset(f, parent, value, p, cdata, before);
    let message = match problem {
        Problem::Apostrophe => "Apostrophe not preceded by \\\\",
        Problem::Unicode => "Bad character in \\\\u unicode escape sequence",
    };
    out.report(&STRING_ESCAPING, parent, off, message);
}

/// lint's `checkXmlEscapes`, itself a port of aapt's `stringToValue`: the index of the first
/// unescaped apostrophe outside double quotes, or of a bad character in a `\u` escape.
fn scan<T: Copy + Into<u32>>(string: &[T]) -> Option<(usize, Problem)> {
    let ch = |i: usize| -> u32 { string[i].into() };
    // Kotlin's `Char.isWhitespace`; half of a surrogate pair is not whitespace.
    let ws = |c: u32| char::from_u32(c).is_some_and(kotlin_whitespace);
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

/// Where lint's parser puts index `p` of a text node's value (`PositionXmlParser.getPosition`),
/// as an offset the engine turns into the same line and column.
///
/// The parser knows where elements and comments start and end, not text. For a text node it
/// starts from the node before it if that has a position, else from the parent; scans from there
/// for the first `>` outside double quotes; and counts the first `p` characters of the node's
/// value from after it, a line feed starting a new line. For a CDATA node it first skips
/// whitespace (without counting columns for it) and the `<![CDATA[`.
fn text_offset(f: &XmlFile, parent: u32, value: &[u8], p: usize, cdata: bool, before: Before) -> u32 {
    let src = f.src;
    let (start, end) = match before {
        Before::Node(start, end) => (start, end),
        Before::Parent => {
            let el = f.elem(parent);
            (el.start as usize, el.close_end as usize)
        }
    };
    let mut in_attribute = false;
    let mut after = None;
    for i in start..=end.min(src.len().saturating_sub(1)) {
        match src[i] {
            b'>' if !in_attribute => {
                after = Some(i + 1);
                break;
            }
            b'"' => in_attribute = !in_attribute,
            _ => {}
        }
    }
    // No `>` found: the position of the node it started from.
    let Some(mut off) = after else { return start as u32 };
    // The line (as the offset it starts at) and the column in characters, as lint counts on.
    let mut line_start = src[..off].iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
    let mut column = units(&src[line_start..off]);
    if cdata {
        while off < src.len() {
            let (c, len) = char_at(src, off);
            if !java_whitespace(c) {
                break;
            }
            if c == '\n' {
                line_start = off + 1;
                column = 0;
            }
            off += len;
        }
        if src[off..].starts_with(b"<![CDATA[") {
            column += 9;
        }
    }
    // `p` counts UTF-16 units of the value.
    let mut left = p;
    let mut extra_lines = 0;
    for c in String::from_utf8_lossy(value).chars() {
        if left == 0 {
            break;
        }
        left = left.saturating_sub(c.len_utf16());
        if c == '\n' {
            extra_lines += 1;
            column = 0;
        } else {
            column += c.len_utf16();
        }
    }
    // The offset on that line with that many characters before it, which is where the engine
    // reports that column. (A value with a line feed
    // written as a character reference puts lint on a line the text is not on; the nearest the
    // engine can say is that line, as far as it goes.)
    let mut at = line_start;
    while extra_lines > 0 {
        match src[at..].iter().position(|&b| b == b'\n') {
            Some(d) => at += d + 1,
            None => return src.len() as u32,
        }
        extra_lines -= 1;
    }
    // The engine's columns count UTF-16 units, as `column` does.
    while column > 0 && at < src.len() && src[at] != b'\n' {
        column = column.saturating_sub(1 + (src[at] >= 0xF0) as usize);
        at += 1;
        while at < src.len() && (src[at] & 0xC0) == 0x80 {
            at += 1;
        }
    }
    at as u32
}

/// The number of UTF-16 units in a piece of a line: what lint's columns count.
fn units(s: &[u8]) -> usize {
    s.iter().map(|&b| ((b & 0xC0) != 0x80) as usize + (b >= 0xF0) as usize).sum()
}
