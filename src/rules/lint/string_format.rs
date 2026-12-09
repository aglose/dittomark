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
//! When any of Count, Invalid, Matches is enabled (`crossCheckResources`), lint visits every
//! `<string>` twice. In its first phase it looks at the strings of the default configuration
//! (`values/`), decides for each whether it is a format string, checks it against the earlier
//! definitions of the same name and remembers it by name; in the second phase it checks each
//! string of every other configuration against what the first phase remembered. A folder whose
//! name is not a valid configuration (`values-en-foo`) is in neither phase, so its strings are
//! not even classified. Here each `<string>` is classified where it is met (which is also where
//! `PluralsCandidate` is reported) and noted as a fact; `finish` replays the two phases over the
//! facts of each module, in lint's visiting order. With none of the three enabled, every string
//! of every folder is classified once, for `PluralsCandidate` alone.
//!
//! Quirks kept, because lint has them:
//! - A default string is checked once on its own and once more with every other configuration
//!   that defines the same name, so a problem in it (an argument it skips, a conversion with a
//!   space for a flag) is reported once plus once per such configuration, identically.
//! - `checkArity` and `checkTypes` read the element's text as it is, while the classification
//!   reads it with the quotes stripped. A plain string stands in their lists as its name.
//! - A type conflict is reported at the conversion itself only if the string's text (or name,
//!   for a plain string) is found verbatim in the file from the element's start (so not when it
//!   has entities, CDATA or markup in it); otherwise at the element.
//! - Before reporting, lint asks `driver.isSuppressed(null, issue, element)` of the strings
//!   involved, which reads `tools:ignore` (any id form lint accepts, categories included) on the
//!   element and around it but not `<!--suppress -->` comments, and stops checking the name if
//!   one is suppressed. The report itself is then suppressed by a comment only when it is in the
//!   file being visited (lint's local suppression asks the visited document), and not at all
//!   when it is at a conversion (that location has no element).
//! - What is checked depends on which issues are enabled: the arity only with Count; a
//!   conversion with a space for a flag is reported (and left out of the type check) only with
//!   Invalid; types only with Matches.
//!
//! The halves of `StringFormatMatches` and `StringFormatInvalid` that look at calls
//! (`getString(R.string.x, …)`, `String.format(…)`, `stringResource(…)`: wrong argument count,
//! wrong argument type, a string that is not a format string passed with arguments) are not
//! reported: they need the call resolved (a `getString` of `Context`, `Resources` or `Fragment`,
//! which `format`) and the types of the arguments. Nor are the reports lint makes about the
//! resource items of a name only when a call uses it and its default definition was not seen as a
//! format string.

use super::locale_folder::{folder_config, locale_qualifier, qualifier_config};
use crate::java;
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

pub static STRING_FORMAT_TRIVIAL: RuleMeta = RuleMeta {
    id: "StringFormatTrivial",
    origin: Origin::Lint,
    set: "Performance",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &STRING_FORMAT_COUNT,
    &STRING_FORMAT_MATCHES,
    &STRING_FORMAT_INVALID,
    &PLURALS_CANDIDATE,
    &STRING_FORMAT_TRIVIAL,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `<string>` that is a format string or plain text (not one lint ignores): `a` its name, `b`
/// its text content if it is a format string; `n` the flags below. Noted at the element.
const STRING: u16 = 1;
/// A conversion of the text a string stands for in lint's lists (its text content, or its name
/// for a plain string), where that text is verbatim in the file: where it is. They follow their
/// `STRING` fact in the file, one per numbered conversion, in order.
const SPEC: u16 = 2;

const FORMATTED: u64 = 1;
/// In the default configuration (`values/`).
const DEFAULT: u64 = 2;
/// `SPEC` facts were noted for it.
const REFINED: u64 = 4;
/// Its name has a `%` in it. lint puts a plain string in its lists under its name, and reads the
/// name as it reads a format string; only such a name (not one aapt accepts) has anything to read.
const NAME_PERCENT: u64 = 8;
/// Its listed text numbers an argument past `Int.MAX_VALUE` (`%99999999999$s`): lint's
/// `toInt()` throws while checking it, which ends the detector's visit of the rest of the file
/// (lint reports a `LintError` there instead).
const CRASH: u64 = 16;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut super::types::Typed, call: u32, out: &mut Sink) {
        if !out.is_enabled(&STRING_FORMAT_TRIVIAL) || cx.is_test_source() {
            return;
        }
        check_trivial_call(cx, call, out);
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let cross = out.is_enabled(&STRING_FORMAT_COUNT) || out.is_enabled(&STRING_FORMAT_INVALID) || out.is_enabled(&STRING_FORMAT_MATCHES);
        if !cross && !out.is_enabled(&PLURALS_CANDIDATE) {
            return;
        }
        // `context.getFolderConfiguration()`: with the cross-check on, a string is looked at only
        // in a folder whose configuration is valid, in the phase its being default says.
        let default = if cross {
            match folder_config(f.folder()) {
                None => return,
                Some(c) => c.locale.is_none() && !c.others,
            }
        } else {
            false
        };
        for e in f.elems() {
            if f.name(e) == b"string" && string(f, e, cross, default, out) {
                break;
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let on = Enabled {
            count: out.is_enabled(&STRING_FORMAT_COUNT),
            invalid: out.is_enabled(&STRING_FORMAT_INVALID),
            types: out.is_enabled(&STRING_FORMAT_MATCHES),
        };
        if !(on.count || on.invalid || on.types) {
            return;
        }
        let all = p.own(STRING);
        if !all.iter().any(|f| f.n & (FORMATTED | NAME_PERCENT) != 0) {
            // Plain text everywhere: nothing to compare.
            return;
        }
        // In the order lint visits the files: which default definition of a name is the latest
        // depends on it.
        let facts = p.own_lint_order(STRING);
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
            // Remembered after it is checked: not at all if lint threw while checking it.
            if fact.n & CRASH == 0 {
                if fact.n & FORMATTED != 0 {
                    slot.0 = i as u32;
                } else {
                    slot.1 = i as u32;
                }
            }
            check(p, out, on, &facts, before, i);
        }
        // Phase 2: every other configuration, each string against the default ones.
        for (i, fact) in facts.iter().enumerate() {
            if fact.n & DEFAULT != 0 {
                continue;
            }
            let before = defaults.get(&(p.module(fact.file), p.s(fact.a))).copied().unwrap_or((NONE, NONE));
            check(p, out, on, &facts, before, i);
        }
    }
}

/// Which of the cross-checked issues are enabled.
#[derive(Clone, Copy)]
struct Enabled {
    count: bool,
    invalid: bool,
    types: bool,
}

/// lint's `visitElement` for one `<string>`; true if it ends the visit of the file (`CRASH`).
fn string(f: &XmlFile, e: u32, cross: bool, default: bool, out: &mut Sink) -> bool {
    let raw = f.content(e);
    if raw.is_empty() {
        return false;
    }
    let el = f.elem(e);
    let (kind, text) = if !raw.iter().any(|&b| b == b'%' || b == b'&' || b == b'<') {
        // The text is the raw content and has no `%` in it: plain text, unless it is a
        // reference, which lint ignores. (Its text is not needed: it stands as its name.)
        if !cross || is_reference_unquoted(raw) {
            return false;
        }
        (Kind::NotFormatted, Cow::Borrowed(&b""[..]))
    } else {
        let text = f.text_content(e);
        if text.is_empty() {
            return false;
        }
        (classify(f, e, &strip_quotes(&text), out), text)
    };
    if !cross || kind == Kind::Ignore {
        return false;
    }
    let name = f.value_of(e, b"name").unwrap_or(Cow::Borrowed(b""));
    let mut flags = if default { DEFAULT } else { 0 } | if name.contains(&b'%') { NAME_PERCENT } else { 0 };
    let formatted = kind == Kind::Formatted;
    if formatted {
        flags |= FORMATTED;
    }
    // What the string stands for in lint's lists: its text, or for a plain string its name.
    let listed: &[u8] = if formatted { &text } else { &name };
    // lint's `refineLocation`: the first place from the element's start where the file has that
    // text verbatim, if that is within the element. Only needed where it has conversions.
    let at = if listed.contains(&b'%') {
        let from = el.start as usize;
        let last = (el.close_end as usize).min(f.src.len().saturating_sub(listed.len()));
        (from..=last).find(|&i| f.src[i..].starts_with(listed))
    } else {
        None
    };
    if at.is_some() {
        flags |= REFINED;
    }
    let crash = listed.contains(&b'$') && Args::new(listed).any(|(_, spec)| spec.index.is_some_and(|v| v > i32::MAX as u64));
    if crash {
        flags |= CRASH;
    }
    out.fact(STRING, e, el.start, &name, if formatted { &text } else { b"" }, b"", flags);
    if let Some(at) = at {
        for (k, (_, spec)) in Args::new(listed).enumerate() {
            out.fact(SPEC, e, (at + spec.start) as u32, b"", b"", b"", ((el.start as u64) << 32) | k as u64);
        }
    }
    crash
}

const NONE: u32 = u32::MAX;

/// The highest argument number for which the unused arguments are listed. lint lists them all
/// (measured: `%70000$s` gives a message of 480 kB) until its heap runs out (it then reports a
/// `LintError` and stops visiting the file), which depends on the heap it was given; past a
/// million this reports nothing instead.
const MAX_ARGUMENTS: u64 = 1 << 20;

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

// --- text helpers -------------------------------------------------------------------------------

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
fn char_at(s: &[u8], i: usize) -> (char, usize) {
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

/// `Character.isLetter(char)`: a character outside the basic plane is two `char`s to Java, and
/// neither half is a letter.
fn java_letter(c: char) -> bool {
    (c as u32) < 0x10000 && java::is_letter(c)
}

/// `Character.isWhitespace(char)` (a character outside the basic plane is not).
fn java_whitespace(c: char) -> bool {
    java::is_whitespace(c)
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
            _ if java::kotlin_is_whitespace(c) => {}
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
        if !java::kotlin_is_whitespace(c) {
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
        if letters > 0 && java::is_upper_case(c) {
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

/// A resource file's locale as lint's `getLocale(context)` finds it: `full` is the
/// `LocaleQualifier`'s `full` (`en`, `en-rUS`; `b+sr+Latn` with case folded, for the forms only
/// BCP 47 can write), `language` its language in lower case.
pub(super) struct Locale {
    pub full: String,
    pub language: String,
}

/// lint's `getLocale(context)`: the locale of the folder's configuration (`values-en-rGB`; a
/// folder name that is not a valid configuration has none), else of the root element's
/// `tools:locale` (a language alone as `LocaleQualifier.getQualifier` reads it, else a whole
/// qualifier string as a folder's: `de-night` is German, `de-DE` nothing).
pub(super) fn locale(f: &XmlFile) -> Option<Locale> {
    let folder = f.folder();
    if folder.contains('-') {
        if let Some(l) = folder_config(folder).and_then(|c| c.locale) {
            return Some(Locale::new(&l, folder.split('-').skip(1)));
        }
    }
    let v = f.value(f.tools_attr(f.root()?, b"locale")?);
    let v = std::str::from_utf8(&v).ok()?;
    if v.is_empty() {
        return None;
    }
    let l = if v.contains('-') { qualifier_config(v)?.locale? } else { locale_qualifier(v, false)? };
    Some(Locale::new(&l, v.split('-')))
}

impl Locale {
    fn new<'s>(l: &super::locale_folder::Locale, mut segments: impl Iterator<Item = &'s str>) -> Locale {
        let language = l.language.to_string();
        // A `b+` segment that says more than a language and a two-letter region keeps its BCP 47
        // form as `full`; told apart here by its shape (`LocaleQualifier.parseBcp47`).
        if let Some(seg) = segments.find(|s| s.len() > 2 && s.as_bytes()[1] == b'+' && s.as_bytes()[0].eq_ignore_ascii_case(&b'b')) {
            let mut parts = seg.split('+').skip(2);
            let simple = match parts.next() {
                None => true,
                Some(p) if p.len() >= 4 || p.len() == 3 => false,
                Some(_) => parts.next().is_none(),
            };
            if !simple {
                return Locale { full: seg.to_ascii_lowercase(), language };
            }
        }
        let full = match &l.region {
            Some(r) => format!("{language}-r{r}"),
            None => language.clone(),
        };
        Locale { full, language }
    }
}

/// `isEnglishResource(context, assumeForBase = true)`.
fn is_english(f: &XmlFile) -> bool {
    locale(f).is_none_or(|l| l.language == "en")
}

// --- the cross-check ----------------------------------------------------------------------------

/// `driver.isSuppressed(null, issue, element)`: `tools:ignore` on the element or around it, not
/// `<!--suppress -->` comments (the `!` entries of the fact's suppressions).
pub(super) fn ignored(p: &Project, at: &Fact, issue: &'static RuleMeta) -> bool {
    p.s(at.ignore).split(|&b| b == b',').any(|part| !part.starts_with(b"!") && crate::engine::fact_suppressed(part, issue))
}

/// Report at a string's element, whose `tools:ignore` was already asked: a `<!--suppress -->`
/// comment silences it only in the file being visited (`cur`), the one lint's local suppression
/// asks.
fn report(out: &mut ProjectSink, issue: &'static RuleMeta, at: &Fact, cur: &Fact, msg: String) {
    if at.file == cur.file {
        out.report(issue, at, msg);
    } else {
        out.report_at(issue, at.file, at.line, at.col, msg);
    }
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
/// under its name (a format string, a plain string, as indices into `facts`), `cur` the string
/// itself.
fn check(p: &Project, out: &mut ProjectSink, on: Enabled, facts: &[&Fact], before: (u32, u32), cur: usize) {
    let fact = facts[cur];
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
        let d = facts[before.0 as usize];
        list[len] = (d, p.s(d.b));
        len += 1;
    }
    if before.1 != NONE {
        list[len] = (facts[before.1 as usize], name);
        len += 1;
    }
    list[len] = (fact, if fact.n & FORMATTED != 0 { p.s(fact.b) } else { name });
    len += 1;
    if fact.n & CRASH != 0 {
        // lint throws when it reads this string's own numbers, the last of the list, in the
        // first of the two checks it runs: what the default strings before it gave stands.
        let defaults = &list[..len - 1];
        if on.count {
            check_arity(p, out, fact, name, defaults);
        } else if on.invalid || on.types {
            check_types(p, out, on, fact, name, defaults);
        }
        return;
    }
    let list = &list[..len];
    if on.count {
        check_arity(p, out, fact, name, list);
    }
    if on.invalid || on.types {
        check_types(p, out, on, fact, name, list);
    }
}

/// lint's `checkArity`: the strings of one name take the same number of arguments, and each uses
/// all of its own.
fn check_arity(p: &Project, out: &mut ProjectSink, cur: &Fact, name: &[u8], list: &[(&Fact, &[u8])]) {
    let mut prev: Option<u64> = None;
    let mut seen: Vec<u64> = Vec::new();
    for &(at, text) in list {
        seen.clear();
        seen.extend(Args::new(text).map(|(number, _)| number));
        let count = seen.iter().copied().max().unwrap_or(0);
        if let Some(prev) = prev {
            if prev != count {
                if ignored(p, at, &STRING_FORMAT_COUNT) || ignored(p, list[0].0, &STRING_FORMAT_COUNT) {
                    return;
                }
                let msg = format!(
                    "Inconsistent number of arguments in formatting string `{}`; found both {count} here and {prev} in {}",
                    String::from_utf8_lossy(name),
                    name_with_parent(p.path(list[0].0.file))
                );
                report(out, &STRING_FORMAT_COUNT, at, cur, msg);
                break;
            }
        }
        // The count is the highest number used, so only a number below it can be missing. (lint
        // builds the set of every number below the count; past what it has memory for, it
        // reports nothing, and neither is there a message to write here.)
        if count <= MAX_ARGUMENTS && ((seen.len() as u64) < count || (1..count).any(|i| !seen.contains(&i))) {
            if ignored(p, at, &STRING_FORMAT_COUNT) {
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
            let msg = format!("Formatting string '`{}`' is not referencing numbered arguments {missing}", String::from_utf8_lossy(name));
            report(out, &STRING_FORMAT_COUNT, at, cur, msg);
        }
        prev = Some(count);
    }
}

/// lint's `checkTypes`: no conversion has a space for a flag where only a number may (a forgotten
/// conversion character; with Invalid on), and an argument has the same kind of conversion in
/// every string (with Matches on).
fn check_types(p: &Project, out: &mut ProjectSink, on: Enabled, cur: &Fact, name: &[u8], list: &[(&Fact, &[u8])]) {
    // Per argument number: its conversion where first met, and the string that was in.
    let mut types: Vec<(u64, u8, &Fact)> = Vec::new();
    for &(at, text) in list {
        for (k, (number, spec)) in Args::new(text).enumerate() {
            let s = &text[spec.start..spec.end];
            if on.invalid && s.len() > 2 && s[s.len() - 2] == b' ' && !matches!(s[s.len() - 1], b'd' | b'o' | b'x' | b'X') {
                if ignored(p, at, &STRING_FORMAT_INVALID) {
                    return;
                }
                let msg = format!("Incorrect formatting string `{}`; missing conversion character in '`{}`'?", String::from_utf8_lossy(name), String::from_utf8_lossy(s));
                report(out, &STRING_FORMAT_INVALID, at, cur, msg);
                continue;
            }
            if !on.types {
                continue;
            }
            match types.iter().find(|t| t.0 == number) {
                None => types.push((number, spec.conv, at)),
                Some(&(_, current, first)) => {
                    let (c1, c2) = (conversion_class(current), conversion_class(spec.conv));
                    if current != spec.conv && c1 != c2 && c1 != CLASS_UNKNOWN && c2 != CLASS_UNKNOWN {
                        if ignored(p, at, &STRING_FORMAT_MATCHES) {
                            return;
                        }
                        let msg = format!(
                            "Inconsistent formatting types for argument #{number} in format string `{}` ('{}'): Found both '`{}`' here and '`{}`' in {}",
                            String::from_utf8_lossy(name),
                            String::from_utf8_lossy(s),
                            spec.conv as char,
                            current as char,
                            name_with_parent(p.path(first.file))
                        );
                        // At the conversion, where lint could find the text in the file: a
                        // location with no element, which nothing suppresses.
                        match if at.n & REFINED != 0 { spec_fact(p, at, k) } else { None } {
                            Some(place) => out.report_at(&STRING_FORMAT_MATCHES, place.file, place.line, place.col, msg),
                            None => report(out, &STRING_FORMAT_MATCHES, at, cur, msg),
                        }
                        break;
                    }
                }
            }
        }
    }
}

/// The fact noted at the `k`th conversion of a string's listed text.
fn spec_fact<'p>(p: &'p Project, string: &Fact, k: usize) -> Option<&'p Fact> {
    let specs = p.own(SPEC);
    let first = specs.partition_point(|s| (s.file, s.off) <= (string.file, string.off));
    specs.get(first + k).filter(|s| s.file == string.file && s.n == ((string.off as u64) << 32) | k as u64)
}

fn check_trivial_call(cx: &mut super::types::Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    if callee_name(f, call) != Some(b"format") {
        return;
    }
    let Some((fmt_idx, is_kotlin)) = cx.for_all_callees(call, |_cx, callee| {
        let sig = &callee.sig;
        if sig.kind != crate::sem::SigKind::Fun || sig.name.as_ref() != "format" {
            return None;
        }
        let owner = sig.owner.as_ref();
        if owner == "java.lang.String" {
            let idx = if sig.params.len() == 3 { 1 } else { 0 };
            return Some((idx, false));
        }
        if owner == "kotlin.text" {
            let recv_fq = sig.recv.as_ref().and_then(crate::sem::ty::fq_of);
            if matches!(
                recv_fq,
                Some("kotlin.String.Companion" | "kotlin.jvm.internal.StringCompanionObject")
            ) {
                let idx = if sig.params.len() == 3 { 1 } else { 0 };
                return Some((idx, false));
            }
        }
        None
    }) else {
        return;
    };

    let args: Vec<u32> = value_args(f, call).filter_map(|a| arg_expression(f, a)).collect();
    let Some(&fmt_node) = args.get(fmt_idx) else { return };
    let vararg_start = fmt_idx + 1;

    let Some(fmt) = super::file_ends_with::eval_const_string(cx, fmt_node, 0) else { return };
    let specs: Vec<(u64, Spec)> = Args::new(fmt.as_bytes()).collect();
    let arg_count = specs.iter().map(|(n, _)| *n).max().unwrap_or(0);
    let mut uppercase = false;
    let fmt_bytes = fmt.as_bytes();
    for i in 1..=arg_count {
        let arg_pos = vararg_start + (i as usize) - 1;
        let Some(&arg_expr) = args.get(arg_pos) else { return };
        let arg_ty = cx.sem.type_of(arg_expr);
        if matches!(arg_ty, crate::sem::ty::Ty::Unknown) {
            continue;
        }
        let Some((_, spec)) = specs.iter().find(|(n, _)| *n == i) else { return };
        // Match lint's `getFormatArgumentType`, which inspects `matchResult.group(6)` (`spec.conv`)
        // rather than `group(5)` (`[tT]`).
        match spec.conv {
            b'A' | b'a' | b'd' | b'E' | b'e' | b'f' | b'G' | b'g' | b'H' | b'h' | b'o' | b'X' | b'x' => return,
            b'b' | b'B' if is_kotlin => return,
            _ => {}
        }
        if has_format_modifiers(fmt_bytes, *spec) {
            return;
        }
        if spec.conv.is_ascii_uppercase() {
            uppercase = true;
        }
    }
    let mut msg = "This formatting string is trivial. Rather than using `String.format` to create your String, it will be more performant to concatenate your arguments with `+`. ".to_string();
    if uppercase {
        msg.push_str("If uppercase formatting is necessary, use `String.toUpperCase()`.");
    }
    out.report(&STRING_FORMAT_TRIVIAL, call, f.span(fmt_node).0, msg);
}

fn has_format_modifiers(s: &[u8], spec: Spec) -> bool {
    let suffix_len = if spec.datetime { 2 } else { 1 };
    let body_end = spec.end.saturating_sub(suffix_len);
    let mut i = spec.start + 1;
    let mut j = i;
    while j < body_end && s[j].is_ascii_digit() {
        j += 1;
    }
    if j > i && j < body_end && s[j] == b'$' {
        i = j + 1;
    }
    i < body_end
}
