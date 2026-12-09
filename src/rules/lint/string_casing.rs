//! lint's `StringCasingDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StringCasingDetector.kt`.
//! Issues:
//! - DuplicateStrings: Duplicate Strings (xml-cross, off by default)
//!
//! lint keeps every translatable `<string>` without markup under its locale and its text in
//! lower case, and at the end reports each group of two or more, once, at the first of them. Here
//! each such string is a fact, and `finish` groups the facts of a module.
//!
//! Details kept from lint:
//! - The text is the element's text with quotes stripped (`StringFormatDetector.stripQuotes`),
//!   compared after lower-casing in the folder's locale (Turkish and Azeri have their own `i`,
//!   Lithuanian its own accents).
//! - Strings are grouped by their locale's `full` form (`en`, `en-rUS`; `tools:locale="EN"` is
//!   `en` too). A folder without a locale qualifier (`values`, `values-night`, `values-v21`), or
//!   whose name is not a valid configuration (`values-en-foo`), is in the one group lint calls
//!   "default", unless the file's root says `tools:locale`.
//! - The name and `translatable` are the DOM's attribute values (references decoded).
//! - The report is suppressed by `tools:ignore` on the first string (or around it), not by a
//!   `<!--suppress -->` comment: lint reports it after the files, with no file's comments to ask.
//! - The message quotes the text of the *last* string of the group and lists the names sorted;
//!   "first" and "last" are in the order lint visits files (`Project::lint_rank`).
//!
//! Lower-casing follows Java's: Unicode's default, with the rules of its own that Lithuanian has
//! for an accented `i` (see `lowercase`).

use super::string_format::{ignored, locale, strip_quotes};
use crate::rules::prelude::*;
use crate::rules::IdHash;
use std::borrow::Cow;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static DUPLICATE_STRINGS: RuleMeta = RuleMeta {
    id: "DuplicateStrings",
    origin: Origin::Lint,
    set: "Performance:Application Size",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DUPLICATE_STRINGS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A translatable `<string>` without markup: `a` its name, `b` its text with quotes stripped,
/// `c` its locale's `full` form (empty for none). Noted at the element.
const STRING: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Values]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if !out.is_enabled(&DUPLICATE_STRINGS) {
            return;
        }
        let mut locale_full: Option<String> = None;
        for e in f.elems() {
            if f.name(e) != b"string" {
                continue;
            }
            let el = f.elem(e);
            // Nothing for an empty string, one with markup, or one that is not translated.
            if el.content_end == el.open_end || el.has_child_elems || f.value_of(e, b"translatable").as_deref() == Some(b"false") {
                continue;
            }
            let text = f.text_content(e);
            if text.is_empty() {
                continue;
            }
            let text = strip_quotes(&text);
            let full = locale_full.get_or_insert_with(|| locale(f).map(|l| l.full).unwrap_or_default());
            let name = f.value_of(e, b"name").unwrap_or_default();
            out.fact(STRING, e, el.start, &name, &text, full.as_bytes(), 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(STRING);
        // First a hash of each string's key (module, locale, text folded to lower case), and how
        // many strings have it: almost every string is alone with its hash, and nothing more is
        // done for those.
        let mut hashes: Vec<u64> = Vec::with_capacity(facts.len());
        let mut counts: HashMap<u64, u32, IdHash> = HashMap::with_capacity_and_hasher(facts.len(), IdHash);
        for fact in facts {
            let h = key_hash(p.module(fact.file), p.s(fact.c), p.str(fact.b));
            hashes.push(h);
            *counts.entry(h).or_insert(0) += 1;
        }
        let mut candidates: Vec<(u64, u32)> = hashes.iter().enumerate().filter(|(_, h)| counts[h] > 1).map(|(i, &h)| (h, i as u32)).collect();
        if candidates.is_empty() {
            return;
        }
        // Facts come in path order, which puts `values-night/` before `values/`. Within one hash,
        // put the strings in the order lint visits them.
        candidates.sort_by(|&(ha, a), &(hb, b)| {
            ha.cmp(&hb).then_with(|| {
                let (a, b) = (&facts[a as usize], &facts[b as usize]);
                (p.lint_rank(a.file), a.off).cmp(&(p.lint_rank(b.file), b.off))
            })
        });
        let mut names: Vec<String> = Vec::new();
        let mut keyed: Vec<(u32, &[u8], Cow<str>, u32)> = Vec::new();
        for same_hash in candidates.chunk_by(|a, b| a.0 == b.0) {
            // The hash folds more than lower-casing does; the real key decides. The sort is
            // stable, so each group stays in lint's order.
            keyed.clear();
            keyed.extend(same_hash.iter().map(|&(_, i)| {
                let fact = &facts[i as usize];
                let locale = p.s(fact.c);
                (p.module(fact.file), locale, lowercase(p.str(fact.b), std::str::from_utf8(locale).unwrap_or("")), i)
            }));
            keyed.sort_by(|a, b| (a.0, a.1, &a.2).cmp(&(b.0, b.1, &b.2)));
            for duplicates in keyed.chunk_by(|a, b| (a.0, a.1, &a.2) == (b.0, b.1, &b.2)) {
                if duplicates.len() < 2 {
                    continue;
                }
                let fact = |k: usize| &facts[duplicates[k].3 as usize];
                let (first, last) = (fact(0), fact(duplicates.len() - 1));
                let case_varies = (1..duplicates.len()).any(|k| p.s(fact(k - 1).b) != p.s(fact(k).b));
                names.clear();
                names.extend((0..duplicates.len()).map(|k| format!("`{}`", p.str(fact(k).a))));
                names.sort();
                let mut message = format!("Duplicate string value `{}`, used in ", p.str(last.b));
                for (i, name) in names.iter().enumerate() {
                    if i > 0 {
                        message.push_str(if i == names.len() - 1 { " and " } else { ", " });
                    }
                    message.push_str(name);
                }
                if case_varies {
                    message.push_str(". Use `android:inputType` or `android:capitalize` to treat these as the same and avoid string duplication.");
                }
                // Reported from `afterCheckRootProject`, where lint's local suppression asks
                // `tools:ignore` alone: a `<!--suppress -->` comment does not silence it.
                if !ignored(p, first, &DUPLICATE_STRINGS) {
                    out.report_at(&DUPLICATE_STRINGS, first.file, first.line, first.col, message);
                }
            }
        }
    }
}

/// A hash that is equal for strings with equal keys (and for a few more: it takes the Turkish
/// `ı` for `i`, the final sigma for a sigma and leaves out the combining dot, where `lowercase`
/// looks at the locale and the position), computed without building the lower-case text.
fn key_hash(module: u32, locale: &[u8], text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut put = |b: u8| h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    module.to_le_bytes().into_iter().for_each(&mut put);
    locale.iter().copied().for_each(&mut put);
    put(0);
    if text.is_ascii() {
        text.bytes().for_each(|b| put(b.to_ascii_lowercase()));
        return h;
    }
    let fold = |c: char| {
        let c = match c {
            'ς' => 'σ',
            'ı' => 'i',
            '\u{307}' => return,
            c => c,
        };
        let mut buf = [0u8; 4];
        c.encode_utf8(&mut buf).bytes().for_each(&mut put);
    };
    if is_language(locale, "lt") {
        // Lithuanian lower-casing takes accented capitals apart; fold what it really gives.
        lowercase(text, "lt").chars().for_each(fold);
    } else {
        text.chars().flat_map(char::to_lowercase).for_each(fold);
    }
    h
}

fn is_language(locale: &[u8], language: &str) -> bool {
    std::str::from_utf8(locale).is_ok_and(|l| language_of(l).eq_ignore_ascii_case(language))
}

/// Java's `String.toLowerCase(locale)` for the locale of a resource folder (`Locale.US` for
/// none): Unicode's lower-casing, with its special rules for Turkish, Azeri and Lithuanian.
fn lowercase<'a>(s: &'a str, locale: &str) -> Cow<'a, str> {
    if s.bytes().all(|b| b.is_ascii() && !b.is_ascii_uppercase()) {
        return Cow::Borrowed(s);
    }
    let locale = locale.as_bytes();
    if (is_language(locale, "tr") || is_language(locale, "az")) && s.chars().any(|c| c == 'I' || c == 'İ') {
        // Turkic: `I` is the capital of dotless `ı`, `İ` of `i`; `I` with a combining dot is `i`.
        let mut out = String::with_capacity(s.len());
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                'İ' => out.push('i'),
                'I' if chars.peek() == Some(&'\u{307}') => {
                    chars.next();
                    out.push('i');
                }
                'I' => out.push('ı'),
                _ => out.push(c),
            }
        }
        return Cow::Owned(out.to_lowercase());
    }
    if is_language(locale, "lt") && s.chars().any(|c| matches!(c, 'I' | 'J' | 'Į' | 'Ì' | 'Í' | 'Ĩ')) {
        // Lithuanian keeps the dot of an `i` under an accent: `Ì` is `i`, dot, grave; and `I`,
        // `J` or `Į` followed by an accent above gets a dot between.
        let mut out = String::with_capacity(s.len() + 4);
        let mut rest = s.chars();
        while let Some(c) = rest.next() {
            match c {
                'Ì' => out.push_str("i\u{307}\u{300}"),
                'Í' => out.push_str("i\u{307}\u{301}"),
                'Ĩ' => out.push_str("i\u{307}\u{303}"),
                'I' | 'J' | 'Į' if more_above(rest.as_str()) => {
                    out.extend(c.to_lowercase());
                    out.push('\u{307}');
                }
                _ => out.push(c),
            }
        }
        return Cow::Owned(out.to_lowercase());
    }
    Cow::Owned(s.to_lowercase())
}

/// Unicode's `More_Above`: an accent above (combining class 230) follows, perhaps after other
/// combining marks. Known for the Combining Diacritical Marks block (U+0300 to U+036F), which is
/// where Lithuanian's accents are; any other character counts as not combining.
fn more_above(rest: &str) -> bool {
    for c in rest.chars() {
        match c as u32 {
            0x300..=0x314 | 0x33D..=0x344 | 0x346 | 0x34A..=0x34C | 0x350..=0x352 | 0x357 | 0x35B | 0x363..=0x36F => return true,
            // The combining grapheme joiner has class 0.
            0x34F => return false,
            0x315..=0x362 => {}
            _ => return false,
        }
    }
    false
}
