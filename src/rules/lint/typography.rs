//! lint's `TypographyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TypographyDetector.kt`.
//! Issues:
//! - TypographyDashes: Hyphen can be replaced with dash (xml-local)
//! - TypographyEllipsis: Ellipsis string can be replaced with ellipsis character (xml-local)
//! - TypographyFractions: Fraction string can be replaced with fraction character (xml-local)
//! - TypographyOther: Other typographical problems (xml-local)
//! - TypographyQuotes: Straight quotes can be replaced with curvy quotes, and apostrophes with typographic apostrophes. (xml-local, off by default)
//!
//! The detector looks at the text nodes of `<string>` and of the children of `<string-array>` and
//! `<plurals>`, one node at a time, as lint's DOM has them: text broken by child elements,
//! comments and CDATA sections, references decoded. The first half of this file is that DOM view
//! of an element's content and lint's arithmetic for where a text node is; `typo` and
//! `extra_text`, which read text nodes too, use it from here.
//!
//! Quirks kept because lint has them:
//! - The dash and fraction patterns are `Pattern.matches` with `.*` at both ends, and `.` stops at
//!   a line break: a text whose range or fraction is not on its only line (a string wrapped
//!   over lines, or closed on a line of its own) is never reported; and of several candidates
//!   only the last is looked at, so `1-2 or 3 -4` (last one a negative number) and `1/2 or 3/3`
//!   report nothing.
//! - `2/3` is in the detector's list but its pattern only allows 1 or 3 above the line.
//! - Only the first `...` and the first `--` are looked at.
//! - A text node after a child element or a comment is located from that sibling's first `>`,
//!   not from where the text is (see `text_pos`).
//! - `\b` in the fraction pattern is Java's, which since Java 19 knows ASCII word characters
//!   only: `é1/2` is a fraction. (lint run on an older Java does not report it.)
//!
//! Not the same as lint: when TypographyQuotes is enabled (it is off by default) lint stops
//! looking at a text node once it has reported its quotes, so that node gets no fraction or
//! copyright finding. A check cannot ask which of its issues are enabled, so greenlight does what
//! lint does in its default configuration and reports them all.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static TYPOGRAPHY_DASHES: RuleMeta = RuleMeta {
    id: "TypographyDashes",
    origin: Origin::Lint,
    set: "Usability:Typography",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TYPOGRAPHY_ELLIPSIS: RuleMeta = RuleMeta {
    id: "TypographyEllipsis",
    origin: Origin::Lint,
    set: "Usability:Typography",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TYPOGRAPHY_FRACTIONS: RuleMeta = RuleMeta {
    id: "TypographyFractions",
    origin: Origin::Lint,
    set: "Usability:Typography",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TYPOGRAPHY_OTHER: RuleMeta = RuleMeta {
    id: "TypographyOther",
    origin: Origin::Lint,
    set: "Usability:Typography",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TYPOGRAPHY_QUOTES: RuleMeta = RuleMeta {
    id: "TypographyQuotes",
    origin: Origin::Lint,
    set: "Usability:Typography",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TYPOGRAPHY_DASHES, &TYPOGRAPHY_ELLIPSIS, &TYPOGRAPHY_FRACTIONS, &TYPOGRAPHY_OTHER, &TYPOGRAPHY_QUOTES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

// =============================================================================================
// An element's content as lint's DOM has it.
// =============================================================================================

/// Text as Java has it: UTF-16 units, by index. Raw ASCII bytes are that already; anything else
/// is decoded first (`decode`).
pub(super) trait Seq: Copy {
    fn len(self) -> usize;
    fn at(self, i: usize) -> u16;
}

impl Seq for &[u8] {
    #[inline(always)]
    fn len(self) -> usize {
        <[u8]>::len(self)
    }
    #[inline(always)]
    fn at(self, i: usize) -> u16 {
        self[i] as u16
    }
}

impl Seq for &[u16] {
    #[inline(always)]
    fn len(self) -> usize {
        <[u16]>::len(self)
    }
    #[inline(always)]
    fn at(self, i: usize) -> u16 {
        self[i]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum NodeKind {
    Text,
    Cdata,
    Elem,
}

/// A child node of an element. Comments are not listed (no check reads them), but they do end a
/// text node, and a text node knows when one comes right before it (`base`).
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub kind: NodeKind,
    /// Text: the byte range of the node. CDATA: of what is between `<![CDATA[` and `]]>`.
    /// Element: `start` is its index.
    pub start: u32,
    pub end: u32,
    /// For text and CDATA, the `<` lint starts from to find the node: that of the previous
    /// sibling when it is an element or a comment, else that of the parent.
    pub base: u32,
}

impl Node {
    #[inline]
    pub(super) fn raw<'a>(&self, f: &XmlFile<'a>) -> &'a [u8] {
        &f.src[self.start as usize..self.end as usize]
    }
}

pub(super) struct Nodes<'a, 'f> {
    f: &'f XmlFile<'a>,
    parent_start: u32,
    pos: usize,
    end: usize,
    next_child: u32,
    child_end: u32,
    /// The `<` of the previous sibling if it was an element or a comment.
    prev: u32,
}

/// The child nodes of an element, in order.
pub(super) fn nodes<'a, 'f>(f: &'f XmlFile<'a>, e: u32) -> Nodes<'a, 'f> {
    let el = f.elem(e);
    Nodes { f, parent_start: el.start, pos: el.open_end as usize, end: el.content_end as usize, next_child: e + 1, child_end: el.end, prev: u32::MAX }
}

fn find_from(src: &[u8], from: usize, to: usize, needle: &[u8]) -> Option<usize> {
    if from >= to {
        return None;
    }
    src[from..to].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

impl Iterator for Nodes<'_, '_> {
    type Item = Node;

    fn next(&mut self) -> Option<Node> {
        let src = self.f.src;
        loop {
            if self.pos >= self.end {
                return None;
            }
            let at = self.pos;
            if src[at] == b'<' {
                let rest = &src[at..self.end];
                if rest.starts_with(b"<!--") {
                    let close = find_from(src, at + 4, self.end, b"-->").map(|p| p + 3).unwrap_or(self.end);
                    // lint's parser notes a comment's position as the nearest `<` before its
                    // end, which is its own unless its text has one.
                    self.prev = src[..close].iter().rposition(|&b| b == b'<').unwrap_or(at) as u32;
                    self.pos = close;
                    continue;
                }
                if rest.starts_with(b"<![CDATA[") {
                    let close = find_from(src, at + 9, self.end, b"]]>").unwrap_or(self.end);
                    let base = if self.prev != u32::MAX { self.prev } else { self.parent_start };
                    self.prev = u32::MAX;
                    self.pos = (close + 3).min(self.end);
                    return Some(Node { kind: NodeKind::Cdata, start: (at + 9) as u32, end: close as u32, base });
                }
                if self.next_child < self.child_end && self.f.elem(self.next_child).start as usize == at {
                    let c = self.next_child;
                    let el = self.f.elem(c);
                    self.next_child = el.end;
                    self.prev = el.start;
                    self.pos = (el.close_end as usize).max(at + 1);
                    return Some(Node { kind: NodeKind::Elem, start: c, end: c, base: el.start });
                }
                // A processing instruction (or a stray `<`): part of the text around it. lint's
                // DOM builder has no handler for processing instructions, so they neither show
                // nor end the text node.
            }
            let mut i = at;
            loop {
                match src[i..self.end].iter().position(|&b| b == b'<') {
                    None => {
                        i = self.end;
                        break;
                    }
                    Some(d) => {
                        i += d;
                        let rest = &src[i..self.end];
                        if rest.starts_with(b"<?") {
                            i = find_from(src, i + 2, self.end, b"?>").map(|p| p + 2).unwrap_or(self.end);
                        } else if rest.starts_with(b"<!--")
                            || rest.starts_with(b"<![CDATA[")
                            || (self.next_child < self.child_end && self.f.elem(self.next_child).start as usize == i)
                        {
                            break;
                        } else {
                            i += 1;
                        }
                        if i >= self.end {
                            i = self.end;
                            break;
                        }
                    }
                }
            }
            if i == at {
                // Cannot happen; never loop on it.
                self.pos = at + 1;
                continue;
            }
            let base = if self.prev != u32::MAX { self.prev } else { self.parent_start };
            self.prev = u32::MAX;
            self.pos = i;
            return Some(Node { kind: NodeKind::Text, start: at as u32, end: i as u32, base });
        }
    }
}

/// Whether a node's value is its raw bytes, unit for unit: ASCII, and nothing the parser
/// rewrites (a reference, a carriage return, a processing instruction).
#[inline]
pub(super) fn is_plain(raw: &[u8], cdata: bool) -> bool {
    if cdata {
        raw.iter().all(|&b| b < 0x80 && b != b'\r')
    } else {
        raw.iter().all(|&b| b < 0x80 && b != b'&' && b != b'\r' && b != b'<')
    }
}

fn push_char(out: &mut Vec<u16>, c: u32) {
    match char::from_u32(c) {
        Some(ch) => {
            let mut b = [0u16; 2];
            out.extend_from_slice(ch.encode_utf16(&mut b));
        }
        None => out.push(0xFFFD),
    }
}

/// A node's value as the parser hands it to lint: line ends are `\n`, the five predefined
/// entities and character references are the characters they stand for (not in CDATA),
/// processing instructions are gone.
pub(super) fn decode(raw: &[u8], cdata: bool, out: &mut Vec<u16>) {
    out.clear();
    let n = raw.len();
    let mut i = 0;
    while i < n {
        let b = raw[i];
        if b < 0x80 {
            match b {
                b'\r' => {
                    out.push(10);
                    i += 1;
                    if i < n && raw[i] == b'\n' {
                        i += 1;
                    }
                    continue;
                }
                b'&' if !cdata => {
                    if let Some(len) = raw[i + 1..].iter().take(10).position(|&c| c == b';') {
                        let name = &raw[i + 1..i + 1 + len];
                        let c = match name {
                            b"amp" => Some(b'&' as u32),
                            b"lt" => Some(b'<' as u32),
                            b"gt" => Some(b'>' as u32),
                            b"quot" => Some(b'"' as u32),
                            b"apos" => Some(b'\'' as u32),
                            [b'#', b'x', hex @ ..] if !hex.is_empty() => std::str::from_utf8(hex).ok().and_then(|h| u32::from_str_radix(h, 16).ok()),
                            [b'#', dec @ ..] if !dec.is_empty() => std::str::from_utf8(dec).ok().and_then(|d| d.parse::<u32>().ok()),
                            _ => None,
                        };
                        if let Some(c) = c {
                            push_char(out, c);
                            i += len + 2;
                            continue;
                        }
                    }
                }
                b'<' if !cdata && raw[i..].starts_with(b"<?") => {
                    i = find_from(raw, i + 2, n, b"?>").map(|p| p + 2).unwrap_or(n);
                    continue;
                }
                _ => {}
            }
            out.push(b as u16);
            i += 1;
            continue;
        }
        let len = match b {
            0xC2..=0xDF => 2,
            0xE0..=0xEF => 3,
            0xF0..=0xF4 => 4,
            _ => 1,
        };
        match raw.get(i..i + len).and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.chars().next()) {
            Some(ch) => {
                let mut u = [0u16; 2];
                out.extend_from_slice(ch.encode_utf16(&mut u));
                i += len;
            }
            None => {
                out.push(0xFFFD);
                i += 1;
            }
        }
    }
}

/// How many UTF-16 units a byte of UTF-8 starts: lint's columns count those.
#[inline(always)]
fn units(b: u8) -> u32 {
    if b < 0x80 {
        1
    } else if b < 0xC0 {
        0
    } else if b < 0xF0 {
        1
    } else {
        2
    }
}

/// Where lint says a text or CDATA node is, or with `start` where the `start`th character of
/// its value is: (line, column), both from 0. This is `PositionXmlParser.getPosition`.
///
/// lint's parser keeps positions for elements and comments only. For text it starts at `base`
/// (the previous sibling if that is an element or a comment, else the parent), walks the source
/// to the first `>` outside double quotes, and counts on from there through the node's *value*:
/// past its leading whitespace, or `start` characters in. So text after a child element is
/// placed after that element's start tag rather than after its end; a decoded reference counts
/// as the one character it stands for; and before `<![CDATA[` spaces are skipped without being
/// counted.
pub(super) fn text_pos<S: Seq>(f: &XmlFile, node: &Node, text: S, start: Option<usize>) -> (u32, u32) {
    let src = f.src;
    let base = node.base as usize;
    let mut line = f.line_of(node.base) - 1;
    let line_start = f.doc.line_starts[line as usize] as usize;
    let mut col: u32 = src[line_start..base].iter().map(|&b| units(b)).sum();
    let n = src.len();
    let mut i = base;
    let mut in_attr = false;
    let mut found = false;
    while i < n {
        let c = src[i];
        if c == b'>' && !in_attr {
            i += 1;
            col += 1;
            found = true;
            break;
        }
        if c == b'"' {
            in_attr = !in_attr;
        }
        if c == b'\n' {
            line += 1;
            col = 0;
        } else {
            col += units(c);
        }
        i += 1;
    }
    if !found {
        return (line, col);
    }
    if node.kind == NodeKind::Cdata {
        while i < n && is_java_space(src[i] as u16) {
            if src[i] == b'\n' {
                line += 1;
                col = 0;
            }
            i += 1;
        }
        if src[i.min(n)..].starts_with(b"<![CDATA[") {
            col += 9;
        }
    }
    let len = text.len();
    match start {
        Some(s) => {
            for k in 0..s.min(len) {
                if text.at(k) == 10 {
                    line += 1;
                    col = 0;
                } else {
                    col += 1;
                }
            }
        }
        None => {
            let (mut l, mut c) = (line, col);
            let mut k = 0;
            while k < len {
                let t = text.at(k);
                if t == 10 {
                    l += 1;
                    c = 0;
                } else if !is_java_space(t) {
                    break;
                } else {
                    c += 1;
                }
                k += 1;
            }
            // A node that is all whitespace is left where it starts.
            if k < len {
                line = l;
                col = c;
            }
        }
    }
    (line, col)
}

/// The byte offset of a line and column (from 0, the column in UTF-16 units), for reporting a
/// place lint computed rather than read off the source.
pub(super) fn offset_at(f: &XmlFile, line: u32, col: u32) -> u32 {
    let starts = &f.doc.line_starts;
    let src = f.src;
    let Some(&ls) = starts.get(line as usize) else { return src.len() as u32 };
    let end = starts.get(line as usize + 1).map(|&e| e as usize - 1).unwrap_or(src.len());
    let mut i = ls as usize;
    let mut u = 0;
    while u < col && i < end {
        u += units(src[i]);
        i += 1;
    }
    while i < end && src[i] & 0xC0 == 0x80 {
        i += 1;
    }
    i as u32
}

/// The offset lint reports a text node at.
pub(super) fn text_offset<S: Seq>(f: &XmlFile, node: &Node, text: S, start: Option<usize>) -> u32 {
    let (line, col) = text_pos(f, node, text, start);
    offset_at(f, line, col)
}

// --- Java's character classes -----------------------------------------------------------------
//
// Rust's standard library knows the Unicode properties `Alphabetic`, `Lowercase`, `Uppercase`,
// `Numeric` and `White_Space`, not the general categories Java's `Character` goes by. Below,
// ASCII and Latin-1 are exact; beyond that `isLetter` is `Alphabetic` less the letter numbers and
// circled letters, and `isDigit` is `Numeric`. The rest of the difference (combining vowel signs
// of Indic scripts count as letters here, not in Java) only shows in text no check below decides
// differently on.

#[inline]
fn to_char(u: u16) -> Option<char> {
    char::from_u32(u as u32)
}

/// `Character.isWhitespace`.
#[inline]
pub(super) fn is_java_space(u: u16) -> bool {
    match u {
        9..=13 | 28..=32 => true,
        0..=0x7F => false,
        0x1680 | 0x2000..=0x2006 | 0x2008..=0x200A | 0x2028 | 0x2029 | 0x205F | 0x3000 => true,
        _ => false,
    }
}

/// Kotlin's `Char.isWhitespace`: Java's, and the no-break spaces as well.
#[inline]
pub(super) fn is_kotlin_space(u: u16) -> bool {
    is_java_space(u) || matches!(u, 0xA0 | 0x2007 | 0x202F)
}

/// `Character.isLetter`.
#[inline]
pub(super) fn is_letter(u: u16) -> bool {
    if u < 0x80 {
        return (u as u8).is_ascii_alphabetic();
    }
    match u {
        // Letter numbers and circled letters: alphabetic, but not letters.
        0x0345 | 0x16EE..=0x16F0 | 0x2160..=0x2188 | 0x24B6..=0x24E9 | 0x3007 | 0x3021..=0x3029 | 0x3038..=0x303A | 0xA6E6..=0xA6EF => false,
        _ => to_char(u).is_some_and(|c| c.is_alphabetic()),
    }
}

/// `Character.isDigit`.
#[inline]
pub(super) fn is_digit(u: u16) -> bool {
    if u < 0x80 {
        return (u as u8).is_ascii_digit();
    }
    // Latin-1 has no decimal digits (its superscripts and fractions are "other numbers").
    u > 0xFF && to_char(u).is_some_and(|c| c.is_numeric()) && !matches!(u, 0x2070..=0x218F | 0x2460..=0x24FF | 0x2776..=0x2793 | 0x3007 | 0x3021..=0x3029 | 0x3192..=0x3195 | 0x3220..=0x32BF)
}

#[inline]
pub(super) fn is_letter_or_digit(u: u16) -> bool {
    is_letter(u) || is_digit(u)
}

/// `Character.isLowerCase`.
#[inline]
pub(super) fn is_lower(u: u16) -> bool {
    to_char(u).is_some_and(|c| c.is_lowercase())
}

/// `Character.isUpperCase`.
#[inline]
pub(super) fn is_upper(u: u16) -> bool {
    to_char(u).is_some_and(|c| c.is_uppercase())
}

/// What `.` does not match in a Java pattern.
#[inline]
fn is_line_end(u: u16) -> bool {
    matches!(u, 10 | 13 | 0x85 | 0x2028 | 0x2029)
}

/// `\s` in a Java pattern.
#[inline]
fn is_re_space(u: u16) -> bool {
    matches!(u, 9..=13 | 32)
}

#[inline]
fn is_re_digit(u: u16) -> bool {
    (48..=57).contains(&u)
}

/// A word character for `\b`: since Java 19 the same ASCII set as `\w`.
#[inline]
fn is_re_word(u: u16) -> bool {
    u < 0x80 && ((u as u8).is_ascii_alphanumeric() || u == b'_' as u16)
}

/// `\w` under `UNICODE_CHARACTER_CLASS`: alphabetic, mark, decimal digit, connector punctuation
/// or join control.
fn is_unicode_word(u: u16) -> bool {
    if u < 0x80 {
        return (u as u8).is_ascii_alphanumeric() || u == b'_' as u16;
    }
    match u {
        // Combining marks (the blocks that are marks throughout), connectors, joiners.
        0x0300..=0x036F | 0x0483..=0x0489 | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20F0 | 0xFE20..=0xFE2F => true,
        0x203F | 0x2040 | 0x2054 | 0xFE33 | 0xFE34 | 0xFE4D..=0xFE4F | 0xFF3F | 0x200C | 0x200D => true,
        _ => to_char(u).is_some_and(|c| c.is_alphabetic()) || is_digit(u),
    }
}

pub(super) fn to_string<S: Seq>(text: S, from: usize, to: usize) -> String {
    let to = to.min(text.len());
    let from = from.min(to);
    char::decode_utf16((from..to).map(|i| text.at(i))).map(|r| r.unwrap_or('\u{FFFD}')).collect()
}

// =============================================================================================
// The detector.
// =============================================================================================

const ELLIPSIS_MESSAGE: &str = "Replace \"...\" with ellipsis character (\u{2026}, &#8230;) ?";
const EN_DASH_MESSAGE: &str = "Replace \"-\" with an \"en dash\" character (\u{2013}, &#8211;) ?";
const EM_DASH_MESSAGE: &str = "Replace \"--\" with an \"em dash\" character (\u{2014}, &#8212;) ?";
const TYPOGRAPHIC_APOSTROPHE_MESSAGE: &str = "Replace apostrophe (') with typographic apostrophe (\u{2019}, &#8217;) ?";
const SINGLE_QUOTE_MESSAGE: &str = "Replace straight quotes ('') with directional quotes (\u{2018}\u{2019}, &#8216; and &#8217;) ?";
const DBL_QUOTES_MESSAGE: &str = "Replace straight quotes (\") with directional quotes (\u{201C}\u{201D}, &#8220; and &#8221;) ?";
const GRAVE_QUOTE_MESSAGE: &str = "Avoid quoting with grave accents; use apostrophes or better yet directional quotes instead";
const COPYRIGHT_MESSAGE: &str = "Replace (c) with copyright symbol \u{00A9} (&#169;) ?";

/// `SdkUtils.isServiceKey`: names of strings that configure a service and are not prose.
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

/// The bytes one of the checks below starts from; a text without any (and without a reference
/// that could stand for one) has nothing to report.
static INTERESTING: [bool; 256] = {
    let mut t = [false; 256];
    let s = b".-'\"`/(&";
    let mut i = 0;
    while i < s.len() {
        t[s[i] as usize] = true;
        i += 1;
    }
    t
};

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
        let el = f.elem(e);
        if el.open_end == el.content_end {
            return;
        }
        // Service keys and strings not to be translated (usually keys too) are not prose.
        if is_service_key(f.attr_str(e, b"name").unwrap_or(b"")) {
            return;
        }
        if f.attr_str(e, b"translatable").is_some_and(|t| t != b"true") {
            return;
        }
        let has_items = f.name(e) != b"string";
        let mut buf: Vec<u16> = Vec::new();
        for node in nodes(f, e) {
            if node.kind != NodeKind::Elem {
                check_node(f, e, &node, &mut buf, out);
            } else if has_items {
                // The texts of the items of an array or of a plural; of the formatting
                // elements inside a string, nothing.
                for inner in nodes(f, node.start) {
                    if inner.kind != NodeKind::Elem {
                        check_node(f, node.start, &inner, &mut buf, out);
                    }
                }
            }
        }
    }
}

fn check_node(f: &XmlFile, elem: u32, node: &Node, buf: &mut Vec<u16>, out: &mut Sink) {
    let raw = node.raw(f);
    if !raw.iter().any(|&b| INTERESTING[b as usize]) {
        return;
    }
    let cdata = node.kind == NodeKind::Cdata;
    // CDATA with a `<` in it is markup, not text to read.
    if cdata && raw.contains(&b'<') {
        return;
    }
    if is_plain(raw, cdata) {
        check_text(f, elem, node, raw, out);
    } else {
        decode(raw, cdata, buf);
        check_text(f, elem, node, &buf[..], out);
    }
}

fn find<S: Seq>(t: S, from: usize, c: u8) -> Option<usize> {
    (from..t.len()).find(|&i| t.at(i) == c as u16)
}

fn find_str<S: Seq>(t: S, from: usize, s: &[u8]) -> Option<usize> {
    let n = t.len();
    if n < s.len() {
        return None;
    }
    (from..=n - s.len()).find(|&i| s.iter().enumerate().all(|(k, &c)| t.at(i + k) == c as u16))
}

fn no_line_end<S: Seq>(t: S, from: usize, to: usize) -> bool {
    (from..to).all(|i| !is_line_end(t.at(i)))
}

/// The text from its first character that is not whitespace: what the detector reads.
#[derive(Clone, Copy)]
struct Trimmed<S: Seq> {
    text: S,
    skip: usize,
}

impl<S: Seq> Seq for Trimmed<S> {
    #[inline(always)]
    fn len(self) -> usize {
        self.text.len() - self.skip
    }
    #[inline(always)]
    fn at(self, i: usize) -> u16 {
        self.text.at(self.skip + i)
    }
}

fn check_text<S: Seq>(f: &XmlFile, elem: u32, node: &Node, text: S, out: &mut Sink) {
    let mut skip = 0;
    while skip < text.len() && is_kotlin_space(text.at(skip)) {
        skip += 1;
    }
    let t = Trimmed { text, skip };
    let n = t.len();
    if n == 0 {
        return;
    }
    let at_node = |out: &mut Sink, issue: &'static RuleMeta, msg: &str| {
        out.report(issue, elem, text_offset(f, node, text, None), msg);
    };

    // `...`, unless it is the start of a longer row of dots.
    if let Some(i) = find_str(t, 0, b"...") {
        if !(i + 3 < n && t.at(i + 3) == b'.' as u16) {
            at_node(out, &TYPOGRAPHY_ELLIPSIS, ELLIPSIS_MESSAGE);
        }
    }

    if find(t, 0, b'-').is_some() {
        if let Some(negative) = hyphen_range(t) {
            // `1 2 -3` is a negative number, not a range from 2 to 3.
            if !negative && f.attr_str(elem, b"name") != Some(b"ga_trackingId") {
                at_node(out, &TYPOGRAPHY_DASHES, EN_DASH_MESSAGE);
            }
        }
        // `--`, but not at the very start (a digit marker) and not `---`.
        if let Some(i) = find_str(t, 0, b"--") {
            if i > 1 && !(i + 2 < n && t.at(i + 2) == b'-' as u16) {
                at_node(out, &TYPOGRAPHY_DASHES, EM_DASH_MESSAGE);
            }
        }
    }

    quotes(f, elem, node, text, t, out);

    if find(t, 0, b'/').is_some() {
        if let Some((top, bottom)) = fraction(t) {
            let found = match (top, bottom) {
                (b'1', b'2') => Some(('\u{00BD}', "&#189;", "1/2")),
                (b'1', b'4') => Some(('\u{00BC}', "&#188;", "1/4")),
                (b'3', b'4') => Some(('\u{00BE}', "&#190;", "3/4")),
                (b'1', b'3') => Some(('\u{2153}', "&#8531;", "1/3")),
                // 2/3 is in lint's list too, but its pattern never has 2 above the line.
                _ => None,
            };
            if let Some((c, entity, plain)) = found {
                out.report(&TYPOGRAPHY_FRACTIONS, elem, text_offset(f, node, text, None), format!("Use fraction character {c} ({entity}) instead of {plain}?"));
            }
        }
    }

    if find(t, 0, b'(').is_some() && (find_str(t, 0, b"(c)").is_some() || find_str(t, 0, b"(C)").is_some()) {
        at_node(out, &TYPOGRAPHY_OTHER, COPYRIGHT_MESSAGE);
    }
}

/// `.*(\d+\s*)-(\s*\d+).*` against the whole text. `Some(negative)` when it matches, `negative`
/// being lint's test on the groups: no space after the hyphen but one before it.
///
/// The leading `.*` is greedy, so the match Java finds is the one whose first group starts
/// latest: the last hyphen that has a digit before it and a digit after it (spaces between
/// allowed), with nothing but one line before the digit and after the number.
fn hyphen_range<S: Seq>(t: S) -> Option<bool> {
    let n = t.len();
    let mut h = n;
    while h > 0 {
        h -= 1;
        if t.at(h) != b'-' as u16 {
            continue;
        }
        let mut ws = h;
        while ws > 0 && is_re_space(t.at(ws - 1)) {
            ws -= 1;
        }
        if ws == 0 || !is_re_digit(t.at(ws - 1)) {
            continue;
        }
        let mut c = h + 1;
        while c < n && is_re_space(t.at(c)) {
            c += 1;
        }
        if c >= n || !is_re_digit(t.at(c)) {
            continue;
        }
        let mut d = c;
        while d < n && is_re_digit(t.at(d)) {
            d += 1;
        }
        if !no_line_end(t, d, n) || !no_line_end(t, 0, ws - 1) {
            continue;
        }
        return Some(c == h + 1 && ws < h);
    }
    None
}

/// `.*\b([13])\s*/\s*([234])\b.*` against the whole text: the two digits of the match Java
/// finds, which is the last candidate (the leading `.*` is greedy).
fn fraction<S: Seq>(t: S) -> Option<(u8, u8)> {
    let n = t.len();
    let mut p = n;
    while p > 0 {
        p -= 1;
        let top = t.at(p);
        if top != b'1' as u16 && top != b'3' as u16 {
            continue;
        }
        if p > 0 && is_re_word(t.at(p - 1)) {
            continue;
        }
        let mut q = p + 1;
        while q < n && is_re_space(t.at(q)) {
            q += 1;
        }
        if q >= n || t.at(q) != b'/' as u16 {
            continue;
        }
        q += 1;
        while q < n && is_re_space(t.at(q)) {
            q += 1;
        }
        if q >= n || !(b'2' as u16..=b'4' as u16).contains(&t.at(q)) {
            continue;
        }
        if q + 1 < n && is_re_word(t.at(q + 1)) {
            continue;
        }
        if !no_line_end(t, q + 1, n) || !no_line_end(t, 0, p) {
            continue;
        }
        return Some((top as u8, t.at(q) as u8));
    }
    None
}

/// `.*\W*'[^']+'(\W.*)?` (Unicode classes) against the whole, untrimmed text: a pair of quotes
/// around something, the first with only one line and then non-word characters before it, the
/// second followed by nothing, or by a non-word character and one line.
fn single_quoted<S: Seq>(text: S) -> bool {
    let n = text.len();
    let mut from = 0;
    while let Some(q1) = find(text, from, b'\'') {
        from = q1 + 1;
        let first_end = (0..q1).find(|&i| is_line_end(text.at(i))).unwrap_or(q1);
        if !(first_end..q1).all(|i| !is_unicode_word(text.at(i))) {
            continue;
        }
        let Some(q2) = find(text, q1 + 1, b'\'') else { return false };
        if q2 == q1 + 1 {
            continue;
        }
        if q2 + 1 == n || (!is_unicode_word(text.at(q2 + 1)) && no_line_end(text, q2 + 2, n)) {
            return true;
        }
    }
    false
}

/// ``(^[^`]*`[^'`]+'[^']*$)|(^[^`]*``[^'`]+''[^']*$)``: `` `this' `` or ``` ``this'' ```.
fn grave_quoted<S: Seq>(t: S, grave: usize) -> bool {
    let n = t.len();
    let double = grave + 1 < n && t.at(grave + 1) == b'`' as u16;
    let open_end = if double { grave + 2 } else { grave + 1 };
    let Some(close) = (open_end..n).find(|&i| t.at(i) == b'\'' as u16 || t.at(i) == b'`' as u16) else { return false };
    if close == open_end || t.at(close) != b'\'' as u16 {
        return false;
    }
    let after = if double {
        if !(close + 1 < n && t.at(close + 1) == b'\'' as u16) {
            return false;
        }
        close + 2
    } else {
        close + 1
    };
    find(t, after, b'\'').is_none()
}

fn quotes<S: Seq>(f: &XmlFile, elem: u32, node: &Node, text: S, t: Trimmed<S>, out: &mut Sink) {
    let n = t.len();
    if let Some(start) = find(t, 0, b'\'') {
        let end = find(t, start + 1, b'\'');
        // 'quoted', but not a text that is nothing but one quoted thing.
        if let Some(end) = end {
            if end > start + 1 && (end < n - 1 || start > 0) && single_quoted(text) {
                out.report(&TYPOGRAPHY_QUOTES, elem, text_offset(f, node, text, None), SINGLE_QUOTE_MESSAGE);
                return;
            }
        }
        // An apostrophe: after a letter or digit (or after one and the backslash that escapes it).
        if end != Some(start + 1)
            && start > 0
            && (is_letter_or_digit(t.at(start - 1)) || (start > 1 && t.at(start - 1) == b'\\' as u16 && is_letter_or_digit(t.at(start - 2))))
        {
            let (line, col) = text_pos(f, node, text, None);
            let off = if end.is_some() {
                // More than one: the text as a whole.
                offset_at(f, line, col)
            } else {
                // The apostrophe itself: on the text's line if no line break comes before it,
                // else as many lines down and as far in as it is from that line break.
                let breaks = (0..start).filter(|&i| t.at(i) == 10).count() as u32;
                let column = match (0..start).rev().find(|&i| t.at(i) == 10) {
                    Some(nl) if breaks > 0 => (start - nl - 1) as u32,
                    _ => col + start as u32,
                };
                offset_at(f, line + breaks, column)
            };
            out.report(&TYPOGRAPHY_QUOTES, elem, off, TYPOGRAPHIC_APOSTROPHE_MESSAGE);
            return;
        }
    }
    if let Some(start) = find(t, 0, b'"') {
        if let Some(end) = find(t, start + 1, b'"') {
            if end > start + 1 && (end < n - 1 || start > 0) {
                out.report(&TYPOGRAPHY_QUOTES, elem, text_offset(f, node, text, None), DBL_QUOTES_MESSAGE);
                return;
            }
        }
    }
    if let Some(grave) = find(t, 0, b'`') {
        if grave_quoted(t, grave) {
            out.report(&TYPOGRAPHY_QUOTES, elem, text_offset(f, node, text, None), GRAVE_QUOTE_MESSAGE);
        }
    }
}
