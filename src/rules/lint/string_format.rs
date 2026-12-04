//! lint's `StringFormatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StringFormatDetector.kt`.
//! Issues:
//! - StringFormatCount: Formatting argument types incomplete or inconsistent (xml-cross)
//! - StringFormatMatches: String.format string doesn't match the XML format string (xml-cross here; see below)
//! - StringFormatInvalid: Invalid format string (xml-cross here; see below)
//! - PluralsCandidate: Potential Plurals (xml-local)
//! - StringFormatTrivial: not ported (see `UNPORTED`)
//!
//! What the detector does with resources, and what this file does:
//!
//! lint visits every `<string>` twice. In its first phase it looks at the strings of the default
//! configuration (`values/`), decides for each whether it is a format string, checks it against
//! the earlier definitions of the same name and remembers it by name; in the second phase it
//! checks each string of every other configuration against what the first phase remembered. Here
//! each `<string>` is classified where it is met (which is also where `PluralsCandidate` is
//! reported) and noted as a fact; `finish` replays the two phases over the facts of each module.
//!
//! Quirks kept, because lint has them:
//! - A default string is checked once on its own and once more with every other configuration
//!   that defines the same name, so a problem in it (an argument it skips, a conversion with a
//!   space for a flag) is reported once plus once per such configuration, identically.
//! - `checkArity` and `checkTypes` read the element's text as it is, while the classification
//!   reads it with the quotes stripped.
//! - A type conflict is reported at the conversion itself only if the element's text is found
//!   verbatim in the file from the element's start (so not when it has entities, CDATA or markup
//!   in it); otherwise at the element.
//!
//! The halves of `StringFormatMatches` and `StringFormatInvalid` that look at calls
//! (`getString(R.string.x, …)`, `String.format(…)`, `stringResource(…)`: wrong argument count,
//! wrong argument type, a string that is not a format string passed with arguments) are not
//! reported: they need the call resolved (a `getString` of `Context`, `Resources` or `Fragment`,
//! which `format`) and the types of the arguments. Nor are the reports lint makes about the
//! resource items of a name only when a call uses it and its default definition was not seen as a
//! format string.
//!
//! The detector asks whether each of its issues is enabled (the two-phase cross-check runs if any
//! of Count, Invalid, Matches is; a conversion reported as invalid is left out of the type check
//! only if Invalid is on). lintel's checks cannot ask; this file behaves as lint does with its
//! defaults, all three on.

use crate::rules::prelude::*;
use std::borrow::Cow;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub const IMPLEMENTED: bool = true;

pub static STRING_FORMAT_COUNT: RuleMeta = RuleMeta {
    id: "StringFormatCount",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static STRING_FORMAT_MATCHES: RuleMeta = RuleMeta {
    id: "StringFormatMatches",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static STRING_FORMAT_INVALID: RuleMeta = RuleMeta {
    id: "StringFormatInvalid",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PLURALS_CANDIDATE: RuleMeta = RuleMeta {
    id: "PluralsCandidate",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&STRING_FORMAT_COUNT, &STRING_FORMAT_MATCHES, &STRING_FORMAT_INVALID, &PLURALS_CANDIDATE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "StringFormatTrivial",
    "reported only at String.format calls: needs the resolved overload of `format`, the format argument's constant value and the arguments' types",
)];

/// A `<string>` that is a format string or plain text (not one lint ignores): `a` its name, `b`
/// its text content if it is a format string; `n` the flags below. Noted at the element.
const STRING: u16 = 1;
/// A conversion of a format string whose text is verbatim in the file: where it is. They follow
/// their `STRING` fact in the file, one per numbered conversion, in order.
const SPEC: u16 = 2;

const FORMATTED: u64 = 1;
/// In the default configuration (`values/`).
const DEFAULT: u64 = 2;
/// `SPEC` facts were noted for it.
const REFINED: u64 = 4;
/// Its name has a `%` in it. lint puts a plain string in its lists under its name, and reads the
/// name as it reads a format string; only such a name (not one aapt accepts) has anything to read.
const NAME_PERCENT: u64 = 8;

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
        &["string"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let raw = f.content(e);
        if raw.is_empty() {
            return;
        }
        let el = f.elem(e);
        let name = f.attr_str(e, b"name").unwrap_or(b"");
        let flags = if f.folder() == "values" { DEFAULT } else { 0 } | if name.contains(&b'%') { NAME_PERCENT } else { 0 };
        if !raw.iter().any(|&b| b == b'%' || b == b'&' || b == b'<') {
            // The text is the raw content and has no `%` in it: plain text, unless it is a
            // reference, which lint ignores.
            if !is_reference_unquoted(raw) {
                out.fact(STRING, e, el.start, name, b"", b"", flags);
            }
            return;
        }
        let text = text_content(f, e);
        if text.is_empty() {
            return;
        }
        let kind = {
            let stripped = strip_quotes(&text);
            classify(f, e, &stripped, out)
        };
        match kind {
            Kind::Ignore => {}
            Kind::NotFormatted => out.fact(STRING, e, el.start, name, b"", b"", flags),
            Kind::Formatted => {
                // lint's `refineLocation`: the first place from the element's start where the
                // file has the text content verbatim, if that is within the element.
                let from = el.start as usize;
                let last = (el.close_end as usize).min(f.src.len().saturating_sub(text.len()));
                let at = (from..=last).find(|&i| f.src[i..].starts_with(&text));
                out.fact(STRING, e, el.start, name, &text, b"", flags | FORMATTED | if at.is_some() { REFINED } else { 0 });
                if let Some(at) = at {
                    for (k, (_, spec)) in Args::new(&text).enumerate() {
                        out.fact(SPEC, e, (at + spec.start) as u32, b"", b"", b"", ((el.start as u64) << 32) | k as u64);
                    }
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(STRING);
        if !facts.iter().any(|f| f.n & (FORMATTED | NAME_PERCENT) != 0) {
            // Plain text everywhere: nothing to compare.
            return;
        }
        // Per module and name, the default configuration's latest format string and latest plain
        // string (lint's `mFormatStrings` and `mNotFormatStrings`), as indices into `facts`.
        let mut defaults: HashMap<(u32, &[u8]), (u32, u32), BuildHasherDefault<Fnv>> = HashMap::default();
        // Phase 1: the default configuration, each string against the ones before it.
        for (i, fact) in facts.iter().enumerate() {
            if fact.n & DEFAULT == 0 {
                continue;
            }
            let slot = defaults.entry((p.module(fact.file), p.s(fact.a))).or_insert((NONE, NONE));
            let before = *slot;
            if fact.n & FORMATTED != 0 {
                slot.0 = i as u32;
            } else {
                slot.1 = i as u32;
            }
            check(p, out, facts, before, i);
        }
        // Phase 2: every other configuration, each string against the default ones.
        for (i, fact) in facts.iter().enumerate() {
            if fact.n & DEFAULT != 0 {
                continue;
            }
            let before = defaults.get(&(p.module(fact.file), p.s(fact.a))).copied().unwrap_or((NONE, NONE));
            check(p, out, facts, before, i);
        }
    }
}

const NONE: u32 = u32::MAX;

/// The highest argument number for which the unused arguments are listed (`%1000000$s` would
/// list a million).
const MAX_ARGUMENTS: u64 = 1 << 16;

/// FNV-1a, for the map of names in `finish`.
struct Fnv(u64);

impl Default for Fnv {
    fn default() -> Fnv {
        Fnv(0xcbf29ce484222325)
    }
}

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
}

// --- the text of an element ---------------------------------------------------------------------

/// An element's text as the DOM's `getTextContent` gives it: the text and CDATA of the element and
/// of the elements in it, entities decoded, line ends normalized; comments and processing
/// instructions left out. Borrowed when that is the raw content.
pub(super) fn text_content<'a>(f: &XmlFile<'a>, e: u32) -> Cow<'a, [u8]> {
    let raw = f.content(e);
    if !raw.iter().any(|&b| b == b'<' || b == b'&' || b == b'\r') {
        return Cow::Borrowed(raw);
    }
    let mut out = Vec::with_capacity(raw.len());
    let n = raw.len();
    let mut i = 0;
    while i < n {
        if raw[i] != b'<' {
            let end = raw[i..].iter().position(|&b| b == b'<').map_or(n, |d| i + d);
            decode_text(&raw[i..end], &mut out);
            i = end;
        } else if raw[i..].starts_with(b"<!--") {
            i = find(raw, i + 4, b"-->").map_or(n, |x| x + 3);
        } else if raw[i..].starts_with(b"<![CDATA[") {
            let end = find(raw, i + 9, b"]]>").unwrap_or(n);
            normalize_line_ends(&raw[i + 9..end], &mut out);
            i = (end + 3).min(n);
        } else if raw[i..].starts_with(b"<?") {
            i = find(raw, i + 2, b"?>").map_or(n, |x| x + 2);
        } else {
            i = tag_end(raw, i);
        }
    }
    Cow::Owned(out)
}

/// The offset just past the tag that starts at `i` (a `>` inside a quoted attribute value does
/// not end it).
pub(super) fn tag_end(raw: &[u8], mut i: usize) -> usize {
    let n = raw.len();
    let mut quote = 0u8;
    while i < n {
        let b = raw[i];
        if quote != 0 {
            if b == quote {
                quote = 0;
            }
        } else if b == b'"' || b == b'\'' {
            quote = b;
        } else if b == b'>' {
            return i + 1;
        }
        i += 1;
    }
    n
}

pub(super) fn find(s: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    if from > s.len() {
        return None;
    }
    s[from..].windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

/// Text between tags as the parser hands it over: the predefined entities and character
/// references decoded, `\r\n` and `\r` turned into `\n`.
pub(super) fn decode_text(raw: &[u8], out: &mut Vec<u8>) {
    let n = raw.len();
    let mut i = 0;
    while i < n {
        let b = raw[i];
        if b == b'&' {
            if let Some(len) = raw[i + 1..n.min(i + 12)].iter().position(|&c| c == b';') {
                let name = &raw[i + 1..i + 1 + len];
                let ch = match name {
                    b"lt" => Some('<'),
                    b"gt" => Some('>'),
                    b"amp" => Some('&'),
                    b"quot" => Some('"'),
                    b"apos" => Some('\''),
                    [b'#', b'x', hex @ ..] => std::str::from_utf8(hex).ok().and_then(|h| u32::from_str_radix(h, 16).ok()).and_then(char::from_u32),
                    [b'#', dec @ ..] => std::str::from_utf8(dec).ok().and_then(|d| d.parse::<u32>().ok()).and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = ch {
                    let mut buf = [0u8; 4];
                    out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    i += len + 2;
                    continue;
                }
            }
            out.push(b);
            i += 1;
        } else if b == b'\r' {
            out.push(b'\n');
            i += if i + 1 < n && raw[i + 1] == b'\n' { 2 } else { 1 };
        } else {
            out.push(b);
            i += 1;
        }
    }
}

pub(super) fn normalize_line_ends(raw: &[u8], out: &mut Vec<u8>) {
    let n = raw.len();
    let mut i = 0;
    while i < n {
        if raw[i] == b'\r' {
            out.push(b'\n');
            i += if i + 1 < n && raw[i + 1] == b'\n' { 2 } else { 1 };
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
}

/// lint's `stripQuotes`: the text without its unescaped double quotes, and without the
/// apostrophes that are not inside a double-quoted block. A backslash and the character after it
/// are kept.
pub(super) fn strip_quotes(s: &[u8]) -> Cow<'_, [u8]> {
    if !s.iter().any(|&b| b == b'"' || b == b'\'') {
        return Cow::Borrowed(s);
    }
    let mut out = Vec::with_capacity(s.len());
    let mut escaped = false;
    let mut quoted = false;
    for &b in s {
        if escaped {
            out.push(b);
            escaped = false;
        } else {
            escaped = b == b'\\';
            match b {
                b'"' => quoted = !quoted,
                b'\'' => {
                    if quoted {
                        out.push(b)
                    }
                }
                _ => out.push(b),
            }
        }
    }
    Cow::Owned(out)
}

/// The character at a byte offset and its length in bytes (U+FFFD, one byte, where the bytes are
/// not UTF-8).
pub(super) fn char_at(s: &[u8], i: usize) -> (char, usize) {
    let b = s[i];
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
        1
    };
    match s.get(i..i + len).and_then(|x| std::str::from_utf8(x).ok()).and_then(|x| x.chars().next()) {
        Some(c) => (c, len),
        None => ('\u{FFFD}', 1),
    }
}

/// Java's `Character.isWhitespace`.
pub(super) fn java_whitespace(c: char) -> bool {
    matches!(c, '\t'..='\r' | '\u{1C}'..='\u{20}' | '\u{1680}' | '\u{2000}'..='\u{2006}' | '\u{2008}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{205F}' | '\u{3000}')
}

/// Kotlin's `Char.isWhitespace`: Java's, and the no-break spaces Java leaves out.
pub(super) fn kotlin_whitespace(c: char) -> bool {
    java_whitespace(c) || matches!(c, '\u{A0}' | '\u{2007}' | '\u{202F}')
}

/// Java's `Character.isLetter(char)`: a character of one of the letter categories. Rust's
/// standard library knows the Alphabetic property, which also has the letter numbers (Ⅷ; they
/// are numeric, so told apart) and a few marks and symbols (Indic vowel signs, circled letters),
/// which are taken for letters here. A character outside the basic plane is two `char`s to Java,
/// neither a letter.
fn java_letter(c: char) -> bool {
    c.is_ascii_alphabetic() || (!c.is_ascii() && (c as u32) < 0x10000 && c.is_alphabetic() && !c.is_numeric())
}

/// lint's `isReference` applied to `stripQuotes(text)`, without building the stripped text: is
/// the first character that survives the stripping and is not whitespace an `@` or a `?`.
fn is_reference_unquoted(s: &[u8]) -> bool {
    let mut quoted = false;
    let mut i = 0;
    while i < s.len() {
        let (c, len) = char_at(s, i);
        match c {
            '"' => quoted = !quoted,
            '\'' if !quoted => {}
            _ if kotlin_whitespace(c) => {}
            _ => return c == '@' || c == '?',
        }
        i += len;
    }
    false
}

fn is_reference(s: &[u8]) -> bool {
    let mut i = 0;
    while i < s.len() {
        let (c, len) = char_at(s, i);
        if !kotlin_whitespace(c) {
            return c == '@' || c == '?';
        }
        i += len;
    }
    false
}

// --- format strings -----------------------------------------------------------------------------

/// One match of lint's `FORMAT` pattern,
/// `%(\d+\$)?([-+#, 0(<]*)?(\d+)?(\.\d+)?([tT])?([a-zA-Z%])`.
#[derive(Clone, Copy)]
pub(super) struct Spec {
    pub start: usize,
    pub end: usize,
    /// Group 1, the argument index, without its `$`.
    pub index: Option<u64>,
    /// Group 5: a date/time prefix.
    pub datetime: bool,
    /// Group 6: the conversion.
    pub conv: u8,
}

#[inline]
fn is_conversion(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'%'
}

/// The pattern matched at a `%`. Every part but the conversion is optional, and no part can take
/// a character another could, except the digits before a `$`: so one pass decides.
fn match_at(s: &[u8], at: usize) -> Option<Spec> {
    let n = s.len();
    let mut i = at + 1;
    let mut index = None;
    let mut j = i;
    while j < n && s[j].is_ascii_digit() {
        j += 1;
    }
    if j > i && j < n && s[j] == b'$' {
        index = Some(s[i..j].iter().fold(0u64, |v, &d| v.saturating_mul(10).saturating_add((d - b'0') as u64)));
        i = j + 1;
    }
    while i < n && matches!(s[i], b'-' | b'+' | b'#' | b',' | b' ' | b'0' | b'(' | b'<') {
        i += 1;
    }
    while i < n && s[i].is_ascii_digit() {
        i += 1;
    }
    if i + 1 < n && s[i] == b'.' && s[i + 1].is_ascii_digit() {
        i += 2;
        while i < n && s[i].is_ascii_digit() {
            i += 1;
        }
    }
    if i >= n {
        return None;
    }
    let c = s[i];
    if (c == b't' || c == b'T') && i + 1 < n && is_conversion(s[i + 1]) {
        return Some(Spec { start: at, end: i + 2, index, datetime: true, conv: s[i + 1] });
    }
    if is_conversion(c) {
        return Some(Spec { start: at, end: i + 1, index, datetime: false, conv: c });
    }
    None
}

/// `FORMAT.matcher(s).find(from)`: the first match at or after `from`.
pub(super) fn find_format(s: &[u8], from: usize) -> Option<Spec> {
    let mut i = from;
    while i < s.len() {
        if s[i] == b'%' {
            if let Some(m) = match_at(s, i) {
                return Some(m);
            }
        }
        i += 1;
    }
    None
}

/// lint's `getFormatArgumentSequenceWithIndex`: the conversions of a format string that take an
/// argument (not `%%`, not `%n`, not one after a backslash), each with the number of its argument.
pub(super) struct Args<'a> {
    s: &'a [u8],
    index: usize,
    next_number: u64,
}

impl<'a> Args<'a> {
    pub(super) fn new(s: &'a [u8]) -> Args<'a> {
        Args { s, index: 0, next_number: 1 }
    }
}

impl Iterator for Args<'_> {
    type Item = (u64, Spec);
    fn next(&mut self) -> Option<(u64, Spec)> {
        loop {
            let m = find_format(self.s, self.index)?;
            if m.conv == b'%' || m.conv == b'n' {
                self.index = m.end;
            } else if m.start >= 1 && self.s[m.start - 1] == b'\\' {
                self.index = m.start + 1;
            } else {
                self.index = m.end;
                let number = match m.index {
                    None => {
                        self.next_number += 1;
                        self.next_number - 1
                    }
                    Some(v) => {
                        self.next_number = v.saturating_add(1);
                        v
                    }
                };
                return Some((number, m));
            }
        }
    }
}

const CLASS_UNKNOWN: u8 = 0;
const CLASS_INTEGER: u8 = 3;

fn conversion_class(conv: u8) -> u8 {
    match conv {
        b't' | b'T' => 9,
        b's' | b'S' => 1,
        b'c' | b'C' => 2,
        b'd' | b'o' | b'x' | b'X' => CLASS_INTEGER,
        b'f' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => 4,
        b'b' | b'B' => 5,
        b'h' | b'H' => 6,
        b'%' => 7,
        b'n' => 8,
        _ => CLASS_UNKNOWN,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Formatted,
    NotFormatted,
    Ignore,
}

/// lint's `checkTextNode`: what kind of string this is, reporting `PluralsCandidate` on the way
/// (which lint does as soon as it meets the conversion, whatever the string turns out to be).
fn classify(f: &XmlFile, e: u32, text: &[u8], out: &mut Sink) -> Kind {
    let mut found = false;
    let mut found_plural = false;
    let m = text.len();
    let mut j = 0;
    while j < m {
        let c = text[j];
        if c == b'\\' {
            j += 1;
        }
        if c == b'%' {
            if let Some(v) = f.attr_str(e, b"formatted") {
                if !v.is_empty() && !v.eq_ignore_ascii_case(b"true") {
                    return Kind::NotFormatted;
                }
            }
            // The next match from here on, which need not be at this `%`.
            let Some(spec) = find_format(text, j) else { return Kind::NotFormatted };
            let class = conversion_class(spec.conv);
            if class == CLASS_UNKNOWN || spec.datetime {
                return Kind::Ignore;
            }
            if class == CLASS_INTEGER && !found_plural {
                // Whitespace, then a letter: text follows the number.
                let mut k = spec.end;
                while k < m {
                    let (nc, len) = char_at(text, k);
                    if !java_whitespace(nc) {
                        if java_letter(nc) {
                            found_plural = potential_plural(f, e, text, k, out);
                        }
                        break;
                    }
                    k += len;
                }
            }
            found = true;
            j += 1;
        }
        j += 1;
    }
    if found {
        Kind::Formatted
    } else if !is_reference(text) {
        Kind::NotFormatted
    } else {
        Kind::Ignore
    }
}

/// lint's `checkPotentialPlural`: the word after an integer conversion, unless it looks like a
/// unit (one or two letters, a capital after the first letter, no vowel, `min`).
fn potential_plural(f: &XmlFile, e: u32, text: &[u8], begin: usize, out: &mut Sink) -> bool {
    let mut end = begin;
    let mut letters = 0;
    let mut has_vowel = false;
    let mut unit = false;
    while end < text.len() {
        let (c, len) = char_at(text, end);
        if !java_letter(c) {
            break;
        }
        if letters > 0 && c.is_uppercase() {
            unit = true;
        }
        if matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y') {
            has_vowel = true;
        }
        letters += 1;
        end += len;
    }
    let word = &text[begin..end];
    if letters <= 2 || unit || !has_vowel || word == b"min" {
        return false;
    }
    // The heuristic is for English only.
    if !is_english(f) {
        return false;
    }
    out.report_elem(
        &PLURALS_CANDIDATE,
        f,
        e,
        format!("Formatting %d followed by words (\"{}\"): This should probably be a plural rather than a string", String::from_utf8_lossy(word)),
    );
    true
}

/// lint's `getLocale(context)`: the language of the folder's locale qualifier, else of the root
/// element's `tools:locale`; `None` when neither says.
pub(super) fn locale<'a>(f: &XmlFile<'a>) -> Option<&'a str> {
    let (_, config) = split_folder(f.folder());
    if let Some(l) = locale_of(config) {
        return Some(l);
    }
    let v = std::str::from_utf8(f.attr_str(f.root()?, b"tools:locale")?).ok()?;
    if !v.contains('-') {
        // A language alone (`LocaleQualifier.getQualifier`): two or three letters in either
        // case, but not `car`, or a `b+…` tag.
        let language = (v.len() == 2 || v.len() == 3) && v.bytes().all(|b| b.is_ascii_alphabetic()) && v != "car";
        return if language || v.starts_with("b+") { Some(v) } else { None };
    }
    // A folder configuration (`en-rGB`, `b+sr+Latn`); anything that is not one (`de-DE`) says
    // nothing, and lint goes on as if there were no `tools:locale`.
    locale_of(v).filter(|l| l.len() == v.len() && (v.starts_with("b+") || v.contains("-r")))
}

fn is_english(f: &XmlFile) -> bool {
    match locale(f) {
        Some(l) => language_of(l).eq_ignore_ascii_case("en"),
        // The base folder is taken to be English.
        None => true,
    }
}

// --- the cross-check ----------------------------------------------------------------------------

fn suppressed(p: &Project, at: &Fact, issue: &RuleMeta) -> bool {
    let ignore = p.s(at.ignore);
    !ignore.is_empty() && ignore.split(|&b| b == b',').any(|id| id == issue.id.as_bytes() || id.eq_ignore_ascii_case(b"all"))
}

/// `values/strings.xml` of a path: lint's `getFileNameWithParent`.
fn name_with_parent(path: &str) -> &str {
    let mut slashes = path.rmatch_indices('/');
    slashes.next();
    match slashes.next() {
        Some((i, _)) => &path[i + 1..],
        None => path,
    }
}

/// lint's `checkArityAndTypes` for one string: `before` is what the default configuration has
/// under its name (a format string, a plain string, as fact indices), `cur` the string itself.
fn check(p: &Project, out: &mut ProjectSink, facts: &[Fact], before: (u32, u32), cur: usize) {
    let fact = &facts[cur];
    let name = p.s(fact.a);
    if fact.n & (FORMATTED | NAME_PERCENT) == 0 && before.0 == NONE {
        // Only plain strings: each stands in the list as its own name, which has no conversions.
        return;
    }
    // The list lint builds: the default format string, the default plain string (as its name),
    // then this one.
    let mut list: [(&Fact, &[u8]); 3] = [(fact, name); 3];
    let mut len = 0;
    if before.0 != NONE {
        let d = &facts[before.0 as usize];
        list[len] = (d, p.s(d.b));
        len += 1;
    }
    if before.1 != NONE {
        list[len] = (&facts[before.1 as usize], name);
        len += 1;
    }
    list[len] = (fact, if fact.n & FORMATTED != 0 { p.s(fact.b) } else { name });
    len += 1;
    let list = &list[..len];
    check_arity(p, out, name, list);
    check_types(p, out, name, list);
}

/// lint's `checkArity`: the strings of one name take the same number of arguments, and each uses
/// all of its own.
fn check_arity(p: &Project, out: &mut ProjectSink, name: &[u8], list: &[(&Fact, &[u8])]) {
    let mut prev: Option<u64> = None;
    let mut seen: Vec<u64> = Vec::new();
    for &(at, text) in list {
        seen.clear();
        seen.extend(Args::new(text).map(|(number, _)| number));
        let count = seen.iter().copied().max().unwrap_or(0);
        if let Some(prev) = prev {
            if prev != count {
                if suppressed(p, at, &STRING_FORMAT_COUNT) || suppressed(p, list[0].0, &STRING_FORMAT_COUNT) {
                    return;
                }
                out.report(
                    &STRING_FORMAT_COUNT,
                    at,
                    format!(
                        "Inconsistent number of arguments in formatting string `{}`; found both {count} here and {prev} in {}",
                        String::from_utf8_lossy(name),
                        name_with_parent(p.path(list[0].0.file))
                    ),
                );
                break;
            }
        }
        // The count is the highest number used, so only a number below it can be missing. (lint
        // builds the set of every number below the count; past what it has memory for, it
        // reports nothing, and neither is there a message to write here.)
        if count <= MAX_ARGUMENTS && ((seen.len() as u64) < count || (1..count).any(|i| !seen.contains(&i))) {
            if suppressed(p, at, &STRING_FORMAT_COUNT) {
                return;
            }
            seen.sort_unstable();
            seen.dedup();
            // The numbers below the count that are not used, as Java prints a list.
            let mut missing = String::from("[");
            let mut used = seen.iter().copied().peekable();
            for i in 1..count {
                while used.peek().is_some_and(|&u| u < i) {
                    used.next();
                }
                if used.peek() != Some(&i) {
                    if missing.len() > 1 {
                        missing.push_str(", ");
                    }
                    missing.push_str(&i.to_string());
                }
            }
            missing.push(']');
            out.report(&STRING_FORMAT_COUNT, at, format!("Formatting string '`{}`' is not referencing numbered arguments {missing}", String::from_utf8_lossy(name)));
        }
        prev = Some(count);
    }
}

/// lint's `checkTypes`: no conversion has a space for a flag where only a number may (a forgotten
/// conversion character), and an argument has the same kind of conversion in every string.
fn check_types(p: &Project, out: &mut ProjectSink, name: &[u8], list: &[(&Fact, &[u8])]) {
    // Per argument number: its conversion where first met, and the string that was in.
    let mut types: Vec<(u64, u8, &Fact)> = Vec::new();
    for &(at, text) in list {
        for (k, (number, spec)) in Args::new(text).enumerate() {
            let s = &text[spec.start..spec.end];
            if s.len() > 2 && s[s.len() - 2] == b' ' && !matches!(s[s.len() - 1], b'd' | b'o' | b'x' | b'X') {
                if suppressed(p, at, &STRING_FORMAT_INVALID) {
                    return;
                }
                out.report(
                    &STRING_FORMAT_INVALID,
                    at,
                    format!("Incorrect formatting string `{}`; missing conversion character in '`{}`'?", String::from_utf8_lossy(name), String::from_utf8_lossy(s)),
                );
                continue;
            }
            match types.iter().find(|t| t.0 == number) {
                None => types.push((number, spec.conv, at)),
                Some(&(_, current, first)) => {
                    let (c1, c2) = (conversion_class(current), conversion_class(spec.conv));
                    if current != spec.conv && c1 != c2 && c1 != CLASS_UNKNOWN && c2 != CLASS_UNKNOWN {
                        if suppressed(p, at, &STRING_FORMAT_MATCHES) {
                            return;
                        }
                        // At the conversion, where lint could find the text in the file.
                        let place = if at.n & REFINED != 0 { spec_fact(p, at, k).unwrap_or(at) } else { at };
                        out.report(
                            &STRING_FORMAT_MATCHES,
                            place,
                            format!(
                                "Inconsistent formatting types for argument #{number} in format string `{}` ('{}'): Found both '`{}`' here and '`{}`' in {}",
                                String::from_utf8_lossy(name),
                                String::from_utf8_lossy(s),
                                spec.conv as char,
                                current as char,
                                name_with_parent(p.path(first.file))
                            ),
                        );
                        break;
                    }
                }
            }
        }
    }
}

/// The fact noted at the `k`th conversion of a format string.
fn spec_fact<'p>(p: &'p Project, string: &Fact, k: usize) -> Option<&'p Fact> {
    let specs = p.own(SPEC);
    let first = specs.partition_point(|s| (s.file, s.off) <= (string.file, string.off));
    specs.get(first + k).filter(|s| s.file == string.file && s.n == ((string.off as u64) << 32) | k as u64)
}
