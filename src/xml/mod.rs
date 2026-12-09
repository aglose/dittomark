//! XML: one pass over the bytes into two flat arrays, elements (in document order, each knowing
//! its parent and where its subtree ends) and attributes. Names and values are byte ranges of the
//! source; nothing is copied, and text is decoded only when a rule asks for it.
//!
//! What lint sees is the DOM its `PositionXmlParser` builds (Xerces, namespace-aware) from the text
//! `PositionXmlParser.getXmlString` decoded. This module reproduces that view:
//!
//! - **Decoding.** `decode_xml` turns a file into UTF-8 as `getXmlString` would read it (a byte
//!   order mark, else the first line's `encoding=`, else zero bytes meaning UTF-16, else UTF-8).
//!   `XmlDoc::parse_file` does it and parses.
//! - **Positions.** Lines end at `\n` (so `\r\n` files number as lint does); columns count UTF-16
//!   code units, and what lint does not see (a byte order mark, junk it drops before the first
//!   `<`) is not counted. (In a file whose lines end in a lone `\r`, lint's DOM positions count
//!   that `\r` as a line end while its offset-based ones do not; greenlight follows the latter.)
//! - **Well-formedness.** `XmlDoc::errors` is nonzero when Xerces would reject the file; lint then
//!   reports nothing in it (only a `ParserError` at the file), so the engine skips such files.
//! - **Values.** `XmlFile::value`, `text_content`, `text_nodes`/`node_value`: entities and
//!   character references decoded, line ends normalised, CDATA unwrapped, as the DOM gives them.
//! - **Locations.** `element_location`, `value_line_col`, `text_location`, `text_location_at`:
//!   where lint's `getElementLocation`, `getValueLocation`, `getLocation(textNode[, begin, end])`
//!   point, quirks included.
//! - **Namespaces.** `ns_uri`, `attr_uri`, `tools_attr`: by the URI a prefix is bound to.
//! - **Suppression.** `suppress_directive` (a `<!--suppress … -->` comment lint applies to an
//!   element) and `suppress_list_matches` (lint's matching of one name against `tools:ignore`).

use std::borrow::Cow;

pub const ANDROID_URI: &[u8] = b"http://schemas.android.com/apk/res/android";
pub const TOOLS_URI: &[u8] = b"http://schemas.android.com/tools";
pub const AUTO_URI: &[u8] = b"http://schemas.android.com/apk/res-auto";
pub const XML_URI: &[u8] = b"http://www.w3.org/XML/1998/namespace";
pub const XMLNS_URI: &[u8] = b"http://www.w3.org/2000/xmlns/";

#[derive(Clone, Copy, Debug)]
pub struct Elem {
    /// Offset of the `<` that opens the element.
    pub start: u32,
    pub name_start: u32,
    pub name_end: u32,
    /// Offset just past the `>` of the start tag.
    pub open_end: u32,
    /// Offset just past the end tag (or the start tag, if self-closing).
    pub close_end: u32,
    /// Offset of the `<` of the end tag (equal to `open_end` if self-closing).
    pub content_end: u32,
    pub attr_start: u32,
    pub attr_end: u32,
    pub parent: u32,
    /// Index one past this element's last descendant.
    pub end: u32,
    pub depth: u16,
    pub has_child_elems: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Attr {
    pub name_start: u32,
    pub name_end: u32,
    pub value_start: u32,
    pub value_end: u32,
}

pub const NO_ELEM: u32 = u32::MAX;

/// The encoding lint read a file in (`PositionXmlParser.getXmlString`). The buffer a rule sees is
/// always UTF-8; this says what it was before, for `EnforceUTF8`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum XmlEncoding {
    /// UTF-8, said or assumed.
    #[default]
    Utf8,
    Utf16Be,
    Utf16Le,
    Utf32Be,
    Utf32Le,
    Latin1,
    Ascii,
    Windows1252,
    /// An encoding greenlight does not decode (Shift_JIS, …): the bytes are taken as they are.
    Other,
}

/// Where lint puts a position: 1-based line and column, and the byte offset of that place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TextPos {
    pub line: u32,
    pub col: u32,
    pub off: u32,
}

#[derive(Default)]
pub struct XmlDoc {
    pub elems: Vec<Elem>,
    pub attrs: Vec<Attr>,
    /// Byte offset each line starts at (after each `\n`).
    pub line_starts: Vec<u32>,
    /// `<!-- … -->` comments, as byte ranges of their text.
    pub comments: Vec<(u32, u32)>,
    /// Nonzero when the file is not well-formed XML: lint's parser rejects it, and lint reports
    /// nothing in it.
    pub errors: u32,
    /// The encoding the file was read in (set by `parse_file`; `parse` assumes UTF-8).
    pub encoding: XmlEncoding,
    /// The buffer starts with a UTF-8 byte order mark. lint strips it: it is not part of line 1's
    /// columns. (`decode_xml` leaves one there for any mark it decoded a file by.)
    pub bom: bool,
    /// Where the text lint's parser reads begins: after a byte order mark, and after leading
    /// non-word characters it drops when they make the file unreadable (`#!<?xml …`). Positions
    /// count from there (`line_col`).
    pub text_start: u32,
    /// The file contains `<!--suppress ` (lint's `containsCommentSuppress`).
    pub has_suppress_comment: bool,
    stack: Vec<u32>,
    /// In-scope namespace prefixes while parsing: the prefix's byte range and the depth of the
    /// element declaring it.
    ns: Vec<(u32, u32, u16)>,
    scratch: Vec<u8>,
}

#[inline(always)]
fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b':' || b == b'-' || b == b'.' || b >= 0x80
}

#[inline(always)]
fn is_name_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b':' || b >= 0x80
}

#[inline(always)]
fn is_space(b: u8) -> bool {
    b == b' ' || b == b'\n' || b == b'\t' || b == b'\r'
}

/// Bytes the text scanner must look at: `<`, `&`, `]`, and control characters XML forbids.
static TEXT_CLASS: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 0x20 {
        if i != b'\t' as usize && i != b'\n' as usize && i != b'\r' as usize {
            t[i] = 1;
        }
        i += 1;
    }
    t[b'<' as usize] = 1;
    t[b'&' as usize] = 1;
    t[b']' as usize] = 1;
    t
};

/// UTF-16 code units in a run of UTF-8 bytes.
#[inline]
fn utf16_units(bytes: &[u8]) -> u32 {
    let mut n = 0u32;
    for &b in bytes {
        n += ((b & 0xC0) != 0x80) as u32 + (b >= 0xF0) as u32;
    }
    n
}

/// Advance from `from` over `units` UTF-16 code units of UTF-8 text; stops at the end.
fn advance_utf16(src: &[u8], from: usize, units: u32) -> usize {
    let mut i = from;
    let mut left = units as i64;
    while left > 0 && i < src.len() {
        let b = src[i];
        let (len, u) = if b < 0x80 {
            (1, 1)
        } else if b >= 0xF0 {
            (4, 2)
        } else if b >= 0xE0 {
            (3, 1)
        } else if b >= 0xC0 {
            (2, 1)
        } else {
            (1, 1)
        };
        i = (i + len).min(src.len());
        left -= u;
    }
    i
}

/// One character of UTF-8 at `i`, and its length (U+FFFD for a malformed byte).
#[inline]
fn char_at(src: &[u8], i: usize) -> (char, usize) {
    let b = src[i];
    if b < 0x80 {
        return (b as char, 1);
    }
    let len = if b >= 0xF0 {
        4
    } else if b >= 0xE0 {
        3
    } else if b >= 0xC0 {
        2
    } else {
        return ('\u{FFFD}', 1);
    };
    match src.get(i..i + len).and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.chars().next()) {
        Some(c) => (c, len),
        None => ('\u{FFFD}', 1),
    }
}

/// Java's `Character.isWhitespace`.
#[inline]
fn java_ws(c: char) -> bool {
    if (c as u32) < 0x80 {
        matches!(c, '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | '\u{1c}'..='\u{1f}' | ' ')
    } else {
        crate::java::is_whitespace(c)
    }
}

/// Whether a code point is an XML 1.0 `Char`.
#[inline]
fn is_xml_char(c: u32) -> bool {
    matches!(c, 0x9 | 0xA | 0xD | 0x20..=0xD7FF | 0xE000..=0xFFFD | 0x10000..=0x10FFFF)
}

fn predefined_entity(name: &[u8]) -> Option<char> {
    Some(match name {
        b"lt" => '<',
        b"gt" => '>',
        b"amp" => '&',
        b"quot" => '"',
        b"apos" => '\'',
        _ => return None,
    })
}

/// The reference starting at the `&` at `i`: the character it stands for and the offset after
/// its `;`. `None` if it is not a well-formed reference to a character or predefined entity.
fn reference_at(src: &[u8], i: usize) -> Option<(char, usize)> {
    let n = src.len();
    let mut j = i + 1;
    if j < n && src[j] == b'#' {
        j += 1;
        let hex = j < n && src[j] == b'x';
        if hex {
            j += 1;
        }
        let ds = j;
        let mut v: u32 = 0;
        while j < n && (if hex { src[j].is_ascii_hexdigit() } else { src[j].is_ascii_digit() }) {
            v = v.saturating_mul(if hex { 16 } else { 10 }).saturating_add((src[j] as char).to_digit(16).unwrap());
            j += 1;
        }
        if j == ds || j >= n || src[j] != b';' || !is_xml_char(v) {
            return None;
        }
        return Some((char::from_u32(v)?, j + 1));
    }
    let ns = j;
    while j < n && is_name_byte(src[j]) {
        j += 1;
    }
    if j == ns || j >= n || src[j] != b';' {
        return None;
    }
    Some((predefined_entity(&src[ns..j])?, j + 1))
}

/// Whether a qualified name is acceptable to a namespace-aware parser: no colon, or exactly one
/// with something on both sides.
#[inline]
fn qname_ok(name: &[u8]) -> bool {
    match name.iter().position(|&b| b == b':') {
        None => true,
        Some(i) => i > 0 && i + 1 < name.len() && !name[i + 1..].contains(&b':') && is_name_start(name[i + 1]),
    }
}

impl XmlDoc {
    /// Decode a file as lint reads it (`decode_xml`), then parse it. `buf` may be rewritten.
    pub fn parse_file(&mut self, buf: &mut Vec<u8>) {
        let mut scratch = std::mem::take(&mut self.scratch);
        let enc = decode_xml(buf, &mut scratch);
        self.scratch = scratch;
        self.parse(buf);
        self.encoding = enc;
    }

    /// Parse UTF-8 bytes (a UTF-8 byte order mark is allowed).
    pub fn parse(&mut self, src: &[u8]) {
        self.elems.clear();
        self.attrs.clear();
        self.line_starts.clear();
        self.comments.clear();
        self.stack.clear();
        self.ns.clear();
        self.errors = 0;
        self.encoding = XmlEncoding::Utf8;
        self.has_suppress_comment = false;
        self.line_starts.push(0);
        let n = src.len();
        self.bom = src.starts_with(&[0xEF, 0xBB, 0xBF]);
        let start0 = if self.bom { 3 } else { 0 };
        // Line starts, in one sweep of their own: text between tags is skipped by `<` search below.
        for (k, &b) in src.iter().enumerate() {
            if b == b'\n' {
                self.line_starts.push(k as u32 + 1);
            }
        }
        // Before the first `<`. White space is allowed. Anything else is "content in the prolog";
        // lint then parses again without the longest run of non-word characters (`^\W+<`) that
        // is followed by a `<`, so only a word character there makes the file unreadable; and the
        // positions it reports are in the text without that run.
        let first_lt = src[start0..].iter().position(|&b| b == b'<').map_or(n, |p| start0 + p);
        let lead = &src[start0..first_lt];
        self.text_start = start0 as u32;
        if lead.iter().any(|&b| !is_space(b)) {
            if lead.iter().any(|&b| b.is_ascii_alphanumeric() || b == b'_') {
                self.errors += 1;
            } else {
                // (`\W+` is greedy and `<` is a non-word character too: `#<<a/>` loses `#<`.
                // greenlight drops up to the first `<` only.)
                self.text_start = first_lt as u32;
            }
        }
        let start0 = self.text_start as usize;
        let mut i = first_lt;
        let mut seen_root = false;
        let mut root_done = false;
        let mut has_doctype = false;
        while i < n {
            // Text: skip to the next tag, checking what XML forbids in it.
            let top = self.stack.is_empty();
            while i < n {
                if !top {
                    // The common case, inside the root: nothing to look at but `<`, `&`, `]` and
                    // control characters.
                    while i < n && TEXT_CLASS[src[i] as usize] == 0 {
                        i += 1;
                    }
                    if i >= n {
                        break;
                    }
                }
                let b = src[i];
                if TEXT_CLASS[b as usize] == 0 {
                    if !is_space(b) {
                        self.errors += 1;
                    }
                    i += 1;
                    continue;
                }
                match b {
                    b'<' => break,
                    b'&' => {
                        if top {
                            self.errors += 1;
                        }
                        match reference_at(src, i) {
                            Some((_, next)) => i = next,
                            None => {
                                // An entity a DOCTYPE may have declared is fine; anything else is not.
                                if !(has_doctype && src.get(i + 1).is_some_and(|&c| is_name_start(c))) {
                                    self.errors += 1;
                                }
                                i += 1;
                            }
                        }
                    }
                    b']' => {
                        if top || src[i..].starts_with(b"]]>") {
                            self.errors += 1;
                        }
                        i += 1;
                    }
                    _ => {
                        // A control character.
                        self.errors += 1;
                        i += 1;
                    }
                }
            }
            if i >= n {
                break;
            }
            let tag = i;
            if src[i..].starts_with(b"<!--") {
                let end = find(src, i + 4, b"-->").unwrap_or(n);
                if end == n {
                    self.errors += 1;
                }
                // `--` may not occur inside a comment (`<!-- a -- b -->`, `<!-- a --->`).
                if find(&src[..end.min(n)], i + 4, b"--").is_some() {
                    self.errors += 1;
                } else if end < n && end > i + 4 && src[end - 1] == b'-' {
                    self.errors += 1;
                }
                self.comments.push(((i + 4) as u32, end as u32));
                if src[i + 4..end].starts_with(b"suppress ") {
                    self.has_suppress_comment = true;
                }
                i = (end + 3).min(n);
                continue;
            }
            if src[i..].starts_with(b"<![CDATA[") {
                if top {
                    self.errors += 1;
                }
                let end = find(src, i + 9, b"]]>");
                if end.is_none() {
                    self.errors += 1;
                }
                if let Some(e) = end {
                    if find(&src[..e], i + 9, b"<!--suppress ").is_some() {
                        self.has_suppress_comment = true;
                    }
                }
                i = end.map(|e| e + 3).unwrap_or(n);
                continue;
            }
            if src[i..].starts_with(b"<?") {
                let t = i + 2;
                let mut te = t;
                while te < n && is_name_byte(src[te]) {
                    te += 1;
                }
                if te == t {
                    self.errors += 1;
                }
                // The XML declaration only at the very start.
                if src[t..te].eq_ignore_ascii_case(b"xml") && tag != start0 {
                    self.errors += 1;
                }
                match find(src, i + 2, b"?>") {
                    Some(e) => i = e + 2,
                    None => {
                        self.errors += 1;
                        i = n;
                    }
                }
                continue;
            }
            if src[i..].starts_with(b"<!") {
                // DOCTYPE (an internal subset in [ … ] may hold `>`); any other `<!` is an error.
                if src[i + 2..].starts_with(b"DOCTYPE") && !seen_root {
                    has_doctype = true;
                } else {
                    self.errors += 1;
                }
                let mut depth = 0i32;
                i += 2;
                while i < n {
                    match src[i] {
                        b'[' => depth += 1,
                        b']' => depth -= 1,
                        b'>' if depth <= 0 => break,
                        _ => {}
                    }
                    i += 1;
                }
                i = (i + 1).min(n);
                continue;
            }
            if i + 1 < n && src[i + 1] == b'/' {
                // End tag.
                let mut j = i + 2;
                let ns = j;
                while j < n && is_name_byte(src[j]) {
                    j += 1;
                }
                let name = &src[ns..j];
                while j < n && is_space(src[j]) {
                    j += 1;
                }
                if j >= n || src[j] != b'>' {
                    self.errors += 1;
                }
                while j < n && src[j] != b'>' {
                    j += 1;
                }
                let after = (j + 1).min(n);
                match self.stack.pop() {
                    Some(top) => {
                        let count = self.elems.len() as u32;
                        let e = &mut self.elems[top as usize];
                        if &src[e.name_start as usize..e.name_end as usize] != name {
                            self.errors += 1;
                        }
                        e.content_end = tag as u32;
                        e.close_end = after as u32;
                        e.end = count;
                        if self.stack.is_empty() {
                            root_done = true;
                        }
                    }
                    None => self.errors += 1,
                }
                i = after;
                continue;
            }
            // Start tag.
            let mut j = i + 1;
            let ns = j;
            while j < n && is_name_byte(src[j]) {
                j += 1;
            }
            if j == ns {
                // A stray `<`.
                self.errors += 1;
                i += 1;
                continue;
            }
            if !is_name_start(src[ns]) || !qname_ok(&src[ns..j]) {
                self.errors += 1;
            }
            if root_done {
                // A second root element.
                self.errors += 1;
            }
            seen_root = true;
            let name_end = j;
            let attr_start = self.attrs.len() as u32;
            let mut self_closing = false;
            let mut first = true;
            loop {
                let ws = j;
                while j < n && is_space(src[j]) {
                    j += 1;
                }
                if j >= n {
                    self.errors += 1;
                    break;
                }
                let b = src[j];
                if b == b'>' {
                    j += 1;
                    break;
                }
                if b == b'/' {
                    self_closing = true;
                    j += 1;
                    if j >= n || src[j] != b'>' {
                        self.errors += 1;
                    }
                    while j < n && src[j] != b'>' {
                        j += 1;
                    }
                    j = (j + 1).min(n);
                    break;
                }
                if j == ws && !first {
                    // Attributes must be separated by white space.
                    self.errors += 1;
                }
                first = false;
                let an = j;
                while j < n && is_name_byte(src[j]) {
                    j += 1;
                }
                if j == an {
                    self.errors += 1;
                    j += 1;
                    continue;
                }
                if !is_name_start(src[an]) || !qname_ok(&src[an..j]) {
                    self.errors += 1;
                }
                let ae = j;
                while j < n && is_space(src[j]) {
                    j += 1;
                }
                if j < n && src[j] == b'=' {
                    j += 1;
                    while j < n && is_space(src[j]) {
                        j += 1;
                    }
                    if j < n && (src[j] == b'"' || src[j] == b'\'') {
                        let q = src[j];
                        let vs = j + 1;
                        j = vs;
                        while j < n && src[j] != q {
                            let c = src[j];
                            if TEXT_CLASS[c as usize] != 0 {
                                match c {
                                    b'<' => self.errors += 1,
                                    b'&' => {
                                        if let Some((_, next)) = reference_at(src, j) {
                                            j = next;
                                            continue;
                                        }
                                        if !(has_doctype && src.get(j + 1).is_some_and(|&c| is_name_start(c))) {
                                            self.errors += 1;
                                        }
                                    }
                                    b']' => {}
                                    _ => self.errors += 1,
                                }
                            }
                            j += 1;
                        }
                        if j >= n {
                            self.errors += 1;
                        }
                        self.attrs.push(Attr { name_start: an as u32, name_end: ae as u32, value_start: vs as u32, value_end: j as u32 });
                        j = (j + 1).min(n);
                        continue;
                    }
                }
                self.errors += 1;
            }
            let idx = self.elems.len() as u32;
            let parent = self.stack.last().copied().unwrap_or(NO_ELEM);
            if parent != NO_ELEM {
                self.elems[parent as usize].has_child_elems = true;
            }
            let depth = self.stack.len() as u16;
            self.check_attrs(src, attr_start as usize, ns, name_end, depth);
            self.elems.push(Elem {
                start: tag as u32,
                name_start: ns as u32,
                name_end: name_end as u32,
                open_end: j as u32,
                close_end: j as u32,
                content_end: j as u32,
                attr_start,
                attr_end: self.attrs.len() as u32,
                parent,
                end: idx + 1,
                depth,
                has_child_elems: false,
            });
            if !self_closing {
                self.stack.push(idx);
            } else if self.stack.is_empty() {
                root_done = true;
            }
            i = j;
        }
        if !seen_root {
            // No root element: "Premature end of file".
            self.errors += 1;
        }
        // Unclosed elements run to the end of the file.
        let count = self.elems.len() as u32;
        while let Some(top) = self.stack.pop() {
            self.errors += 1;
            let e = &mut self.elems[top as usize];
            e.end = count;
            e.content_end = n as u32;
            e.close_end = n as u32;
        }
    }

    /// The namespace checks of one start tag: duplicate attributes, empty prefix bindings, and
    /// prefixes not bound in scope.
    fn check_attrs(&mut self, src: &[u8], first: usize, name_start: usize, name_end: usize, depth: u16) {
        // Declarations of elements no longer open go out of scope.
        while self.ns.last().is_some_and(|&(_, _, d)| d >= depth) {
            self.ns.pop();
        }
        let attrs = &self.attrs[first..];
        for (k, a) in attrs.iter().enumerate() {
            let name = &src[a.name_start as usize..a.name_end as usize];
            let (len, last) = (name.len(), name[name.len() - 1]);
            for b in &attrs[k + 1..] {
                // Cheap tests first: most names differ in length or in their last byte.
                if (b.name_end - b.name_start) as usize == len && src[b.name_end as usize - 1] == last && &src[b.name_start as usize..b.name_end as usize] == name {
                    self.errors += 1;
                }
            }
            if len > 6 && name.starts_with(b"xmlns:") {
                if a.value_start == a.value_end || &name[6..] == b"xmlns" {
                    self.errors += 1;
                }
                self.ns.push((a.name_start + 6, a.name_end, depth));
            }
        }
        let ns = &self.ns;
        let bound = |p: &[u8]| -> bool { p == b"xml" || p == b"xmlns" || ns.iter().rev().any(|&(s, e, _)| &src[s as usize..e as usize] == p) };
        let mut unbound = 0;
        let ename = &src[name_start..name_end];
        if let Some(c) = ename.iter().position(|&b| b == b':') {
            if !bound(&ename[..c]) {
                unbound += 1;
            }
        }
        // The prefix last found bound: attributes mostly share one (`android:`).
        let mut ok: &[u8] = b"";
        for a in &self.attrs[first..] {
            let name = &src[a.name_start as usize..a.name_end as usize];
            if let Some(c) = name.iter().position(|&b| b == b':') {
                let p = &name[..c];
                if p != ok {
                    if bound(p) {
                        ok = p;
                    } else {
                        unbound += 1;
                    }
                }
            }
        }
        self.errors += unbound;
    }

    #[inline]
    pub fn line_of(&self, off: u32) -> u32 {
        self.line_starts.partition_point(|&s| s <= off) as u32
    }

    /// 1-based line and column of a byte offset, as lint numbers them: the column counts UTF-16
    /// code units (a character outside the BMP is two), not the byte order mark.
    pub fn line_col(&self, src: &[u8], off: u32) -> (u32, u32) {
        let line = self.line_of(off);
        let start = self.line_starts[(line - 1) as usize] as usize;
        let off = (off as usize).min(src.len());
        let skip = self.text_start as usize;
        if skip > 0 && off >= skip {
            // What lint does not see (a byte order mark, dropped junk) is not counted.
            let skip_line = self.line_of(skip as u32);
            if line == skip_line {
                return (1, utf16_units(&src[skip..off]) + 1);
            }
            return (line - (skip_line - 1), utf16_units(&src[start.min(off)..off]) + 1);
        }
        (line, utf16_units(&src[start.min(off)..off]) + 1)
    }

}

fn find(src: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from >= src.len() {
        return None;
    }
    src[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

// --- decoding ----------------------------------------------------------------------------------

/// `utf-8` in any case, `-` or `_`, at the start of `s` (what `getXmlString` looks for).
#[inline]
fn is_utf8_name(s: &[u8]) -> bool {
    s.len() >= 5 && s[0] | 0x20 == b'u' && s[1] | 0x20 == b't' && s[2] | 0x20 == b'f' && (s[3] == b'-' || s[3] == b'_') && s[4] == b'8'
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Charset {
    Utf8,
    /// UTF-16 with its own byte order mark detection, big-endian without one (Java's `UTF-16`).
    Utf16,
    Utf16Be,
    Utf16Le,
    Utf32,
    Utf32Be,
    Utf32Le,
    Latin1,
    Ascii,
    Windows1252,
    Other,
}

/// Java's charset for a name, for the ones greenlight decodes.
fn charset_named(name: &[u8]) -> Charset {
    let Ok(s) = std::str::from_utf8(name) else { return Charset::Other };
    let s = s.to_ascii_lowercase();
    match s.as_str() {
        "utf-8" | "utf8" | "unicode-1-1-utf-8" => Charset::Utf8,
        "utf-16" | "utf_16" | "utf16" | "unicode" => Charset::Utf16,
        "utf-16be" | "utf_16be" | "x-utf-16be" | "iso-10646-ucs-2" | "unicodebigunmarked" => Charset::Utf16Be,
        "utf-16le" | "utf_16le" | "x-utf-16le" | "unicodelittleunmarked" => Charset::Utf16Le,
        "utf-32" | "utf_32" | "utf32" => Charset::Utf32,
        "utf-32be" | "utf_32be" | "x-utf-32be" => Charset::Utf32Be,
        "utf-32le" | "utf_32le" | "x-utf-32le" => Charset::Utf32Le,
        "iso-8859-1" | "iso8859_1" | "iso_8859_1" | "iso_8859-1" | "iso8859-1" | "latin1" | "l1" | "cp819" | "ibm819" | "ibm-819" | "819" | "csisolatin1"
        | "iso-ir-100" | "8859_1" | "iso_8859-1:1987" => Charset::Latin1,
        "us-ascii" | "ascii" | "iso646-us" | "646" | "us" | "cp367" | "ibm367" | "iso_646.irv:1983" | "ansi_x3.4-1968" | "ansi_x3.4-1986" | "csascii"
        | "default" | "iso-ir-6" => Charset::Ascii,
        "windows-1252" | "cp1252" | "cp5348" | "ibm-1252" | "ibm1252" => Charset::Windows1252,
        _ => Charset::Other,
    }
}

/// Windows-1252's 0x80..0x9F (Java maps the five undefined ones to U+FFFD).
const CP1252_HIGH: [u16; 32] = [
    0x20AC, 0xFFFD, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0xFFFD, 0x017D, 0xFFFD, 0xFFFD, 0x2018,
    0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0xFFFD, 0x017E, 0x0178,
];

/// Turn a file's bytes into UTF-8 as lint reads them (`PositionXmlParser.getXmlString`): by a
/// byte order mark; else by the first line (`utf-8` anywhere before its first `>` means UTF-8,
/// else its `encoding="…"`); else by zero bytes on the first line (UTF-16); else UTF-8. When the
/// file is UTF-8 or ASCII already, nothing is copied and only the first line is read. A file lint
/// decoded by a byte order mark is left with a UTF-8 byte order mark at its start (which
/// `line_col` does not count), so rules can still tell. `scratch` is a reused buffer.
pub fn decode_xml(buf: &mut Vec<u8>, scratch: &mut Vec<u8>) -> XmlEncoding {
    let data = &buf[..];
    let len = data.len();
    let mut offset = 0;
    let mut charset: Option<Charset> = None;
    let mut default = Charset::Utf8;
    if len > 4 {
        let bom = match data {
            [0xEF, 0xBB, 0xBF, ..] => Some((Charset::Utf8, 3)),
            [0xFE, 0xFF, ..] => Some((Charset::Utf16, 2)),
            [0, 0, 0xFE, 0xFF, ..] => Some((Charset::Utf32, 4)),
            [0xFF, 0xFE, 0, 0, ..] => Some((Charset::Utf32Le, 4)),
            [0xFF, 0xFE, ..] => Some((Charset::Utf16Le, 2)),
            _ => None,
        };
        if let Some((c, o)) = bom {
            charset = Some(c);
            default = c;
            offset = o;
        }
    }
    let (mut odd_zero, mut even_zero) = (false, false);
    let mut prologue_start: Option<usize> = None;
    let mut k = offset;
    while k < len {
        let b = data[k];
        if b == 0 {
            if (k - offset) % 2 == 0 {
                even_zero = true;
            } else {
                odd_zero = true;
            }
        } else if b == b'\n' || b == b'\r' {
            break;
        } else if b == b'<' {
            prologue_start = Some(k);
        } else if b == b'>' {
            if k >= 4 && (0..=k - 4).any(|i| is_utf8_name(&data[i..])) {
                charset = Some(Charset::Utf8);
            } else if charset.is_none() {
                if let Some(ps) = prologue_start {
                    // The declaration with its zero bytes dropped; `encoding=['"](\S*)['"]` from
                    // the first `encoding`.
                    let mut prologue: Vec<u8> = Vec::new();
                    prologue.extend(data[ps..=k].iter().copied().filter(|&c| c != 0));
                    if let Some(at) = prologue.windows(8).position(|w| w == b"encoding") {
                        if let Some(name) = encoding_value(&prologue, at) {
                            charset = Some(charset_named(name));
                        }
                    }
                }
            }
            break;
        }
        k += 1;
    }
    let charset = charset.unwrap_or(if odd_zero {
        Charset::Utf16Le
    } else if even_zero {
        Charset::Utf16
    } else {
        default
    });
    let bom = offset > 0;
    let result = match charset {
        Charset::Utf8 => return XmlEncoding::Utf8,
        Charset::Other => return XmlEncoding::Other,
        Charset::Latin1 | Charset::Ascii | Charset::Windows1252 => {
            let enc = match charset {
                Charset::Latin1 => XmlEncoding::Latin1,
                Charset::Ascii => XmlEncoding::Ascii,
                _ => XmlEncoding::Windows1252,
            };
            if !data[offset..].iter().any(|&b| b >= 0x80) && offset == 0 {
                return enc;
            }
            scratch.clear();
            scratch.reserve(len + len / 8);
            if bom {
                scratch.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            }
            for &b in &data[offset..] {
                let c = if b < 0x80 {
                    b as u32
                } else {
                    match charset {
                        Charset::Latin1 => b as u32,
                        Charset::Ascii => 0xFFFD,
                        _ if b < 0xA0 => CP1252_HIGH[(b - 0x80) as usize] as u32,
                        _ => b as u32,
                    }
                };
                push_utf8(scratch, c);
            }
            enc
        }
        Charset::Utf16 | Charset::Utf16Be | Charset::Utf16Le => {
            let mut at = offset;
            let mut le = charset == Charset::Utf16Le;
            if charset == Charset::Utf16 && offset == 0 && len >= 2 {
                // Java's UTF-16 reads a byte order mark of its own, else big-endian.
                if data[0] == 0xFE && data[1] == 0xFF {
                    at = 2;
                } else if data[0] == 0xFF && data[1] == 0xFE {
                    at = 2;
                    le = true;
                }
            }
            scratch.clear();
            scratch.reserve(len);
            if bom || at > 0 {
                scratch.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            }
            let unit = |i: usize| -> u32 {
                if le {
                    data[i] as u32 | (data[i + 1] as u32) << 8
                } else {
                    (data[i] as u32) << 8 | data[i + 1] as u32
                }
            };
            let mut i = at;
            while i + 1 < len {
                let u = unit(i);
                i += 2;
                let c = if (0xD800..0xDC00).contains(&u) && i + 1 < len && (0xDC00..0xE000).contains(&unit(i)) {
                    let lo = unit(i);
                    i += 2;
                    0x10000 + ((u - 0xD800) << 10) + (lo - 0xDC00)
                } else if (0xD800..0xE000).contains(&u) {
                    0xFFFD
                } else {
                    u
                };
                push_utf8(scratch, c);
            }
            if i < len {
                push_utf8(scratch, 0xFFFD);
            }
            if le {
                XmlEncoding::Utf16Le
            } else {
                XmlEncoding::Utf16Be
            }
        }
        Charset::Utf32 | Charset::Utf32Be | Charset::Utf32Le => {
            let le = charset == Charset::Utf32Le;
            scratch.clear();
            scratch.reserve(len / 2);
            if bom {
                scratch.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
            }
            let mut i = offset;
            while i + 3 < len {
                let w = &data[i..i + 4];
                let c = if le { u32::from_le_bytes([w[0], w[1], w[2], w[3]]) } else { u32::from_be_bytes([w[0], w[1], w[2], w[3]]) };
                push_utf8(scratch, if char::from_u32(c).is_some() { c } else { 0xFFFD });
                i += 4;
            }
            if le {
                XmlEncoding::Utf32Le
            } else {
                XmlEncoding::Utf32Be
            }
        }
    };
    std::mem::swap(buf, scratch);
    result
}

fn push_utf8(out: &mut Vec<u8>, c: u32) {
    let ch = char::from_u32(c).unwrap_or('\u{FFFD}');
    let mut b = [0u8; 4];
    out.extend_from_slice(ch.encode_utf8(&mut b).as_bytes());
}

/// `encoding=['"](\S*)['"]` searched from `from`: the value (greedy: to the last quote before
/// white space).
fn encoding_value(src: &[u8], from: usize) -> Option<&[u8]> {
    let mut at = from;
    while at + 9 < src.len() + 1 {
        if src[at..].starts_with(b"encoding=") && at + 9 < src.len() && (src[at + 9] == b'"' || src[at + 9] == b'\'') {
            let start = at + 10;
            let run = src[start..].iter().position(|&b| matches!(b, 9..=13 | 32)).unwrap_or(src.len() - start);
            if let Some(close) = src[start..start + run].iter().rposition(|&b| b == b'"' || b == b'\'') {
                return Some(&src[start..start + close]);
            }
        }
        at += 1;
    }
    None
}

// --- the file as rules see it ------------------------------------------------------------------

/// One parsed XML file, as a rule sees it.
pub struct XmlFile<'a> {
    pub path: &'a str,
    pub src: &'a [u8],
    pub doc: &'a XmlDoc,
    /// What kind of resource file it is, from its folder.
    pub kind: crate::rules::XmlKind,
}

/// A text or CDATA node, a direct child of an element, as lint's DOM has it: a run of character
/// data between markup (elements, comments, CDATA sections; processing instructions do not split
/// it).
#[derive(Clone, Copy, Debug)]
pub struct TextNode {
    /// The raw bytes of the node: for text, from its first byte to its last (a processing
    /// instruction inside is skipped when decoding); for CDATA, the content between `<![CDATA[`
    /// and `]]>`.
    pub start: u32,
    pub end: u32,
    pub cdata: bool,
    /// Where lint starts looking for the node: the `<` of the previous sibling when that is an
    /// element or a comment (for a comment, the last `<` in it), else of the parent.
    anchor: u32,
    /// The end of that sibling or parent.
    anchor_end: u32,
}

impl<'a> XmlFile<'a> {
    #[inline]
    pub fn name(&self, e: u32) -> &'a [u8] {
        let el = &self.doc.elems[e as usize];
        &self.src[el.name_start as usize..el.name_end as usize]
    }

    #[inline]
    pub fn attrs(&self, e: u32) -> &'a [Attr] {
        let el = &self.doc.elems[e as usize];
        // The attribute array lives as long as the document does.
        let all: &'a [Attr] = &self.doc.attrs;
        &all[el.attr_start as usize..el.attr_end as usize]
    }

    #[inline]
    pub fn attr_name(&self, a: &Attr) -> &'a [u8] {
        &self.src[a.name_start as usize..a.name_end as usize]
    }

    /// An attribute's value as written (entities not decoded). See `value` for the DOM's.
    #[inline]
    pub fn attr_value(&self, a: &Attr) -> &'a [u8] {
        &self.src[a.value_start as usize..a.value_end as usize]
    }

    /// The attribute with exactly this (prefixed) name.
    pub fn attr(&self, e: u32, name: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| self.attr_name(a) == name)
    }

    pub fn attr_str(&self, e: u32, name: &[u8]) -> Option<&'a [u8]> {
        self.attr(e, name).map(|a| self.attr_value(a))
    }

    pub fn children(&self, e: u32) -> XmlChildren<'a> {
        XmlChildren { doc: self.doc, cur: e + 1, end: self.doc.elems[e as usize].end }
    }

    pub fn parent(&self, e: u32) -> Option<u32> {
        let p = self.doc.elems[e as usize].parent;
        if p == NO_ELEM {
            None
        } else {
            Some(p)
        }
    }

    /// The raw text between an element's start and end tags.
    pub fn content(&self, e: u32) -> &'a [u8] {
        let el = &self.doc.elems[e as usize];
        &self.src[el.open_end as usize..el.content_end as usize]
    }

    pub fn root(&self) -> Option<u32> {
        if self.doc.elems.is_empty() {
            None
        } else {
            Some(0)
        }
    }

    /// Every element, in document order.
    pub fn elems(&self) -> std::ops::Range<u32> {
        0..self.doc.elems.len() as u32
    }

    /// An attribute's name without its namespace prefix (`layout_width` of `android:layout_width`).
    #[inline]
    pub fn local(&self, a: &Attr) -> &'a [u8] {
        let n = self.attr_name(a);
        match n.iter().position(|&b| b == b':') {
            Some(i) => &n[i + 1..],
            None => n,
        }
    }

    /// The DOM's `getLocalName()` of an attribute: `None` for an attribute without a prefix (lint
    /// creates those without a namespace, and their local name is null; lint's visitor then
    /// dispatches on the whole name).
    pub fn dom_local_name(&self, a: &Attr) -> Option<&'a [u8]> {
        let n = self.attr_name(a);
        n.iter().position(|&b| b == b':').map(|i| &n[i + 1..])
    }

    /// An attribute's namespace prefix (`android` of `android:layout_width`; empty if none).
    #[inline]
    pub fn prefix(&self, a: &Attr) -> &'a [u8] {
        let n = self.attr_name(a);
        match n.iter().position(|&b| b == b':') {
            Some(i) => &n[..i],
            None => &n[..0],
        }
    }

    /// Whether an attribute is in the Android namespace. greenlight goes by the conventional prefix
    /// (`android:`), which is what `xmlns:android` is bound to in practice; `attr_uri` goes by
    /// the namespace itself.
    #[inline]
    pub fn is_android(&self, a: &Attr) -> bool {
        self.prefix(a) == b"android"
    }

    /// The `android:` attribute with this local name.
    pub fn android(&self, e: u32, local: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| self.is_android(a) && self.local(a) == local)
    }

    /// The value of the `android:` attribute with this local name.
    pub fn android_str(&self, e: u32, local: &[u8]) -> Option<&'a [u8]> {
        self.android(e, local).map(|a| self.attr_value(a))
    }

    /// The attribute with this prefix and local name (`b"app"`, `b"layout_constraintTop_toTopOf"`).
    pub fn attr_ns(&self, e: u32, prefix: &[u8], local: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| self.prefix(a) == prefix && self.local(a) == local)
    }

    /// An element's text content with surrounding whitespace removed (raw: entities not decoded).
    pub fn text(&self, e: u32) -> &'a [u8] {
        let mut t = self.content(e);
        while let [first, rest @ ..] = t {
            if is_space(*first) {
                t = rest;
            } else {
                break;
            }
        }
        while let [rest @ .., last] = t {
            if is_space(*last) {
                t = rest;
            } else {
                break;
            }
        }
        t
    }

    /// An element's name as text.
    pub fn name_str(&self, e: u32) -> &'a str {
        std::str::from_utf8(self.name(e)).unwrap_or("")
    }

    pub fn elem(&self, e: u32) -> &'a Elem {
        let all: &'a [Elem] = &self.doc.elems;
        &all[e as usize]
    }

    /// The 1-based line of a byte offset.
    pub fn line_of(&self, off: u32) -> u32 {
        self.doc.line_of(off)
    }

    /// 1-based line and column of a byte offset, as lint counts them.
    pub fn line_col(&self, off: u32) -> (u32, u32) {
        self.doc.line_col(self.src, off)
    }

    /// The resource folder this file is in (`values-es`, `layout`), or empty.
    pub fn folder(&self) -> &'a str {
        let mut parts = self.path.rsplit('/');
        parts.next();
        parts.next().unwrap_or("")
    }

    /// The file's name without directory or extension.
    pub fn stem(&self) -> &'a str {
        let name = self.path.rsplit('/').next().unwrap_or(self.path);
        name.split('.').next().unwrap_or(name)
    }

    // --- the DOM's values ---------------------------------------------------------------------

    /// An attribute's value as lint's DOM gives it (`attr.value`, `getAttribute`): references to
    /// characters and the predefined entities decoded; each literal tab, line feed, carriage
    /// return or `\r\n` becomes one space (attribute-value normalisation). Borrowed unless the
    /// value has one of those.
    pub fn value(&self, a: &Attr) -> Cow<'a, [u8]> {
        let raw = self.attr_value(a);
        if !raw.iter().any(|&b| b == b'&' || b == b'\t' || b == b'\n' || b == b'\r') {
            return Cow::Borrowed(raw);
        }
        let mut out = Vec::with_capacity(raw.len());
        decode_into(raw, true, &mut out);
        Cow::Owned(out)
    }

    /// The decoded value of the attribute with exactly this (prefixed) name.
    pub fn value_of(&self, e: u32, name: &[u8]) -> Option<Cow<'a, [u8]>> {
        self.attr(e, name).map(|a| self.value(a))
    }

    /// An element's `getTextContent()`: the text of every text and CDATA node inside it, child
    /// elements' included, in order; comments and processing instructions dropped; references
    /// decoded; line ends (`\r\n`, a lone `\r`) as `\n`. Borrowed when the content is plain text.
    pub fn text_content(&self, e: u32) -> Cow<'a, [u8]> {
        let raw = self.content(e);
        if !raw.iter().any(|&b| b == b'<' || b == b'&' || b == b'\r') {
            return Cow::Borrowed(raw);
        }
        let el = self.elem(e);
        let src = self.src;
        let mut out = Vec::with_capacity(raw.len());
        let (mut i, end) = (el.open_end as usize, el.content_end as usize);
        let mut next = e + 1;
        while i < end {
            if src[i] != b'<' {
                let t = src[i..end].iter().position(|&b| b == b'<').map_or(end, |p| i + p);
                decode_into(&src[i..t], false, &mut out);
                i = t;
                continue;
            }
            if src[i..].starts_with(b"<!--") {
                i = find(src, i + 4, b"-->").map_or(end, |p| p + 3);
            } else if src[i..].starts_with(b"<![CDATA[") {
                let ce = find(src, i + 9, b"]]>").unwrap_or(end);
                normalize_newlines(&src[i + 9..ce.min(end)], &mut out);
                i = ce + 3;
            } else if src[i..].starts_with(b"<?") {
                i = find(src, i + 2, b"?>").map_or(end, |p| p + 2);
            } else if next < el.end && self.doc.elems[next as usize].start as usize == i {
                // A descendant's start tag.
                i = self.doc.elems[next as usize].open_end as usize;
                next += 1;
            } else {
                // An end tag.
                i = src[i..end].iter().position(|&b| b == b'>').map_or(end, |p| i + p + 1);
            }
        }
        Cow::Owned(out)
    }

    /// The text and CDATA nodes that are direct children of an element, in order.
    pub fn text_nodes(&self, e: u32) -> TextNodes<'a> {
        let el = self.elem(e);
        TextNodes {
            src: self.src,
            doc: self.doc,
            pos: el.open_end,
            end: el.content_end,
            next_child: e + 1,
            child_end: el.end,
            anchor: el.start,
            anchor_end: el.close_end,
            parent_start: el.start,
            parent_end: el.close_end,
        }
    }

    /// A node's `getNodeValue()`: decoded (text) or as written (CDATA), line ends as `\n`.
    pub fn node_value(&self, n: &TextNode) -> Cow<'a, [u8]> {
        let raw = &self.src[n.start as usize..n.end as usize];
        if !raw.iter().any(|&b| b == b'&' || b == b'\r' || (!n.cdata && b == b'<')) {
            return Cow::Borrowed(raw);
        }
        let mut out = Vec::with_capacity(raw.len());
        if n.cdata {
            normalize_newlines(raw, &mut out);
        } else {
            // A processing instruction inside does not end the node, and is not in its value.
            let mut i = 0;
            while i < raw.len() {
                if raw[i] == b'<' && raw[i..].starts_with(b"<?") {
                    i = find(raw, i + 2, b"?>").map_or(raw.len(), |p| p + 2);
                    continue;
                }
                let t = raw[i + 1..].iter().position(|&b| b == b'<').map_or(raw.len(), |p| i + 1 + p);
                decode_into(&raw[i..t], false, &mut out);
                i = t;
            }
        }
        Cow::Owned(out)
    }

    /// Where lint's `context.getLocation(textNode)` points: past the first `>` after the start of
    /// the node's previous sibling (if that is an element or a comment) or of its parent (a `"`
    /// toggles "inside an attribute", a `'` does not), then past the white space the node's value
    /// starts with (unless it is all white space). For CDATA, white space and `<![CDATA[` after
    /// that `>` are skipped, the white space without counting columns. Lines and columns are
    /// counted over the decoded value from there, so they can differ from the place in the file
    /// when references or line ends were decoded; `off` is lint's offset (that `>` plus the
    /// number of UTF-16 units skipped).
    pub fn text_location(&self, n: &TextNode) -> TextPos {
        self.text_pos(n, None)
    }

    /// Where lint's `context.getLocation(textNode, begin, end)` starts, for a byte index into
    /// `node_value(n)`. lint counts `begin` characters of the value from where
    /// `text_location`'s search for `>` ends; when `begin` is the whole value, it points there.
    pub fn text_location_at(&self, n: &TextNode, begin: usize) -> TextPos {
        self.text_pos(n, Some(begin))
    }

    fn text_pos(&self, n: &TextNode, begin: Option<usize>) -> TextPos {
        let src = self.src;
        let doc = self.doc;
        let anchor = n.anchor as usize;
        let (mut line, col1) = doc.line_col(src, n.anchor);
        let mut col = col1 - 1;
        let end = (n.anchor_end as usize).min(src.len().saturating_sub(1));
        let mut k = anchor;
        let mut in_attr = false;
        let mut found = None;
        while k <= end {
            let c = src[k];
            if c == b'>' && !in_attr {
                found = Some(k);
                break;
            }
            if c == b'"' {
                in_attr = !in_attr;
            } else if c == b'\n' {
                line += 1;
                col = 0;
                k += 1;
                continue;
            }
            col += ((c & 0xC0) != 0x80) as u32 + (c >= 0xF0) as u32;
            k += 1;
        }
        let Some(gt) = found else { return TextPos { line, col: col1, off: n.anchor } };
        let mut off = gt + 1;
        col += 1;
        if n.cdata {
            while off < src.len() {
                let (c, l) = char_at(src, off);
                if !java_ws(c) {
                    break;
                }
                if c == '\n' {
                    line += 1;
                    col = 0;
                }
                off += l;
            }
            if src[off..].starts_with(b"<![CDATA[") {
                off += 9;
                col += 9;
            }
        }
        // Walk the node's value.
        let value = self.node_value(n);
        let total = std::str::from_utf8(&value).map_or(value.len(), |s| s.chars().map(|c| c.len_utf16()).sum::<usize>());
        let (mut nl, mut nc) = (line, col);
        let mut index = 0usize; // UTF-16 units
        let text = String::from_utf8_lossy(&value);
        match begin {
            Some(b) => {
                let b = b.min(value.len());
                for ch in text[..floor_char(&text, b)].chars() {
                    if ch == '\n' {
                        nl += 1;
                        nc = 0;
                    } else {
                        nc += ch.len_utf16() as u32;
                    }
                    index += ch.len_utf16();
                }
            }
            None => {
                for ch in text.chars() {
                    if ch == '\n' {
                        nl += 1;
                        nc = 0;
                    } else if java_ws(ch) {
                        nc += ch.len_utf16() as u32;
                    } else {
                        break;
                    }
                    index += ch.len_utf16();
                }
            }
        }
        if index == total {
            index = 0;
        } else {
            line = nl;
            col = nc;
        }
        TextPos { line, col: col + 1, off: advance_utf16(src, off, index as u32) as u32 }
    }

    // --- locations ----------------------------------------------------------------------------

    /// lint's `getElementLocation(element)` (and `context.getElementLocation`): the element's
    /// `<` when the whole element, end tag included, is on one line; else its name.
    pub fn element_location(&self, e: u32) -> u32 {
        let el = self.elem(e);
        let last = el.close_end.saturating_sub(1).max(el.start);
        if self.doc.line_of(el.start) == self.doc.line_of(last) {
            el.start
        } else {
            el.name_start
        }
    }

    /// lint's `getValueLocation(attribute)` as line and column: the line is the attribute name's
    /// (even when the value starts on a later line), the column the value's first character's on
    /// its own line.
    pub fn value_line_col(&self, a: &Attr) -> (u32, u32) {
        (self.line_col(a.name_start).0, self.line_col(a.value_start).1)
    }

    // --- attributes in lint's order -----------------------------------------------------------

    /// An element's attributes in the order lint's visitor meets them: sorted by qualified name
    /// (the DOM keeps them so), `xmlns` declarations included.
    pub fn attrs_lint_order(&self, e: u32) -> LintOrder<'a> {
        LintOrder { src: self.src, attrs: self.attrs(e), last: None }
    }

    // --- namespaces ---------------------------------------------------------------------------

    /// The namespace URI a prefix is bound to at an element (`xml` is always bound; the empty
    /// prefix asks for the default namespace).
    pub fn ns_uri(&self, e: u32, prefix: &[u8]) -> Option<&'a [u8]> {
        if prefix == b"xml" {
            return Some(XML_URI);
        }
        if prefix == b"xmlns" {
            return Some(XMLNS_URI);
        }
        let mut cur = Some(e);
        while let Some(el) = cur {
            for a in self.attrs(el) {
                let name = self.attr_name(a);
                let hit = if prefix.is_empty() { name == b"xmlns" } else { name.len() == 6 + prefix.len() && name.starts_with(b"xmlns:") && &name[6..] == prefix };
                if hit {
                    return Some(self.attr_value(a));
                }
            }
            cur = self.parent(el);
        }
        None
    }

    /// The namespace URI of an attribute of `e` (`None` without a prefix: such attributes are in
    /// no namespace).
    pub fn attr_ns_uri(&self, e: u32, a: &Attr) -> Option<&'a [u8]> {
        let p = self.prefix(a);
        if p.is_empty() {
            return None;
        }
        self.ns_uri(e, p)
    }

    /// The attribute in this namespace with this local name, whatever prefix the file binds the
    /// namespace to (`getAttributeNodeNS`).
    pub fn attr_uri(&self, e: u32, uri: &[u8], local: &[u8]) -> Option<&'a Attr> {
        self.attrs(e).iter().find(|a| {
            let n = self.attr_name(a);
            n.len() > local.len() && n.ends_with(local) && n[n.len() - local.len() - 1] == b':' && self.attr_ns_uri(e, a) == Some(uri)
        })
    }

    /// The `tools:` attribute with this local name, by the tools namespace's URI.
    pub fn tools_attr(&self, e: u32, local: &[u8]) -> Option<&'a Attr> {
        self.attr_uri(e, TOOLS_URI, local)
    }

    // --- suppression --------------------------------------------------------------------------

    /// The `<!--suppress … -->` directive lint applies to an element (`XmlContext
    /// .isSuppressedWithComment`, `Context.getSuppressionDirective`): from the line before the
    /// element's `<` (looking further up past lines of white space only), the text after the
    /// last `<!--suppress ` there up to the end of that line. `None` if there is none, or when
    /// the element starts on the first line. lint looks at the element and every element
    /// around it; match ids in it with `directive_names`.
    pub fn suppress_directive(&self, e: u32) -> Option<&'a [u8]> {
        if !self.doc.has_suppress_comment {
            return None;
        }
        const PREFIX: &[u8] = b"<!--suppress ";
        let src = self.src;
        // lint looks in the file's text (byte order mark dropped, any leading junk kept).
        let base = if self.doc.bom { 3 } else { 0 };
        let start = self.elem(e).start as usize;
        let line_start = src[..start].iter().rposition(|&b| b == b'\n').map_or(base, |p| p + 1);
        if line_start <= base + 1 {
            return None;
        }
        // findPrefixOnPreviousLine.
        let mut off = line_start as isize - 2;
        let mut seen = false;
        while off >= base as isize {
            let c = src[off as usize];
            if seen && c == b'\n' {
                return None;
            }
            if !seen && !(c < 0x80 && java_ws(c as char)) {
                seen = true;
            }
            if c == b'<' && src[off as usize..].starts_with(PREFIX) {
                let from = off as usize + PREFIX.len();
                return (from < line_start).then(|| &src[from..line_start]);
            }
            off -= 1;
        }
        None
    }

    /// A line's bytes (1-based), without its line end.
    pub fn line_text(&self, line: u32) -> &'a [u8] {
        let starts = &self.doc.line_starts;
        let s = starts[(line - 1) as usize] as usize;
        let mut e = starts.get(line as usize).map_or(self.src.len(), |&x| x as usize);
        while e > s && (self.src[e - 1] == b'\n' || self.src[e - 1] == b'\r') {
            e -= 1;
        }
        &self.src[s..e]
    }
}

/// Whether a `<!--suppress … -->` directive names `id` (lint's `lineContainsId`): case-insensitive,
/// as a whole word (delimited by characters that are not Java identifier parts), or right after
/// `AndroidLint`. lint asks it for the issue's id, each of its aliases, `all`, its category's name
/// and full name and those of the categories above.
pub fn directive_names(line: &[u8], id: &str) -> bool {
    let id = id.as_bytes();
    if id.is_empty() || line.len() < id.len() {
        return false;
    }
    let delim = |i: usize| -> bool {
        let (c, _) = char_at(line, i);
        !crate::java::is_java_identifier_part(c)
    };
    // The character before `i` (UTF-8): its start.
    let prev_start = |i: usize| -> usize {
        let mut p = i - 1;
        while p > 0 && (line[p] & 0xC0) == 0x80 {
            p -= 1;
        }
        p
    };
    let mut i = 0;
    while i + id.len() <= line.len() {
        if line[i..i + id.len()].eq_ignore_ascii_case(id) {
            let end = i + id.len();
            let after_ok = end >= line.len() || delim(end);
            if after_ok {
                if i == 0 || delim(prev_start(i)) {
                    return true;
                }
                const STUDIO: &[u8] = b"AndroidLint";
                if i >= STUDIO.len() && &line[i - STUDIO.len()..i] == STUDIO && (i == STUDIO.len() || delim(prev_start(i - STUDIO.len()))) {
                    return true;
                }
            }
        }
        i += 1;
    }
    false
}

/// Whether a `tools:ignore` value (decoded: `XmlFile::value`) suppresses by `name` (lint's
/// `LintDriver.isSuppressed(issue, string)` for one name): a value without a comma is compared
/// whole (not trimmed); with commas, each part trimmed. A part matches if it is `all` (any case),
/// `name` (any case), or `AndroidLint` followed by `name` (the rest in any case). lint asks it for
/// the issue's id and each alias (so an old id suppresses the issue that replaced it), and for
/// the category's name, and the full names of the category and those above it.
pub fn suppress_list_matches(list: &[u8], name: &str) -> bool {
    let one = |part: &[u8]| -> bool {
        part.eq_ignore_ascii_case(b"all") || part.eq_ignore_ascii_case(name.as_bytes()) || part.strip_prefix(b"AndroidLint").is_some_and(|r| r.eq_ignore_ascii_case(name.as_bytes()))
    };
    if !list.contains(&b',') {
        return !list.is_empty() && one(list);
    }
    list.split(|&b| b == b',').any(|p| one(trim_ws(p)))
}

/// Guava's `trimResults()`: white space (`CharMatcher.whitespace()`, ASCII part) off both ends.
fn trim_ws(mut p: &[u8]) -> &[u8] {
    while let [f, rest @ ..] = p {
        if matches!(f, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
            p = rest;
        } else {
            break;
        }
    }
    while let [rest @ .., l] = p {
        if matches!(l, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
            p = rest;
        } else {
            break;
        }
    }
    p
}

/// The largest char boundary at or below `i`.
fn floor_char(s: &str, mut i: usize) -> usize {
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

/// Line ends as XML reads them: `\r\n` and a lone `\r` become `\n`.
fn normalize_newlines(raw: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < raw.len() {
        let b = raw[i];
        if b == b'\r' {
            out.push(b'\n');
            if raw.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        } else {
            out.push(b);
        }
        i += 1;
    }
}

/// Decode character data: references, line ends; in an attribute value also tabs and line ends
/// to spaces. A reference that is not well-formed is kept as written.
fn decode_into(raw: &[u8], attr: bool, out: &mut Vec<u8>) {
    let mut i = 0;
    while i < raw.len() {
        let b = raw[i];
        match b {
            b'&' => match reference_at(raw, i) {
                Some((c, next)) => {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                    i = next;
                    continue;
                }
                None => out.push(b),
            },
            b'\r' => {
                out.push(if attr { b' ' } else { b'\n' });
                if raw.get(i + 1) == Some(&b'\n') {
                    i += 1;
                }
            }
            b'\n' | b'\t' if attr => out.push(b' '),
            _ => out.push(b),
        }
        i += 1;
    }
}

pub struct XmlChildren<'a> {
    doc: &'a XmlDoc,
    cur: u32,
    end: u32,
}

impl Iterator for XmlChildren<'_> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.cur >= self.end {
            return None;
        }
        let c = self.cur;
        self.cur = self.doc.elems[c as usize].end;
        Some(c)
    }
}

/// `XmlFile::text_nodes`.
pub struct TextNodes<'a> {
    src: &'a [u8],
    doc: &'a XmlDoc,
    pos: u32,
    end: u32,
    next_child: u32,
    child_end: u32,
    /// The positioned node before the next text node (previous sibling element or comment, or
    /// the parent).
    anchor: u32,
    anchor_end: u32,
    parent_start: u32,
    parent_end: u32,
}

impl Iterator for TextNodes<'_> {
    type Item = TextNode;
    fn next(&mut self) -> Option<TextNode> {
        let src = self.src;
        let end = self.end as usize;
        let mut i = self.pos as usize;
        let mut text_start: Option<usize> = None;
        let mut text_end = i;
        while i < end {
            if src[i] != b'<' {
                if text_start.is_none() {
                    text_start = Some(i);
                }
                i = src[i..end].iter().position(|&b| b == b'<').map_or(end, |p| i + p);
                text_end = i;
                continue;
            }
            if src[i..].starts_with(b"<?") {
                // Not a node: text runs on across it.
                i = find(src, i + 2, b"?>").map_or(end, |p| p + 2).min(end);
                if text_start.is_some() {
                    text_end = i;
                }
                continue;
            }
            // Any other markup ends a pending text node.
            if let Some(ts) = text_start {
                let node = TextNode { start: ts as u32, end: text_end as u32, cdata: false, anchor: self.anchor, anchor_end: self.anchor_end };
                self.pos = i as u32;
                // The text node is now the previous sibling: not positioned.
                self.anchor = self.parent_start;
                self.anchor_end = self.parent_end;
                return Some(node);
            }
            if src[i..].starts_with(b"<!--") {
                let ce = find(src, i + 4, b"-->").map_or(end, |p| p + 3);
                // lint positions a comment at the last `<` before its end.
                let at = src[i..ce.min(src.len())].iter().rposition(|&b| b == b'<').map_or(i, |p| i + p);
                self.anchor = at as u32;
                self.anchor_end = ce as u32;
                i = ce;
            } else if src[i..].starts_with(b"<![CDATA[") {
                let ce = find(src, i + 9, b"]]>").unwrap_or(end);
                let node = TextNode { start: (i + 9) as u32, end: ce as u32, cdata: true, anchor: self.anchor, anchor_end: self.anchor_end };
                self.pos = (ce + 3).min(end) as u32;
                self.anchor = self.parent_start;
                self.anchor_end = self.parent_end;
                return Some(node);
            } else if self.next_child < self.child_end && self.doc.elems[self.next_child as usize].start as usize == i {
                let c = &self.doc.elems[self.next_child as usize];
                self.anchor = c.start;
                self.anchor_end = c.close_end;
                i = c.close_end as usize;
                self.next_child = c.end;
            } else {
                // A stray end tag or `<`: skip it.
                i = src[i..end].iter().position(|&b| b == b'>').map_or(end, |p| i + p + 1);
            }
        }
        self.pos = end as u32;
        text_start.map(|ts| TextNode { start: ts as u32, end: text_end as u32, cdata: false, anchor: self.anchor, anchor_end: self.anchor_end })
    }
}

/// `XmlFile::attrs_lint_order`: attributes by qualified name, without allocating.
pub struct LintOrder<'a> {
    src: &'a [u8],
    attrs: &'a [Attr],
    last: Option<usize>,
}

impl<'a> Iterator for LintOrder<'a> {
    type Item = &'a Attr;
    fn next(&mut self) -> Option<&'a Attr> {
        let name = |i: usize| &self.src[self.attrs[i].name_start as usize..self.attrs[i].name_end as usize];
        let mut best: Option<usize> = None;
        for i in 0..self.attrs.len() {
            if let Some(l) = self.last {
                if (name(i), i) <= (name(l), l) {
                    continue;
                }
            }
            if best.is_none_or(|b| (name(i), i) < (name(b), b)) {
                best = Some(i);
            }
        }
        self.last = best;
        best.map(|b| &self.attrs[b])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::XmlKind;

    fn doc(src: &[u8]) -> XmlDoc {
        let mut d = XmlDoc::default();
        d.parse(src);
        d
    }

    fn file<'a>(src: &'a [u8], d: &'a XmlDoc) -> XmlFile<'a> {
        XmlFile { path: "res/values/strings.xml", src, doc: d, kind: XmlKind::Values }
    }

    #[test]
    fn well_formed() {
        let ok: &[&[u8]] = &[
            b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<a x=\"1\" y='2'>t &amp; &#10; &#x1F600;<b/><!-- c --><![CDATA[<x>]]></a>\n",
            b"<a xmlns:t=\"u\"><t:b t:c=\"1\"/></a>",
            b"\xEF\xBB\xBF<?xml version=\"1.0\"?><a/>",
            b"<!DOCTYPE a [<!ENTITY e \"x\">]><a>&e;</a>",
            b"<a><?pi x?>t</a>",
            b"<a xml:space=\"preserve\" b=\"&gt;\"/>",
        ];
        for s in ok {
            assert_eq!(doc(s).errors, 0, "{}", String::from_utf8_lossy(s));
        }
        let bad: &[&[u8]] = &[
            b"<a><b></a>",
            b"<a>",
            b"<!-- a -- b --><a/>",
            b"<!-- a ---><a/>",
            b"<a p:x=\"1\"/>",
            b"<p:a/>",
            b"<a x=\"1\" x=\"2\"/>",
            b"<a/>t",
            b"<a/><b/>",
            b"",
            b"<a>&nbsp;</a>",
            b"<a x=\"<\"/>",
            b"<a x=1/>",
            b"<a x=\"1\"y=\"2\"/>",
            b"<a>]]></a>",
            b"<a>\x01</a>",
            b" <?xml version=\"1.0\"?><a/>",
            b"<a>&#0;</a>",
            b"<1a/>",
            b"<a xmlns:p=\"\"/>",
            b"word<a/>",
        ];
        for s in bad {
            assert!(doc(s).errors > 0, "{}", String::from_utf8_lossy(s));
        }
        // Junk of non-word characters before the document is dropped by lint's retry, and
        // positions count without it.
        assert_eq!(doc(b"#<a/>").errors, 0);
        let s = b"#!\n<?xml version=\"1.0\"?>\n<a b=\"1\"/>";
        let d = doc(s);
        assert_eq!(d.errors, 0);
        assert_eq!(d.line_col(s, 3), (1, 1));
        assert_eq!(d.line_col(s, 26), (2, 2));
    }

    #[test]
    fn columns_count_utf16_and_skip_the_bom() {
        let s = "<a x=\"\u{1F600}\" y=\"1\"/>".as_bytes();
        let d = doc(s);
        let f = file(s, &d);
        let y = f.attrs(0)[1];
        assert_eq!(d.line_col(s, y.name_start), (1, 11));
        let s = b"\xEF\xBB\xBF<a b=\"1\"/>";
        let d = doc(s);
        assert_eq!(d.line_col(s, 3), (1, 1));
        assert_eq!(d.line_col(s, 6), (1, 4));
        let s = b"<a>\r\n<b/>\r<c/></a>";
        let d = doc(s);
        assert_eq!(d.line_of(5), 2);
        // Lines end at `\n` only, as in lint's `Location.create(file, contents, offset)` (the
        // DOM's own positions count a lone `\r` too, which greenlight does not reproduce).
        assert_eq!(d.line_of(10), 2);
        assert_eq!(d.line_col(s, 10), (2, 6));
    }

    #[test]
    fn decoding() {
        let mut buf = Vec::new();
        buf.extend_from_slice(&[0xFE, 0xFF]);
        for u in "<?xml version=\"1.0\" encoding=\"UTF-16\"?>\n<a>\u{e9}</a>".encode_utf16() {
            buf.extend_from_slice(&u.to_be_bytes());
        }
        let mut scratch = Vec::new();
        assert_eq!(decode_xml(&mut buf, &mut scratch), XmlEncoding::Utf16Be);
        assert_eq!(&buf[..3], &[0xEF, 0xBB, 0xBF]);
        assert!(buf.ends_with("<a>\u{e9}</a>".as_bytes()));
        let mut buf = b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?>\n<a>\xE9</a>".to_vec();
        assert_eq!(decode_xml(&mut buf, &mut scratch), XmlEncoding::Latin1);
        assert!(buf.ends_with("<a>\u{e9}</a>".as_bytes()));
        let mut buf = b"<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<a>\xC3\xA9</a>".to_vec();
        let before = buf.clone();
        assert_eq!(decode_xml(&mut buf, &mut scratch), XmlEncoding::Utf8);
        assert_eq!(buf, before);
        // UTF-16LE without a mark: zero bytes at odd places.
        let mut buf = Vec::new();
        for u in "<a>x</a>".encode_utf16() {
            buf.extend_from_slice(&u.to_le_bytes());
        }
        assert_eq!(decode_xml(&mut buf, &mut scratch), XmlEncoding::Utf16Le);
        assert_eq!(buf, b"<a>x</a>");
    }

    /// lint 9.6's HardcodedText messages quote these values as `Fish & Chips`, `a&#xA;b c d e`
    /// (a newline from the reference; the literal tab, `\r\n` and `\r` are spaces) and `😀<'`.
    #[test]
    fn attribute_values_as_lint() {
        let s = b"<a x=\"Fish &amp; Chips\" y=\"a&#10;b\tc\r\nd\re\" z=\"&#x1F600;&lt;&apos;\"/>";
        let d = doc(s);
        let f = file(s, &d);
        let v: Vec<Vec<u8>> = f.attrs(0).iter().map(|a| f.value(a).into_owned()).collect();
        assert_eq!(v, [b"Fish & Chips".to_vec(), b"a\nb c d e".to_vec(), "\u{1F600}<'".as_bytes().to_vec()]);
    }

    #[test]
    fn values_and_text() {
        let s = b"<a x=\"Fish &amp; Chips\" y=\"a\r\nb\tc\" z=\"plain\">A &amp; <![CDATA[<b>]]><!-- c --><b>B</b>&#x41;</a>";
        let d = doc(s);
        let f = file(s, &d);
        assert_eq!(&*f.value(&f.attrs(0)[0]), b"Fish & Chips");
        assert_eq!(&*f.value(&f.attrs(0)[1]), b"a b c");
        assert!(matches!(f.value(&f.attrs(0)[2]), Cow::Borrowed(_)));
        assert_eq!(&*f.text_content(0), b"A & <b>BA");
        let nodes: Vec<TextNode> = f.text_nodes(0).collect();
        assert_eq!(nodes.len(), 3);
        assert_eq!(&*f.node_value(&nodes[0]), b"A & ");
        assert!(nodes[1].cdata);
        assert_eq!(&*f.node_value(&nodes[1]), b"<b>");
        assert_eq!(&*f.node_value(&nodes[2]), b"A");
    }

    #[test]
    fn text_locations_as_lint() {
        // Verified with lint 9.6 (TypographyEllipsis, Typos): see the cases in the comments.
        let s = "<resources xmlns:tools=\"http://schemas.android.com/tools\">\n    <string name=\"a\">\n        Wait...</string>\n    <string name=\"c\">  <![CDATA[Wait...]]></string>\n    <string name=\"d\"><!-- c > x -->Wait...</string>\n    <string name=\"g\" tools:ignore='x>y'>Wait...</string>\n    <string name=\"h\"><b>x</b> Wait...</string>\n    <string name=\"k\">&#x1F600;teh</string>\n</resources>\n";
        let s = s.as_bytes();
        let d = doc(s);
        let f = file(s, &d);
        let strings: Vec<u32> = f.children(0).collect();
        let at = |e: u32| f.text_location(&f.text_nodes(e).last().unwrap());
        let p = at(strings[0]);
        assert_eq!((p.line, p.col), (3, 9));
        let p = at(strings[1]);
        assert_eq!((p.line, p.col), (4, 31));
        let p = at(strings[2]);
        assert_eq!((p.line, p.col), (5, 30));
        let p = at(strings[3]);
        assert_eq!((p.line, p.col), (6, 38));
        let p = at(strings[4]);
        assert_eq!((p.line, p.col), (7, 26));
        // `teh` after a character reference to an astral character: index 4 of the value.
        let n = f.text_nodes(strings[5]).next().unwrap();
        let p = f.text_location_at(&n, 4);
        assert_eq!((p.line, p.col), (8, 24));
    }

    #[test]
    fn element_locations_and_order() {
        let s = b"<a>\n  <b x=\"1\"><c/></b>\n  <d\n   y=\"2\"/>\n</a>";
        let d = doc(s);
        let f = file(s, &d);
        assert_eq!(f.element_location(1), d.elems[1].start);
        assert_eq!(f.element_location(3), d.elems[3].name_start);
        assert_eq!(f.element_location(0), d.elems[0].name_start);
        let s = b"<a xmlns:app=\"u\" app:id=\"1\" android:id=\"2\" id=\"3\"/>";
        let d = doc(s);
        let f = file(s, &d);
        let names: Vec<&[u8]> = f.attrs_lint_order(0).map(|a| f.attr_name(a)).collect();
        assert_eq!(names, vec![&b"android:id"[..], b"app:id", b"id", b"xmlns:app"]);
    }

    /// lint 9.6 `--check HardcodedText` on testdata/suppress.xml reports a3 a7 a8 a10 a14 only.
    #[test]
    fn suppression_as_lint() {
        let s = include_bytes!("testdata/suppress.xml");
        let d = doc(s);
        let f = XmlFile { path: "res/layout/main.xml", src: s, doc: &d, kind: XmlKind::Layout };
        let names = ["HardcodedText", "Internationalization"];
        let mut reported = Vec::new();
        for e in f.elems() {
            let Some(a) = f.android(e, b"text") else { continue };
            let mut cur = Some(e);
            let mut hit = false;
            while let Some(el) = cur {
                if let Some(ig) = f.tools_attr(el, b"ignore") {
                    hit |= names.iter().any(|n| suppress_list_matches(&f.value(ig), n));
                }
                if let Some(dir) = f.suppress_directive(el) {
                    hit |= names.iter().chain(["all"].iter()).any(|n| directive_names(dir, n));
                }
                cur = f.parent(el);
            }
            if !hit {
                reported.push(String::from_utf8_lossy(f.attr_value(a)).into_owned());
            }
        }
        assert_eq!(reported, ["a3", "a7", "a8", "a10", "a14"]);
    }

    #[test]
    fn namespaces_and_suppression() {
        let s = b"<resources xmlns:t=\"http://schemas.android.com/tools\">\n    <!--suppress HardcodedText -->\n    <dimen name=\"g\" t:ignore=\"ReferenceType\">x</dimen>\n</resources>";
        let d = doc(s);
        let f = file(s, &d);
        assert_eq!(d.errors, 0);
        let a = f.tools_attr(1, b"ignore").unwrap();
        assert_eq!(f.attr_value(a), b"ReferenceType");
        assert!(f.tools_attr(0, b"ignore").is_none());
        let dir = f.suppress_directive(1).unwrap();
        assert!(directive_names(dir, "HardcodedText"));
        assert!(directive_names(dir, "hardcodedtext"));
        assert!(!directive_names(dir, "Hardcoded"));
        assert!(directive_names(b"AndroidLintFoo -->", "Foo"));
        assert!(suppress_list_matches(b"ReferenceType", "referencetype"));
        assert!(suppress_list_matches(b"A, all", "B"));
        assert!(!suppress_list_matches(b" A", "A"));
        assert!(suppress_list_matches(b"B, A", "A"));
        assert!(suppress_list_matches(b"AndroidLintA", "A"));
    }
}

