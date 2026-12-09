//! lint's `TypoDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TypoDetector.kt` and `TypoLookup.kt`.
//! Issues:
//! - Typos: Spelling error (xml-local)
//!
//! The detector reads the text of `<string>`, `<string-array>` and `<plurals>`, word by word,
//! and reports three things: a word that is in lint's list of common misspellings for the
//! language of the file, a word said twice in a row, and `!!1` where `!!!` was meant. The lists
//! (German, English, Spanish, Hungarian, Italian, Norwegian, Portuguese, Turkish) are lint's
//! own, at the end of this file, in the order lint's sort leaves them, and searched the way lint
//! searches them: the binary search and its comparison are a transcription, because where two
//! entries compare equal (a `*` entry and a plain one, an entry with a space) which one is hit
//! depends on both.
//!
//! Which list a file is checked against is decided by state the detector carries from file to
//! file, so nothing is reported while the files go by: findings are noted as facts, under each
//! list that might apply, and `finish` walks the files in lint's order to see which one did.
//!
//! Quirks kept because lint has them:
//! - The language sticks. A file in a folder without a language (`values`, `values-land`) is
//!   checked in the language of the last file before it that had one (by its folder or by
//!   `tools:locale` on its root); English if there was none. `values-night` after `values-fr`
//!   is checked against nothing, after `values-de` against the German list.
//! - With a region the list is only changed when the language is the same as the last time it
//!   was changed or the region differs: `values-es-rUS` right after `values-en-rUS` is checked
//!   against the English list.
//! - A word starts at a letter and ends before the first character that is neither a letter nor
//!   `_`; from the first letter outside ASCII on, the text is read as UTF-8 bytes instead, where
//!   every byte above 127 is a letter, `_` is not, and positions are counted in code points.
//! - A word of two letters or more followed by `1` is taken for a slip of the shift key unless a
//!   lower-case letter, a digit or `,.:;` follows on the line: `Step1` at the end of a text is
//!   reported, as "Did you mean "Step!" instead of "Step1"?", trailing spaces included.
//! - A `*` at the end of an entry stands for the rest of the word, but needs a rest.
//! - A backslash ends the word and is taken with it; read as bytes, so is the character after
//!   it. So `the\n the\n` is not a repeated word in ASCII text (an `n` is between the two), and
//!   after a letter beyond ASCII it is, of the word `the\n`.
//! - Each text node is read on its own, located by lint's arithmetic for text nodes (see
//!   `typography::text_pos`): a word after a child element or a reference is reported where
//!   that arithmetic puts it.
//!
//! Not the same as lint: lint carries its state through one run, which under Gradle is one
//! module, its source sets in the build's order. greenlight takes a module's `res` folders with
//! `src/main/res` first and the others by path.

use super::typography::{decode, is_digit, is_kotlin_space, is_letter, is_lower, is_plain, is_upper, nodes, text_offset, to_string, Node, NodeKind, Seq};
use crate::rules::prelude::*;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;

pub static TYPOS: RuleMeta = RuleMeta {
    id: "Typos",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TYPOS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A values file went by: `a` the language it states (its folder's, else `tools:locale`), in
/// lower case, and `b` the region, in upper case; both empty if it states none.
const FILE: u16 = 1;
/// A finding: `a` its message; `n` the list it comes from (an index into `LANGUAGES`), or
/// `ANY_LIST` if it does not come from a list.
const FINDING: u16 = 2;

const LANGUAGES: [&str; 8] = ["de", "en", "es", "hu", "it", "nb", "pt", "tr"];
const ANY_LIST: u64 = 255;

// --- the lists ----------------------------------------------------------------------------------

struct Dict {
    /// Entries, each `typo NUL replacements NUL`.
    data: &'static [u8],
    /// Where each entry starts.
    index: Vec<u32>,
    /// A bit per word of one, two or three letters, and per first four letters of a longer one:
    /// set if an entry can be found for such a word. Most words are turned away here, without
    /// the search.
    starts: Box<[u64]>,
}

/// Where the bits for words of one, two and three letters start, and for the first four letters
/// of longer ones; and how many bits there are.
const START_BITS: [usize; 5] = [0, 26, 26 + 26 * 26, 26 + 26 * 26 + 26 * 26 * 26, 26 + 26 * 26 + 26 * 26 * 26 + 26 * 26 * 26 * 26];

#[inline]
fn letter(b: u8) -> Option<usize> {
    let l = b | 0x20;
    if l.is_ascii_lowercase() {
        Some((l - b'a') as usize)
    } else {
        None
    }
}

/// Set the bits of every word of `len` letters that starts with `fixed`.
fn set_starts(starts: &mut [u64], len: usize, fixed: &[usize]) {
    let free = len - fixed.len();
    let first = fixed.iter().fold(0, |n, &l| n * 26 + l) * 26usize.pow(free as u32);
    for bit in START_BITS[len - 1] + first..START_BITS[len - 1] + first + 26usize.pow(free as u32) {
        starts[bit / 64] |= 1 << (bit % 64);
    }
}

impl Dict {
    fn build(data: &'static str) -> Dict {
        let data = data.as_bytes();
        let mut index = Vec::with_capacity(data.len() / 20);
        let mut starts = vec![0u64; START_BITS[4].div_ceil(64)].into_boxed_slice();
        let mut at = 0;
        while at < data.len() {
            index.push(at as u32);
            // What the comparison asks of a word made of letters (see `compare_chars`): the
            // entry's letters, in either case, one for one; then, where the word ends, the
            // entry's end or a space (the entry goes on into the next word). A `*` in the entry
            // stands for whatever is left of the word, which must be something.
            let mut letters = [0usize; 4];
            for len in 1..=4 {
                let b = data[at + len - 1];
                if b == b'*' {
                    for word in len..=4 {
                        set_starts(&mut starts, word, &letters[..len - 1]);
                    }
                    break;
                }
                let Some(l) = letter(b) else { break };
                letters[len - 1] = l;
                if len == 4 || matches!(data[at + len], 0 | b' ') {
                    set_starts(&mut starts, len, &letters[..len]);
                }
            }
            // Past the typo and past its replacements.
            for _ in 0..2 {
                while data[at] != 0 {
                    at += 1;
                }
                at += 1;
            }
        }
        Dict { data, index, starts }
    }

    /// Whether the search could find an entry for a word of this length that starts with these
    /// characters (`first(k)` is its `k`th).
    #[inline]
    fn may_match(&self, len: usize, first: impl Fn(usize) -> u16) -> bool {
        let n = len.min(4);
        let mut bit = 0;
        for k in 0..n {
            let u = first(k);
            match if u < 0x80 { letter(u as u8) } else { None } {
                Some(l) => bit = bit * 26 + l,
                // Not all plain letters: the search decides.
                None => return true,
            }
        }
        if n == 0 {
            return true;
        }
        let bit = START_BITS[n - 1] + bit;
        self.starts[bit / 64] & (1 << (bit % 64)) != 0
    }
}

fn dict(i: usize) -> &'static Dict {
    static DICTS: [OnceLock<Dict>; 8] = [const { OnceLock::new() }; 8];
    DICTS[i].get_or_init(|| Dict::build([DE, EN, ES, HU, IT, NB, PT, TR][i]))
}

/// An entry found for a word.
struct Hit {
    entry: usize,
    /// Just past what of the entry's typo was matched: its NUL, or past its `*`.
    end: usize,
    /// What the `*` stood for.
    glob: Option<String>,
}

/// `Character.toLowerCase(char)`, then the low byte, as `TypoLookup.compare` takes it.
#[inline]
fn lower_low_byte(c: u16) -> i8 {
    if c < 0x80 {
        return (c as u8).to_ascii_lowercase() as i8;
    }
    let lower = char::from_u32(c as u32).map(|ch| {
        let mut l = ch.to_lowercase();
        match (l.next(), l.next()) {
            (Some(one), None) => one as u32,
            _ => ch as u32,
        }
    });
    lower.unwrap_or(c as u32) as u8 as i8
}

/// `Character.toLowerCase` of a byte of the list: only ASCII has case there.
#[inline]
fn lower_byte(b: i8) -> i8 {
    if b >= 0 {
        (b as u8).to_ascii_lowercase() as i8
    } else {
        b
    }
}

/// `TypoLookup.isLetter(byte)`: an ASCII letter, or any byte of a character beyond ASCII.
#[inline]
fn is_letter_byte(b: u8) -> bool {
    b.is_ascii_alphabetic() || b >= 0x80
}

/// `TypoLookup.compare` for a `CharSequence`: the entry at `offset` against the word
/// `text[begin..end]`. An entry with a space in it is compared on into the next word.
fn compare_chars<S: Seq>(data: &[u8], offset: usize, text: S, begin: usize, end: usize) -> i32 {
    let mut end = end;
    let mut i = offset;
    let mut j = begin;
    loop {
        let mut b = data[i] as i8;
        if b == b' ' as i8 && j == end {
            let max = text.len();
            if end < max && text.at(end) == b' ' as u16 {
                while end < max {
                    let c = text.at(end);
                    if !is_letter(c) {
                        if c == b' ' as u16 && end == j {
                            end += 1;
                            continue;
                        }
                        break;
                    }
                    end += 1;
                }
            }
        }
        if j == end {
            break;
        }
        if b == b'*' as i8 {
            return 0;
        }
        let c = text.at(j);
        let mut cb = c as u8 as i8;
        let mut delta = b as i32 - cb as i32;
        if delta != 0 {
            cb = lower_low_byte(c);
            if b != cb {
                b = lower_byte(b);
                delta = b as i32 - cb as i32;
                if delta != 0 {
                    return delta;
                }
            }
        }
        i += 1;
        j += 1;
    }
    data[i] as i8 as i32
}

/// `TypoLookup.compare` for UTF-8 bytes.
fn compare_bytes(data: &[u8], offset: usize, s: &[u8], begin: usize, end: usize) -> i32 {
    let mut end = end;
    let mut i = offset;
    let mut j = begin;
    loop {
        let mut b = data[i] as i8;
        if b == b' ' as i8 && j == end {
            let max = s.len();
            if end < max && s[end] == b' ' {
                while end < max {
                    let cb = s[end];
                    if !is_letter_byte(cb) {
                        if cb == b' ' && end == j {
                            end += 1;
                            continue;
                        }
                        break;
                    }
                    end += 1;
                }
            }
        }
        if j == end {
            break;
        }
        if b == b'*' as i8 {
            return 0;
        }
        let mut cb = s[j] as i8;
        let mut delta = b as i32 - cb as i32;
        if delta != 0 {
            cb = lower_byte(cb);
            b = lower_byte(b);
            delta = b as i32 - cb as i32;
            if delta != 0 {
                return delta;
            }
        }
        if b == 0 || cb == 0 {
            return delta;
        }
        i += 1;
        j += 1;
    }
    data[i] as i8 as i32
}

/// `TypoLookup.getTypos(CharSequence, …)`.
#[inline]
fn typos_chars<S: Seq>(d: &Dict, text: S, begin: usize, end: usize) -> Option<Hit> {
    if !d.may_match(end - begin, |k| text.at(begin + k)) {
        return None;
    }
    search_chars(d, text, begin, end)
}

fn search_chars<S: Seq>(d: &Dict, text: S, begin: usize, end: usize) -> Option<Hit> {
    let data = d.data;
    let (mut low, mut high) = (0i32, d.index.len() as i32 - 1);
    while low <= high {
        let middle = ((low + high) as u32 >> 1) as i32;
        let offset = d.index[middle as usize] as usize;
        let compare = compare_chars(data, offset, text, begin, end);
        if compare == 0 {
            // An entry with a capital is not for a word without: not `enlish` for `Enlish`.
            let first = text.at(begin);
            if data[offset] != first as u8 && is_lower(first) {
                return None;
            }
            // And past the first letter the case must be the entry's.
            let mut o = offset;
            let mut i = begin;
            loop {
                let b = data[o];
                o += 1;
                if b == 0 {
                    return Some(Hit { entry: offset, end: o - 1, glob: None });
                }
                if b == b'*' {
                    let mut glob_end = i;
                    while glob_end < text.len() && is_letter(text.at(glob_end)) {
                        glob_end += 1;
                    }
                    return Some(Hit { entry: offset, end: o, glob: Some(to_string(text, i, glob_end)) });
                }
                if i >= text.len() || (b != text.at(i) as u8 && i > begin) {
                    return None;
                }
                i += 1;
            }
        }
        if compare < 0 {
            low = middle + 1;
        } else {
            high = middle - 1;
        }
    }
    None
}

/// `TypoLookup.getTypos(byte[], …)`.
#[inline]
fn typos_bytes(d: &Dict, s: &[u8], begin: usize, end: usize) -> Option<Hit> {
    if !d.may_match(end - begin, |k| s[begin + k] as u16) {
        return None;
    }
    search_bytes(d, s, begin, end)
}

fn search_bytes(d: &Dict, s: &[u8], begin: usize, end: usize) -> Option<Hit> {
    let data = d.data;
    let (mut low, mut high) = (0i32, d.index.len() as i32 - 1);
    while low <= high {
        let middle = ((low + high) as u32 >> 1) as i32;
        let offset = d.index[middle as usize] as usize;
        let compare = compare_bytes(data, offset, s, begin, end);
        if compare == 0 {
            // Here it is the entry's capital that decides.
            if data[offset] != s[begin] && data[offset].is_ascii_uppercase() {
                return None;
            }
            let mut o = offset;
            let mut i = begin;
            loop {
                let b = data[o];
                o += 1;
                if b == 0 {
                    return Some(Hit { entry: offset, end: o - 1, glob: None });
                }
                if b == b'*' {
                    let mut glob_end = i;
                    while glob_end < s.len() && is_letter_byte(s[glob_end]) {
                        glob_end += 1;
                    }
                    return Some(Hit { entry: offset, end: o, glob: Some(String::from_utf8_lossy(&s[i..glob_end]).into_owned()) });
                }
                if i >= s.len() || (b != s[i] && i > begin) {
                    return None;
                }
                i += 1;
            }
        }
        if compare < 0 {
            low = middle + 1;
        } else {
            high = middle - 1;
        }
    }
    None
}

/// `TypoLookup.computeSuggestions`: the typo as the entry has it (which may run past the word,
/// into the next one or through what a `*` stood for), and the replacements.
fn suggestions(d: &Dict, hit: &Hit) -> (String, Vec<String>) {
    let data = d.data;
    let with_glob = |s: &[u8]| {
        let s = String::from_utf8_lossy(s);
        match &hit.glob {
            Some(glob) => s.replace('*', glob),
            None => s.into_owned(),
        }
    };
    let typo = with_glob(&data[hit.entry..hit.end]);
    let from = hit.end + 1;
    let to = from + data[from..].iter().position(|&b| b == 0).unwrap_or(0);
    let replacements = data[from..to].split(|&b| b == b',').map(|r| r.trim_ascii()).filter(|r| !r.is_empty()).map(with_glob).collect();
    (typo, replacements)
}

// --- the detector -------------------------------------------------------------------------------

#[derive(Default)]
pub struct Check;

struct Scan<'a, 'f, 's> {
    f: &'a XmlFile<'f>,
    out: &'s mut Sink,
    /// The lists this file may turn out to be checked against.
    dicts: [Option<&'static Dict>; 8],
    chars: Vec<u16>,
    bytes: Vec<u8>,
}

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
        let Some(root) = f.root() else { return };
        let mut language = [0u8; 3];
        let mut region = [0u8; 3];
        let own = own_locale(f, root).map(|(l, r)| {
            let (l, r) = (&l[..l.len().min(3)], &r[..r.len().min(3)]);
            language[..l.len()].copy_from_slice(l);
            language.make_ascii_lowercase();
            region[..r.len()].copy_from_slice(r);
            region.make_ascii_uppercase();
            (l.len(), r.len())
        });
        let (language, region) = match own {
            Some((l, r)) => (&language[..l], &region[..r]),
            None => (&language[..0], &region[..0]),
        };
        // Every values file moves the detector's state on, with or without strings in it.
        out.fact(FILE, u32::MAX, 0, language, region, b"", 0);

        // A file that states its language and no region is checked in that language. Any
        // other may be checked against any list: which, `finish` will know.
        let mut dicts = [None; 8];
        if !language.is_empty() && region.is_empty() {
            match LANGUAGES.iter().position(|l| l.as_bytes() == language) {
                Some(i) => dicts[i] = Some(dict(i)),
                // No list for the language: lint looks no further.
                None => return,
            }
        } else if f.elems().any(|e| is_string(f.name(e))) {
            for (i, d) in dicts.iter_mut().enumerate() {
                *d = Some(dict(i));
            }
        } else {
            return;
        }
        let mut scan = Scan { f, out, dicts, chars: Vec::new(), bytes: Vec::new() };
        for e in f.elems() {
            if is_string(f.name(e)) && f.attr_str(e, b"translatable").is_none_or(|t| t == b"true") {
                scan.visit(e);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let findings = p.own(FINDING);
        if findings.is_empty() {
            return;
        }
        // The files in the order lint visits them: by module, `res` folder, folder and file.
        let mut files: Vec<&Fact> = p.own(FILE).iter().collect();
        files.sort_by_key(|fact| {
            let path = p.path(fact.file);
            let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
            let (res, folder) = dir.rsplit_once('/').unwrap_or(("", dir));
            (p.module(fact.file), !res.ends_with("src/main/res"), res, folder, file)
        });
        // The detector's fields, and what `beforeCheckFile` does with them.
        let mut list_of: Vec<Option<usize>> = vec![None; p.files.len()];
        let mut module = u32::MAX;
        let (mut language, mut region): (Option<&[u8]>, Option<&[u8]>) = (None, None);
        let (mut last_language, mut last_region): (Option<&[u8]>, Option<&[u8]>) = (None, None);
        let mut lookup: Option<usize> = None;
        for (i, fact) in files.iter().enumerate() {
            if i == 0 || p.module(fact.file) != module {
                // A module is a run of lint of its own.
                module = p.module(fact.file);
                (language, region, last_language, last_region, lookup) = (None, None, None, None, None);
            }
            let (l, r) = (p.s(fact.a), p.s(fact.b));
            if !l.is_empty() {
                language = Some(l);
                region = if r.is_empty() { None } else { Some(r) };
            }
            let now = *language.get_or_insert(b"en");
            if last_language == Some(now) || region.is_none() || last_region != region {
                lookup = LANGUAGES.iter().position(|l| l.as_bytes() == now);
                last_language = Some(now);
                last_region = region;
            }
            list_of[fact.file as usize] = lookup;
        }
        for fact in findings {
            if let Some(list) = list_of[fact.file as usize] {
                if fact.n == ANY_LIST || fact.n == list as u64 {
                    out.report(&TYPOS, fact, p.str(fact.a));
                }
            }
        }
    }
}

#[inline]
fn is_string(name: &[u8]) -> bool {
    matches!(name, b"string" | b"string-array" | b"plurals")
}

fn is_alpha(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(|b| b.is_ascii_alphabetic())
}

/// The language and region of a locale qualifier: `de`, `b+es+419`. `car` is a UI mode.
fn qualifier(s: &[u8]) -> Option<(&[u8], &[u8])> {
    if let Some(tag) = s.strip_prefix(b"b+") {
        let mut parts = tag.split(|&b| b == b'+');
        let language = parts.next().filter(|l| (l.len() == 2 || l.len() == 3) && is_alpha(l))?;
        let mut region: &[u8] = b"";
        for part in parts {
            // A script has four letters; a region two letters or three digits.
            if (part.len() == 2 && is_alpha(part)) || (part.len() == 3 && part.iter().all(|b| b.is_ascii_digit())) {
                region = part;
                break;
            }
        }
        return Some((language, region));
    }
    if (s.len() == 2 || s.len() == 3) && is_alpha(s) && s != b"car" {
        return Some((s, b""));
    }
    None
}

/// The language and region among the qualifiers of a folder configuration (`es-rMX-land`).
fn config_locale(config: &[u8]) -> Option<(&[u8], &[u8])> {
    let mut parts = config.split(|&b| b == b'-').peekable();
    // A mobile country code and network code come before the language.
    while parts.peek().is_some_and(|s| s.starts_with(b"mcc") || s.starts_with(b"mnc")) {
        parts.next();
    }
    let (language, region) = qualifier(parts.next()?)?;
    if region.is_empty() {
        if let Some(next) = parts.next() {
            if next.len() == 3 && next[0] | 0x20 == b'r' && is_alpha(&next[1..]) {
                return Some((language, &next[1..]));
            }
        }
    }
    Some((language, region))
}

/// The language a file states: its folder's, else `tools:locale` on its root.
fn own_locale<'a>(f: &XmlFile<'a>, root: u32) -> Option<(&'a [u8], &'a [u8])> {
    let config = split_folder(f.folder()).1;
    if !config.is_empty() {
        if let Some(found) = config_locale(config.as_bytes()) {
            return Some(found);
        }
    }
    let locale = f.attr_str(root, b"tools:locale").filter(|l| !l.is_empty())?;
    if locale.contains(&b'-') {
        config_locale(locale)
    } else {
        qualifier(locale)
    }
}

#[inline(always)]
fn is_space_byte(b: u8) -> bool {
    matches!(b, 9..=13 | 28..=32)
}

impl Scan<'_, '_, '_> {
    /// Every text and CDATA node below an element.
    fn visit(&mut self, e: u32) {
        let f = self.f;
        let el = f.elem(e);
        if el.open_end == el.content_end {
            return;
        }
        for node in nodes(f, e) {
            if node.kind == NodeKind::Elem {
                self.visit(node.start);
                continue;
            }
            let raw = node.raw(f);
            if raw.iter().all(|&b| is_space_byte(b)) {
                continue;
            }
            let cdata = node.kind == NodeKind::Cdata;
            if is_plain(raw, cdata) {
                self.check(e, &node, raw);
            } else {
                let mut chars = std::mem::take(&mut self.chars);
                decode(raw, cdata, &mut chars);
                self.check(e, &node, &chars[..]);
                self.chars = chars;
            }
        }
    }

    fn note<S: Seq>(&mut self, parent: u32, node: &Node, text: S, begin: usize, message: &str, list: u64) {
        let off = text_offset(self.f, node, text, Some(begin));
        self.out.fact(FINDING, parent, off, message.as_bytes(), b"", b"", list);
    }

    /// `TypoDetector.check`: the words of a text, as long as they are ASCII.
    fn check<S: Seq>(&mut self, parent: u32, node: &Node, text: S) {
        let max = text.len();
        let Some(word_start) = (0..max).find(|&i| !is_kotlin_space(text.at(i))) else { return };
        // A reference to a resource is not text anyone reads.
        if text.at(word_start) == b'@' as u16 || text.at(word_start) == b'?' as u16 {
            return;
        }
        let mut last: Option<(usize, usize)> = None;
        let mut checked = false;
        let mut index = word_start;
        while index < max {
            // On to the next letter; a backslash takes the character after it along.
            while index < max {
                let c = text.at(index);
                if c == b'\\' as u16 {
                    index += 2;
                } else if is_letter(c) {
                    break;
                } else {
                    index += 1;
                }
            }
            if index >= max {
                return;
            }
            let begin = index;
            while index < max {
                let c = text.at(index);
                if c == b'\\' as u16 {
                    index += 1;
                    break;
                } else if !is_letter(c) && c != b'_' as u16 {
                    if (c == b'1' as u16 || c == b'!' as u16) && index > begin + 1 {
                        self.exclamation(parent, node, text, index, begin);
                    }
                    break;
                } else if c >= 0x80 {
                    // From here on the text is read as UTF-8: all of it if no word has been
                    // looked up yet, else from this word.
                    let from = if checked { begin } else { 0 };
                    let mut bytes = std::mem::take(&mut self.bytes);
                    bytes.clear();
                    for r in char::decode_utf16((from..max).map(|i| text.at(i))) {
                        match r {
                            Ok(ch) => bytes.extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes()),
                            Err(_) => bytes.push(b'?'),
                        }
                    }
                    self.check_utf8(parent, node, &bytes, text, from);
                    self.bytes = bytes;
                    return;
                }
                index += 1;
            }
            let end = index;
            checked = true;
            for list in 0..8 {
                if let Some(d) = self.dicts[list] {
                    if let Some(hit) = typos_chars(d, text, begin, end) {
                        self.typo(parent, node, text, begin, d, &hit, list);
                    }
                }
            }
            self.repeated(parent, node, text, last, begin, end);
            last = Some((begin, end));
            index = end + 1;
        }
    }

    /// `TypoDetector.checkUtf8Text`: the words of UTF-8 bytes. `char_start` is where the bytes
    /// begin in `text`; places in `text` are kept by counting the bytes that start a character.
    fn check_utf8<S: Seq>(&mut self, parent: u32, node: &Node, utf8: &[u8], text: S, char_start: usize) {
        let starts_char = |b: u8| b & 0x80 == 0 || b & 0xC0 == 0xC0;
        let byte_end = utf8.len();
        let mut char_start = char_start;
        let mut last: Option<(usize, usize)> = None;
        let mut index = 0;
        while index < byte_end {
            while index < byte_end {
                let mut b = utf8[index];
                if b == b'\\' {
                    index += 1;
                    char_start += 1;
                    if index < byte_end {
                        b = utf8[index];
                    }
                } else if is_letter_byte(b) {
                    break;
                }
                index += 1;
                if starts_char(b) {
                    char_start += 1;
                }
            }
            if index >= byte_end {
                return;
            }
            let mut char_end = char_start;
            let begin = index;
            while index < byte_end {
                let mut b = utf8[index];
                if b == b'\\' {
                    index += 1;
                    char_end += 1;
                    if index < byte_end {
                        b = utf8[index];
                        index += 1;
                        if starts_char(b) {
                            char_end += 1;
                        }
                    }
                    break;
                } else if !is_letter_byte(b) {
                    break;
                }
                index += 1;
                if starts_char(b) {
                    char_end += 1;
                }
            }
            let end = index;
            for list in 0..8 {
                if let Some(d) = self.dicts[list] {
                    if let Some(hit) = typos_bytes(d, utf8, begin, end) {
                        self.typo(parent, node, text, char_start, d, &hit, list);
                    }
                }
            }
            self.repeated(parent, node, text, last, char_start, char_end);
            last = Some((char_start, char_end));
            char_start = char_end;
        }
    }

    /// `TypoDetector.reportTypo`.
    fn typo<S: Seq>(&mut self, parent: u32, node: &Node, text: S, begin: usize, d: &Dict, hit: &Hit, list: usize) {
        let (typo, replacements) = suggestions(d, hit);
        let Some(first) = replacements.first() else { return };
        // The word as the text has it, as long as the entry's typo (lint fails if that runs
        // past the end of the text, and then reports nothing).
        let end = begin + typo.encode_utf16().count();
        if end > text.len() {
            return;
        }
        let word = to_string(text, begin, end);
        let message = if equals_ignore_case(first, &word) {
            if *first == word {
                return;
            }
            format!("\"{word}\" is usually capitalized as \"{first}\"")
        } else {
            let capitalized = is_upper(text.at(begin));
            let mut all = String::with_capacity(40);
            for r in &replacements {
                if !all.is_empty() {
                    all.push_str(" or ");
                }
                all.push('"');
                if capitalized {
                    let mut chars = r.chars();
                    if let Some(c) = chars.next() {
                        all.extend(c.to_uppercase());
                        all.push_str(chars.as_str());
                    }
                } else {
                    all.push_str(r);
                }
                all.push('"');
            }
            format!("\"{word}\" is a common misspelling; did you mean {all}?")
        };
        self.note(parent, node, text, begin, &message, list as u64);
    }

    /// `TypoDetector.checkRepeatedWords`: the same word as the one before, with only space
    /// between them.
    fn repeated<S: Seq>(&mut self, parent: u32, node: &Node, text: S, last: Option<(usize, usize)>, begin: usize, end: usize) {
        let Some((last_begin, last_end)) = last else { return };
        let len = end - begin;
        // (Counted in code points, a place can lie past the end of the text; lint fails there.)
        if len != last_end - last_begin || len <= 1 || end > text.len() || last_end > text.len() {
            return;
        }
        if (0..len).any(|k| text.at(last_begin + k) != text.at(begin + k)) {
            return;
        }
        if !(last_end..begin).all(|i| is_kotlin_space(text.at(i))) {
            return;
        }
        // Names of places and people repeat (Pago Pago), and so do a few words.
        if is_upper(text.at(begin)) {
            return;
        }
        let word = to_string(text, begin, end);
        if matches!(word.as_str(), "die" | "that" | "yadda" | "bye" | "choo" | "night" | "dot" | "tsk" | "no") {
            return;
        }
        self.note(parent, node, text, last_begin, &format!("Repeated word \"{word}\" in message: possible typo"), ANY_LIST);
    }

    /// `TypoDetector.checkForExclamation`: a word followed by `1` or `!`, at `index`.
    fn exclamation<S: Seq>(&mut self, parent: u32, node: &Node, text: S, index: usize, begin: usize) {
        let mut problem = true;
        let mut found1 = text.at(index) == b'1' as u16;
        let mut end = index + 1;
        for k in index + 1..text.len() {
            let ch = text.at(k);
            if ch == b'\n' as u16 {
                break;
            } else if ch == b'1' as u16 {
                found1 = true;
            } else if ch == b'!' as u16 {
                // More of the same.
            } else if !is_kotlin_space(ch) {
                if is_lower(ch) || is_digit(ch) || matches!(ch as u8 as char, ',' | '.' | ':' | ';') && ch < 0x80 {
                    problem = false;
                }
                break;
            }
            end += 1;
        }
        if problem && found1 {
            let actual = to_string(text, begin, end);
            let intended = actual.replace('1', "!");
            self.note(parent, node, text, begin, &format!("Did you mean \"{intended}\" instead of \"{actual}\"?"), ANY_LIST);
        }
    }
}

/// `String.equalsIgnoreCase`.
fn equals_ignore_case(a: &str, b: &str) -> bool {
    let (mut x, mut y) = (a.chars(), b.chars());
    loop {
        match (x.next(), y.next()) {
            (None, None) => return true,
            (Some(p), Some(q)) => {
                if p != q && !p.to_uppercase().eq(q.to_uppercase()) && !p.to_lowercase().eq(q.to_lowercase()) {
                    return false;
                }
            }
            _ => return false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The words of a text, as the detector splits ASCII text: runs of letters.
    fn words(text: &[u8]) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < text.len() {
            if text[i].is_ascii_alphabetic() || text[i] >= 0x80 {
                let begin = i;
                while i < text.len() && (text[i].is_ascii_alphabetic() || text[i] >= 0x80) {
                    i += 1;
                }
                out.push((begin, i));
            } else {
                i += 1;
            }
        }
        out
    }

    /// The table of word beginnings must never turn away a word the search would find: every
    /// entry, as it is, in capitals, with its `*` filled in, and cut short or run on by a letter,
    /// is looked up both ways.
    #[test]
    fn the_shortcut_never_loses_a_word() {
        let mut found = 0;
        for list in 0..8 {
            let d = dict(list);
            for &at in &d.index {
                let at = at as usize;
                let len = d.data[at..].iter().position(|&b| b == 0).unwrap();
                let typo = &d.data[at..at + len];
                let mut texts: Vec<Vec<u8>> = Vec::new();
                texts.push(typo.to_vec());
                texts.push(typo.to_ascii_uppercase());
                texts.push(typo.iter().flat_map(|&b| if b == b'*' { b"xy".to_vec() } else { vec![b] }).collect());
                texts.push(typo.iter().flat_map(|&b| if b == b'*' { b"Q".to_vec() } else { vec![b.to_ascii_uppercase()] }).collect());
                texts.push(typo[..len - 1].to_vec());
                texts.push([typo, b"s"].concat());
                for text in &texts {
                    for (begin, end) in words(text) {
                        let slow = search_bytes(d, text, begin, end).is_some();
                        assert_eq!(slow, typos_bytes(d, text, begin, end).is_some(), "{}", String::from_utf8_lossy(text));
                        if text.is_ascii() {
                            let slow = search_chars(d, &text[..], begin, end).is_some();
                            assert_eq!(slow, typos_chars(d, &text[..], begin, end).is_some(), "{}", String::from_utf8_lossy(text));
                            found += slow as usize;
                        }
                    }
                }
            }
        }
        // And the entries are found at all.
        assert!(found > 8000, "{found}");
    }

    #[test]
    fn the_lists_are_whole() {
        let sizes: Vec<usize> = (0..8).map(|i| dict(i).index.len()).collect();
        assert_eq!(sizes, [1878, 4234, 392, 54, 324, 107, 1306, 261]);
    }
}

// =============================================================================================
// lint's lists of common misspellings (`typos/typos-*.txt` in lint-checks), each entry
// `typo NUL replacements NUL`, in the order lint's own sort of them gives.
//
// The entries are from Wikipedia's lists of common misspellings (for English,
// http://en.wikipedia.org/wiki/Wikipedia:Lists_of_common_misspellings/For_machines, and its
// counterparts in the other languages), which are available under the Creative Commons
// Attribution-ShareAlike License, http://creativecommons.org/licenses/by-sa/3.0/ ; lint's files
// carry the licence text, and say they were post-processed to fix invalid entries and remove
// duplicates.
// =============================================================================================

/// lint's `typos-de.txt`, in the order lint's own sort leaves it: 1878 entries.
static DE: &str = "\
Äusserung\0Äußerung\0\
Äusserungen\0Äußerungen\0\
Ökö\0Öko\0\
Östereich\0Österreich\0\
Österreisch\0Österreich\0\
Österrreich\0Österreich\0\
Überwachungstaat\0Überwachungsstaat\0\
änlich\0ähnlich\0\
äussere\0äußere\0\
äusseren\0äußeren\0\
äusserer\0äußerer\0\
äusseres\0äußeres\0\
äussern\0äußern\0\
äusserst\0äußerst\0\
äusserste\0äußerste\0\
äussersten\0äußersten\0\
äusserte\0äußerte\0\
äusserten\0äußerten\0\
öffenlich\0öffentlich\0\
östereichisch*\0österreichisch*\0\
österreichich\0österreichisch\0\
überarbeitetet\0überarbeitet\0\
überlegende\0überlegene\0\
überlegenden\0überlegenen\0\
überlicherweise\0üblicherweise\0\
ürsprünglich*\0ursprünglich*\0\
Aaachen\0Aachen\0\
aberufen\0abgerufen\0\
abgekürtzt\0abgekürzt\0\
abgeschloßen\0abgeschlossen\0\
Abhängikeit\0Abhängigkeit\0\
Abhängkeit\0Abhängigkeit\0\
abolvieren\0absolvieren\0\
abolviert\0absolviert\0\
abschliessen\0abschließen\0\
abschliessend\0abschließend\0\
abschliessende\0abschließende\0\
abschliessenden\0abschließenden\0\
abschliessender\0abschließender\0\
abschliesst\0abschließt\0\
Absorbtion\0Absorption\0\
abzuschliessen\0abzuschließen\0\
achsial*\0axial*\0\
achzig\0achtzig\0\
Addresse\0Adresse\0\
addressiert\0adressiert\0\
Adjudant\0Adjutant\0\
Aeropag\0Areopag\0\
Aeropagos\0Areopag\0\
afrz\0afrz.\0\
agberufen\0abgerufen\0\
Agendas\0Agenden\0\
agerufen\0abgerufen\0\
agraisch\0agrarisch\0\
agressiv\0aggressiv\0\
akkomodieren\0akkommodieren\0\
Akkustik\0Akustik\0\
akreditiert\0akkreditiert\0\
Aktivitiäten\0Aktivitäten\0\
Aktzeptanz\0Akzeptanz\0\
alamiert\0alarmiert\0\
aler\0aller\0\
alerdings\0allerdings\0\
Algorhitmus\0Algorithmus\0\
Algoritmus\0Algorithmus\0\
aliiert\0alliiert\0\
all zu\0allzu\0\
allerding\0allerdings\0\
allgmein\0allgemein\0\
alliert\0alliiert\0\
allredings\0allerdings\0\
Alstadt\0Altstadt\0\
am einem\0an einem,am einen\0\
am seinem\0an seinem\0\
amerikanich\0amerikanisch\0\
amerikansch\0amerikanisch\0\
amerkanisch\0amerikanisch\0\
Amtsitz\0Amtssitz\0\
Amtsprache\0Amtssprache\0\
Amtsprachen\0Amtssprachen\0\
an Board\0an Bord\0\
Anaesthesie\0Anästhesie\0\
Analen\0Annalen\0\
anderere\0andere\0\
andereren\0anderen\0\
andererer\0anderer\0\
andereseits\0andererseits\0\
anders herum\0andersherum\0\
andersrum\0besser: andersherum\0\
andriod\0android\0\
angelsächisch\0angelsächsisch\0\
angelsächsiche\0angelsächsische\0\
angelsächsichen\0angelsächsischen\0\
angesehendsten\0angesehensten\0\
anlaeßlich\0anlässlich\0\
anlaesslich\0anlässlich\0\
annährend\0annähernd\0\
Annährung\0Annäherung\0\
Annektion\0Annexion\0\
annerkannt\0anerkannt\0\
annerkannte\0anerkannte\0\
Annerkennung\0Anerkennung\0\
annuliert\0annulliert\0\
Annulierung\0Annullierung\0\
Anordung\0Anordnung\0\
Anschaung\0Anschauung\0\
anschliessen\0anschließen\0\
anschliessend\0anschließend\0\
anschliessende\0anschließende\0\
anschliessenden\0anschließenden\0\
anschliessender\0anschließender\0\
anschliessendes\0anschließendes\0\
anschliesst\0anschließt\0\
Anstoss\0Anstoß\0\
anvisiert\0angekündigt,avisiert\0\
Anwendund\0Anwendung\0\
Anwort\0Antwort\0\
Appartment*\0Apartment*,Appartement*\0\
aquirieren\0akquirieren\0\
Aquisition\0Akquisition\0\
archälogische\0archäologische\0\
archälogischen\0archäologischen\0\
Archeologe\0Archäologe\0\
Argentur*\0Agentur*\0\
Arikel\0Artikel\0\
arithmetrisch\0arithmetisch\0\
Artzt\0Arzt\0\
assozial\0asozial\0\
asymetrisch*\0asymmetrisch*\0\
Atacke\0Attacke\0\
atackieren\0attackieren\0\
atakieren\0attackieren\0\
Athleth*\0Athlet*\0\
Athmosphäre*\0Atmosphäre*\0\
athmosphärisch*\0atmosphärisch*\0\
Atrappe\0Attrappe\0\
attakieren\0attackieren\0\
außschließlich\0ausschließlich\0\
Aufällig\0Auffällig\0\
auf dem ersten Blick\0auf den ersten Blick\0\
auf eigenem Wunsch\0auf eigenen Wunsch,aus eigenem Wunsch\0\
Aufassung\0Auffassung\0\
Aufassungen\0Auffassungen\0\
Aufenhalt\0Aufenthalt\0\
Aufname\0Aufnahme\0\
Auforderung\0Aufforderung\0\
aufrecht erhält\0aufrechterhält\0\
aufrecht erhalten\0aufrechterhalten\0\
aufrecht erhielt\0aufrechterhielt\0\
aufrecht zu erhalten\0aufrechtzuerhalten\0\
Aufsteig\0Aufstieg\0\
Auftieg\0Aufstieg\0\
auftretenen\0auftretenden\0\
auftretten\0auftreten\0\
Augenlied\0Augenlid\0\
augenommen\0aufgenommen,ausgenommen\0\
auml\0Ä,ä\0\
Ausage\0Aussage\0\
Ausagen\0Aussagen\0\
auschließlich\0ausschließlich\0\
auschliesslich\0ausschließlich\0\
auschliessliche\0ausschließliche\0\
auschliesslichen\0ausschließlichen\0\
Auseinadersetzung\0Auseinandersetzung\0\
Auseindersetzung\0Auseinandersetzung\0\
auserdem\0außerdem\0\
auserhalb\0außerhalb\0\
Ausgangpunkt\0Ausgangspunkt\0\
ausgeschalten\0ausgeschaltet\0\
Ausicht\0Aussicht\0\
Ausmass\0Ausmaß\0\
Ausprache\0Aussprache\0\
Auspruch\0Ausspruch\0\
ausschliessen\0ausschließen\0\
ausschliesslich\0ausschließlich\0\
ausschliesst\0ausschließt\0\
Ausschwitz\0Auschwitz\0\
aussen\0außen\0\
Aussenminister\0Außenminister\0\
ausser\0außer\0\
ausserdem\0außerdem\0\
aussergewöhnlich\0außergewöhnlich\0\
aussergewöhnlichen\0außergewöhnlichen\0\
ausserhalb\0außerhalb\0\
ausserirdisch\0außerirdisch\0\
ausserirdische\0außerirdische\0\
ausserirdischen\0außerirdischen\0\
ausserordentlich\0außerordentlich\0\
ausserordentliche\0außerordentliche\0\
ausserordentlichem\0außerordentlichem\0\
ausserordentlichen\0außerordentlichen\0\
ausserordentlicher\0außerordentlicher\0\
ausserordentliches\0außerordentliches\0\
aussschließlich\0ausschließlich\0\
aussschliesslich\0ausschließlich\0\
Austattung\0Ausstattung\0\
Austellung\0Ausstellung\0\
Austellungen\0Ausstellungen\0\
Austerben\0Aussterben\0\
Auszeichung\0Auszeichnung\0\
Auszeichungen\0Auszeichnungen\0\
auszuschliessen\0auszuschließen\0\
Author des\0Autor des\0\
authorisieren\0autorisieren\0\
authorisiert\0autorisiert\0\
Authorisierung*\0Autorisierung*\0\
Authorität\0Autorität\0\
Bügermeister\0Bürgermeister\0\
Babies\0Babys\0\
bafand\0befand\0\
Balett\0Ballett\0\
bassierend\0basierend\0\
Batallion\0Bataillon\0\
Battaillon\0Bataillon\0\
Battallion\0Bataillon\0\
Bauerhöfe\0Bauernhöfe\0\
Bauerhof\0Bauernhof\0\
Bedürfniss\0Bedürfnis\0\
bedeudend\0bedeutend\0\
bedeudende\0bedeutende\0\
bedeudenden\0bedeutenden\0\
bedeudender\0bedeutender\0\
bedeudendes\0bedeutendes\0\
bedeudet\0bedeutet\0\
bedeudete\0bedeutete\0\
bedeutendeste\0bedeutendste\0\
bedeutenste\0bedeutendste\0\
bedeutensten\0bedeutendsten\0\
bedeutenster\0bedeutendster\0\
bedeutenstes\0bedeutendstes\0\
bedeutesten\0bedeutendsten\0\
Bedinung\0Bedingung/Bedienung\0\
beeinflußen\0beeinflussen\0\
Beeinflußung\0Beeinflussung\0\
beeinhalten\0beinhalten\0\
beeinhaltet\0beinhaltet\0\
befindet auf\0befindet sich auf\0\
befindet ein*\0befindet sich ein*\0\
befindet in\0befindet sich in\0\
begang\0beging,begann\0\
beherrbergt\0beherbergt\0\
beherschen\0beherrschen\0\
beherscht\0beherrscht\0\
beherschte\0beherrschte\0\
beidemale\0beide Male\0\
beim dem\0bei dem,beim\0\
beim der\0bei der,beim,bei dem\0\
beindrucken\0beeindrucken\0\
beinflussen\0beeinflussen\0\
beinflusst*\0beeinflusst*\0\
Beipiel*\0Beispiel*\0\
Beispeil*\0Beispiel*\0\
beispielswiese\0beispielsweise\0\
beispielweise\0beispielsweise\0\
Beitag\0Beitrag\0\
bekammen\0bekamen\0\
Bekenntniss\0Bekenntnis\0\
Benefitz\0Benefiz\0\
bennant\0benannt\0\
Bennenung\0Benennung\0\
berücksichtig\0berücksichtigt\0\
berümt\0berühmt\0\
berümte\0berühmte\0\
Berechung\0Berechnung\0\
bereit gehalten\0bereitgehalten\0\
bereit gestellt\0bereitgestellt\0\
bereit hält\0bereithält\0\
bereit stand\0bereitstand\0\
bereit stehen\0bereitstehen\0\
bereit steht\0bereitsteht\0\
bereit stellt\0bereitstellt\0\
bereit zu halten\0bereitzuhalten\0\
bereit zu stellen\0bereitzustellen\0\
Berfung\0Berufung\0\
Berreich\0Bereich\0\
besass\0besaß\0\
besassen\0besaßen\0\
besitzten\0besitzen\0\
Bespiel\0Beispiel\0\
Bestandsteil\0Bestandteil\0\
Bestandtteil\0Bestandteil\0\
bestbezahltest*\0bestbezahlt*\0\
bestimmmt\0bestimmt\0\
bestreitete\0bestritt\0\
Betreung\0Betreuung\0\
Betriebsystem*\0Betriebssystem*\0\
Bevökerung\0Bevölkerung\0\
Beweiß\0Beweis\0\
bezeichent\0bezeichnet\0\
bezeichet\0bezeichnet\0\
Bezeichung*\0Bezeichnung*\0\
Biograpfie\0Biografie\0\
bischen\0bisschen\0\
Bischofsitz\0Bischofssitz\0\
Bisquit\0Biskuit\0\
bloss\0bloß\0\
blosse\0bloße\0\
blossen\0bloßen\0\
blosser\0bloßer\0\
blosses\0bloßes\0\
bombadieren\0bombardieren\0\
bombadiert\0bombardiert\0\
Bombadierung\0Bombardierung\0\
boolsch\0boolesch\0\
brilliant\0brillant\0\
britsch\0britisch\0\
britsche\0britische\0\
britschen\0britischen\0\
britscher\0britischer\0\
britsches\0britisches\0\
Bronzemedaillie*\0Bronzemedaille*\0\
Bronzemedallie*\0Bronzemedaille*\0\
Bundesaussenminister\0Bundesaußenminister\0\
Bundesstrasse\0Bundesstraße\0\
Bundestaat*\0Bundesstaat*\0\
Bundestraße\0Bundesstraße\0\
Bundsandstein*\0Buntsandstein*\0\
byzantisch*\0byzantinisch*\0\
chinesiche\0chinesische\0\
chinesichen\0chinesischen\0\
chinesicher\0chinesischer\0\
Chirugie\0Chirurgie\0\
Chonik\0Chronik\0\
Chonist\0Chronist\0\
chonologisch\0chronologisch\0\
cirka\0zirka,circa\0\
dadruch\0dadurch\0\
daduch\0dadurch\0\
danaben\0daneben\0\
danch\0danach\0\
dannach\0danach\0\
darüberhinaus\0darüber hinaus\0\
daruf\0darauf\0\
darufhin\0daraufhin\0\
das es sich bei\0dass es sich bei\0\
das es sich um\0dass es sich um\0\
dass heißt\0das heißt\0\
dastellt\0darstellt\0\
dazu gehörige*\0dazugehörige*\0\
Debutalbum\0Debütalbum\0\
Definiton\0Definition\0\
definitv\0definitiv\0\
Defintion\0Definition\0\
deligiert\0delegiert\0\
dem Autoren\0dem Autor\0\
dem erstem\0dem ersten\0\
dem europäischem\0dem europäischen\0\
dem französischem\0dem französischen\0\
dem selben\0demselben\0\
dem zweitem\0dem zweiten\0\
den selben\0denselben\0\
denoch\0dennoch\0\
der Niederlanden\0der Niederlande,den Niederlanden\0\
der selbe\0derselbe\0\
der selben\0derselben\0\
der Zeit seines Lebens\0der zeit seines Lebens\0\
derem\0deren\0\
des Autoren\0des Autors\0\
des des\0des\0\
des eines\0eines,des,der eines,dem eines\0\
des Flughafen\0des Flughafens\0\
des Haus\0des Hauses\0\
des Jahre\0des Jahres\0\
des Kloster\0des Klosters\0\
des Names\0des Namens\0\
des Rennes\0des Rennens\0\
des selben\0desselben\0\
des Weitern\0des Weiteren\0\
dessem\0dessen\0\
desshalb\0deshalb\0\
desweiteren\0des Weiteren\0\
desweitern\0des Weiteren\0\
detailiert*\0detailliert*\0\
detalliert\0detailliert\0\
deuten daraufhin\0deuten darauf hin\0\
deutet daraufhin\0deutet darauf hin\0\
dezeit\0derzeit\0\
Dezmber\0Dezember\0\
die Niederlanden\0die Niederlande\0\
die selbe\0dieselbe\0\
die selben\0dieselben\0\
Differentation\0Differentiation\0\
Dikator\0Diktator\0\
Dikatur\0Diktatur\0\
Diphterie\0Diphtherie\0\
Diphtong\0Diphthong\0\
Dirgent\0Dirigent\0\
Discografie\0Diskografie\0\
Discographie\0Diskographie\0\
diskreminieren\0diskriminieren\0\
diskrimierend*\0diskriminierend*\0\
Diskrimierung*\0Diskriminierung*\0\
Diskusion\0Diskussion\0\
Disseration\0Dissertation\0\
Divison*\0Division*\0\
Divsion*\0Division*\0\
Diziplin*\0Disziplin*\0\
Dollmetscher\0Dolmetscher\0\
dort hin\0dorthin\0\
draufhin\0daraufhin\0\
draussen\0draußen\0\
Dreick\0Dreieck\0\
dreissig\0dreißig\0\
dreissiger\0dreißiger\0\
druch\0durch\0\
druchgeführt\0durchgeführt\0\
duch\0durch\0\
duchführen\0durchführen\0\
Duchführung\0Durchführung\0\
duchgeführt\0durchgeführt\0\
Duchschnitt\0Durchschnitt\0\
durch geführt\0durchgeführt\0\
Durchschlagkraft\0Durchschlagskraft\0\
Durchsetztung\0Durchsetzung\0\
durchstossen\0durchstoßen\0\
Durschnitt\0Durchschnitt\0\
durschnittlich\0durchschnittlich\0\
durschnittliche\0durchschnittliche\0\
durschnittlichen\0durchschnittlichen\0\
ebefalls\0ebenfalls\0\
eben dies\0ebendies\0\
eben diese\0ebendiese\0\
eben diesem\0ebendiesem\0\
eben diesen\0ebendiesen\0\
eben dieser\0ebendieser\0\
eben dieses\0ebendieses\0\
ebendso\0ebenso\0\
ebenfall\0ebenfalls\0\
ebenfals\0ebenfalls\0\
Editon\0Edition\0\
Edtion\0Edition\0\
eigenen sich\0eignen sich\0\
eine Millionen\0eine Million\0\
einem eigenem\0einem eigenen\0\
einem französischem\0einem französischen\0\
einem geeignetem\0einem geeigneten\0\
einem grünem\0einem grünen\0\
einem großem\0einem großen\0\
einem gutem\0einem guten\0\
einem weiterem\0einem weiteren\0\
eines des\0eines der\0\
Einflüße\0Einflüsse\0\
Einfuss\0Einfluss\0\
einge\0einige\0\
eingen\0einigen\0\
eingentlich\0eigentlich\0\
einger\0einiger\0\
einges\0einiges\0\
eingesetz\0eingesetzt\0\
eingesetzen\0eingesetzten\0\
einigemal\0einige Mal\0\
einklich\0eigentlich\0\
Einordung\0Einordnung\0\
einschliessen\0einschließen\0\
einschliesslich\0einschließlich\0\
einschliesst\0einschließt\0\
einzelen\0einzelne\0\
einzigste\0einzige\0\
einzigster\0einziger\0\
einzigstes\0einziges\0\
ekklektizistisch\0eklektizistisch\0\
ekstasisch\0ekstatisch\0\
elekrisch\0elektrisch\0\
elekronisch\0elektronisch\0\
eleminieren\0eliminieren\0\
eleminiert\0eliminiert\0\
emigiert\0emigriert\0\
emigiriert\0emigriert\0\
Emmigrant\0Emigrant\0\
Emmigration\0Emigration\0\
emmigriert\0emigriert\0\
emprisch\0empirisch\0\
Emsemble\0Ensemble\0\
endeckt\0entdeckt\0\
endeckte\0entdeckte\0\
Endeckung*\0Entdeckung*\0\
enfernt\0entfernt\0\
enfernte\0entfernte\0\
Enfernung\0Entfernung\0\
Enfernungen\0Entfernungen\0\
engültig\0endgültig\0\
Engeneering\0Engineering\0\
englsich\0englisch\0\
enhält\0enthält\0\
enhalten\0enthalten\0\
Enscheidung\0Entscheidung\0\
enstand\0entstand\0\
enstanden\0entstanden\0\
enstehen\0entstehen\0\
ensteht\0entsteht\0\
Enstehung\0Entstehung\0\
entgültig*\0endgültig*\0\
entgegen gebracht*\0entgegengebracht*\0\
entgegen gesetzt*\0entgegengesetzt*\0\
entgegen kam\0entgegenkam\0\
entgegen nahm\0entgegennahm\0\
entgegen zu gehen\0entgegenzugehen\0\
entgegen zu kommen\0entgegenzukommen\0\
entgegen zu nehmen\0entgegenzunehmen\0\
entgegen zu schleudern\0entgegenzuschleudern\0\
entgegen zu setzen\0entgegenzusetzen\0\
entgegen zu stellen\0entgegenzustellen\0\
entgegen zu treten\0entgegenzutreten\0\
entgegen zu wirken\0entgegenzuwirken\0\
Entgeld\0Entgelt\0\
entlang führt*\0entlangführt*\0\
entlang geführt*\0entlanggeführt*\0\
entprechend\0entsprechend\0\
entprechende\0entsprechende\0\
entprechender\0entsprechender\0\
entsant\0entsandt\0\
entscheidene*\0entscheidende*\0\
entscheident\0entscheidend\0\
entschloß\0entschloss\0\
entspechen*\0entsprechen*\0\
entsprechene\0entsprechende\0\
entsprechenen\0entsprechenden\0\
entstandt\0entstand\0\
enwickelt\0entwickelt\0\
enwickelte\0entwickelte\0\
enwickelten\0entwickelten\0\
enwickelter\0entwickelter\0\
enwickeltes\0entwickeltes\0\
Enwicklung\0Entwicklung\0\
Enwicklungen\0Entwicklungen\0\
er Zeit seines Lebens\0er zeit seines Lebens\0\
ereichen\0erreichen\0\
ereicht\0erreicht\0\
ereichte\0erreichte\0\
Ereignise\0Ereignisse\0\
Ereignisen\0Ereignissen\0\
Ereigniss\0Ereignis\0\
Erfog\0Erfolg\0\
erfogreich\0erfolgreich\0\
erfolgslos\0erfolglos\0\
erfolgsversprechend\0erfolgversprechend\0\
Erfurcht\0Ehrfurcht\0\
Ergebniss\0Ergebnis\0\
Erkentnis\0Erkenntnis\0\
Erkentnisse\0Erkenntnisse\0\
erklährt\0erklärt\0\
ermöglich\0ermöglicht,ermöglichen\0\
erorbert\0erobert\0\
errinnern\0erinnern\0\
errinnert\0erinnert\0\
errreichen\0erreichen\0\
errreicht\0erreicht\0\
errreichte\0erreichte\0\
errrichtet\0errichtet\0\
ersmals\0erstmals\0\
erzeilt\0erzielt\0\
erzeilte\0erzielte\0\
erziehlen\0erzielen\0\
erziehlt\0erzielt\0\
estisch\0estnisch\0\
Ettikett*\0Etikett*\0\
Examplar\0Exemplar\0\
examplarisch\0exemplarisch\0\
exellent\0exzellent\0\
exisitiert\0existiert\0\
Existens\0Existenz\0\
Expediton\0Expedition\0\
experimentiell\0experimentell\0\
Extase\0Ekstase\0\
fälschlicher Weise\0fälschlicherweise\0\
füher*\0früher*,Führer*\0\
für für\0für\0\
Füsse\0Füße\0\
Füst\0Fürst\0\
Fahradtour\0Fahrradtour\0\
familär*\0familiär*\0\
Famile\0Familie\0\
Familen*\0Familien*\0\
Famlie*\0Familie*\0\
Februrar\0Februar\0\
Feburar\0Februar\0\
fern geblieben\0ferngeblieben\0\
fern gehalten\0ferngehalten\0\
fern zu halten\0fernzuhalten\0\
Fersehen\0Fernsehen\0\
Ferseh*\0Fernseh*\0\
fertigestellt\0fertiggestellt\0\
festellen\0feststellen\0\
Festellung\0Feststellung\0\
fidet\0findet\0\
Fiedrich\0Friedrich\0\
Flüße\0Flüsse\0\
Flagschiff\0Flaggschiff\0\
Flektion\0Flexion\0\
fliessen\0fließen\0\
fliesst\0fließt\0\
Fluß\0Fluss\0\
fokusieren\0fokussieren\0\
fokusiert\0fokussiert\0\
Fokusierung\0Fokussierung\0\
Foschung\0Forschung\0\
Fotographie\0Fotografie,Photographie\0\
Fotographien\0Fotografien,Photographien\0\
fotographiert\0fotografiert\0\
fröhnen\0frönen\0\
Frühjar\0Frühjahr\0\
frühre\0frühere\0\
franösisch*\0französisch*\0\
frantösisch*\0französisch*\0\
franzöisch*\0französisch*\0\
französich*\0französisch*\0\
frei gestellt\0freigestellt\0\
Freidrich\0Friedrich\0\
Freimauerei\0Freimaurerei\0\
Fremsprache\0Fremdsprache\0\
Friedenschluss\0Friedensschluss\0\
Friedich\0Friedrich\0\
Frima\0Firma\0\
Fußballstadium\0Fußballstadion\0\
fuer\0für\0\
Fuktion*\0Funktion*\0\
Funier*\0Furnier*\0\
Fuss\0Fuß\0\
Fussball\0Fußball\0\
Fussballer\0Fußballer\0\
Fussballerin\0Fußballerin\0\
Fussballspieler\0Fußballspieler\0\
Fussballspielerin\0Fußballspielerin\0\
Fusse\0Fuße\0\
Güterloh*\0Gütersloh*\0\
gabe es\0gab es\0\
Gallerie\0Galerie\0\
Gallerien\0Galerien\0\
Gallionsfigur\0Galionsfigur\0\
garnicht\0gar nicht\0\
Garnision\0Garnison\0\
Garnision*\0Garnison*\0\
Gebäde\0Gebäude\0\
gebähren\0gebären\0\
Gebäuder\0Gebäude\0\
Gebaüde\0Gebäude\0\
Gebahren\0Gebaren\0\
Gebaude\0Gebäude\0\
gebornen\0geborenen\0\
Gedänk*\0Gedenk*\0\
Gedult\0Geduld\0\
Gefäss\0Gefäß\0\
gegebenfalls\0gegebenenfalls\0\
gegenüber gestellt\0gegenübergestellt\0\
gegen einander\0gegeneinander\0\
gegnüber\0gegenüber\0\
gegn\0gegen\0\
gehöhren\0gehören\0\
gehöhrt*\0gehört*\0\
gekührt\0gekürt\0\
gelanden\0geladen\0\
gemäss\0gemäß\0\
gemeinsammen\0gemeinsamen\0\
gemeisam\0gemeinsam\0\
genant\0genannt\0\
genanten\0genannten\0\
Genaral*\0General*\0\
geniessen\0genießen\0\
gennannt*\0genannt*\0\
gennant*\0genannt*\0\
Gerneral*\0General*\0\
gesäht\0gesät\0\
gesammt\0gesamt\0\
gesammten\0gesamten\0\
gesammter\0gesamter\0\
Gesandschaft*\0Gesandtschaft*\0\
Geschichtschreiber\0Geschichtsschreiber\0\
Geschichtschreibung\0Geschichtsschreibung\0\
geschiet\0geschieht\0\
geschlosssen\0geschlossen\0\
gesetztlich\0gesetzlich\0\
Gesichtpunkt\0Gesichtspunkt\0\
gesponsort\0gesponsert\0\
gesteift\0gestreift\0\
getrennt von einander\0getrennt voneinander\0\
gewan\0gewann\0\
gewissermassen\0gewissermaßen\0\
gewunken\0gewinkt\0\
Ghandi\0Gandhi\0\
giebt\0gibt\0\
Giessen\0Gießen\0\
gleich zu tun\0gleichzutun\0\
gleichbleiben\0gleich bleiben\0\
Gogle\0Google\0\
Goldmedaillie*\0Goldmedaille*\0\
Goldmedallie*\0Goldmedaille*\0\
Gothik\0Gotik\0\
gothisch\0gotisch\0\
größenteils\0größtenteils\0\
gröhlen\0grölen\0\
grösse\0größe\0\
grösser\0größer\0\
grössere\0größere\0\
grösserem\0größerem\0\
grösseren\0größeren\0\
grösserer\0größerer\0\
grösseres\0größeres\0\
grösste\0größte\0\
grössten\0größten\0\
grösstenteils\0größtenteils\0\
grösster\0größter\0\
grösstes\0größtes\0\
Gründstück*\0Grundstück*\0\
Grabmahl\0Grabmal\0\
Gradwanderung\0Gratwanderung\0\
Graftschaft*\0Grafschaft*\0\
Großbritanien\0Großbritannien\0\
Großbrittanien\0Großbritannien\0\
Großbrittannien\0Großbritannien\0\
groeße\0größe\0\
groesse\0größe\0\
Grossaufgebot\0Großaufgebot\0\
Grossbritanien\0Großbritannien\0\
Grossbritannien\0Großbritannien\0\
Grossbrittanien\0Großbritannien\0\
Grossbrittannien\0Großbritannien\0\
grosse\0große\0\
grossem\0großem\0\
grossen\0großen\0\
grossenteils\0großenteils\0\
grosser\0großer\0\
grosses\0großes\0\
Grossteil\0Großteil\0\
grossteils\0großteils\0\
Guerrillakampf\0Guerillakampf\0\
Guiness\0Guinness\0\
Guiseppe\0Giuseppe\0\
Häckchen\0Häkchen\0\
höchst gelegene*\0höchstgelegene*\0\
höherere*\0höhere*\0\
höherwertigere*\0höherwertige*\0\
höhren\0hören,höheren\0\
höhrt\0hört\0\
haetten\0hätten\0\
hahnebüchen\0hanebüchen\0\
Handelschiff\0Handelsschiff\0\
Handies\0Handys\0\
hattte\0hatte,hatten\0\
haupsächlich\0hauptsächlich\0\
Haupstädte\0Hauptstädte\0\
Haupstadt\0Hauptstadt\0\
heiratetet\0heiratet\0\
heiss\0heiß\0\
heisser\0heißer\0\
heisst\0heißt\0\
heraus gebracht\0herausgebracht\0\
herausragenste\0herausragendste\0\
Herausvorderung\0Herausforderung\0\
herraus\0heraus\0\
herrausragend\0herausragend\0\
Herrrschaft\0Herrschaft\0\
Herrrscher\0Herrscher\0\
Herschaft\0Herrschaft\0\
Herscher\0Herrscher\0\
hervor gegangen*\0hervorgegangen*\0\
hervor ging\0hervorging\0\
hervoragen\0hervorragen\0\
hervoragend\0hervorragend\0\
hervorragenste\0hervorragendste\0\
Hierachie\0Hierarchie\0\
hierachisch\0hierarchisch\0\
hiess\0hieß\0\
hinaus gehende*\0hinausgehende*\0\
hingegegen\0hingegen\0\
Hintegrund\0Hintergrund\0\
Hintergund\0Hintergrund\0\
hinterliess\0hinterließ\0\
hinterliessen\0hinterließen\0\
hinweg täuschen\0hinwegtäuschen\0\
hinzu gefügt*\0hinzugefügt*\0\
hinzu gekommen*\0hinzugekommen*\0\
Hobbies\0Hobbys\0\
Hochäuser\0Hochhäuser\0\
Hochaus\0Hochhaus\0\
Hofffnung\0Hoffnung\0\
Hoffung\0Hoffnung\0\
Homage\0Hommage\0\
hunderste*\0hundertste*\0\
idendifiziert\0identifiziert\0\
idenfiziert\0identifiziert\0\
idiopatisch\0idiopathisch\0\
ihrem eigenem\0ihrem eigenen\0\
im besonderen Maße\0in besonderem Maße\0\
im Bezug auf\0in Bezug auf\0\
im dem\0in dem,im\0\
im den\0in den,in dem,ihm den\0\
im der\0in der,im,ihm der\0\
im deutschsprachigem\0im deutschsprachigen\0\
im einem\0in einem\0\
im erstem\0im ersten\0\
im europäischem\0im europäischen\0\
im französischem\0im französischen\0\
im großem\0in großem,im großen\0\
im großen Umfang\0in großem Umfang\0\
im hohen Maße\0in hohem Maße\0\
im seinem\0in seinem\0\
im selbem\0im selben\0\
im weiterem\0im weiteren\0\
im Wesentlichem\0im Wesentlichen\0\
im zweitem\0im zweiten\0\
Imbus\0Inbus\0\
immernoch\0immer noch\0\
immmer\0immer\0\
Impendanz\0Impedanz\0\
in der USA\0in den USA\0\
in englisch\0in Englisch\0\
in Folge\0infolge\0\
in Folge der\0infolge der\0\
in Folge des\0infolge des\0\
in Folge dessen\0infolgedessen,infolge dessen,in dessen Folge\0\
in Folge einer\0infolge einer\0\
in Folge eines\0infolge eines\0\
in Folge von\0infolge von\0\
in mitten\0inmitten\0\
in selben Jahr\0im selben Jahr\0\
in so fern\0insofern\0\
in sofern\0insofern\0\
in wie weit\0inwieweit\0\
in wieweit\0inwieweit\0\
in zunehmenden Maße\0in zunehmendem Maße\0\
inbesondere\0insbesondere\0\
inclusive\0inklusive\0\
indeß\0indes\0\
Independet\0Independent\0\
individiuell\0individuell\0\
Industie\0Industrie\0\
Industriealisierung\0Industrialisierung\0\
inerhalb\0innerhalb\0\
Infantrie\0Infanterie\0\
infiszieren\0infizieren\0\
Ingeneur\0Ingenieur\0\
ingesamt\0insgesamt\0\
Ingredenzien\0Ingredienzien\0\
Inhaltstoff\0Inhaltsstoff\0\
Initation\0Initiation,Imitation\0\
Initative\0Initiative\0\
Initator\0Initiator\0\
Initialie\0Initiale\0\
Initialien\0Initialen\0\
initieren\0initiieren\0\
initiert\0initiiert\0\
Inititative\0Initiative\0\
Iniziative\0Initiative\0\
inne gehabt\0innegehabt\0\
inne haben\0innehaben\0\
inne hat\0innehat\0\
inne hatte\0innehatte\0\
inne hatten\0innehatten\0\
Innenaustattung\0Innenausstattung\0\
innnerhalb\0innerhalb\0\
Insbruck\0Innsbruck\0\
insgeamt\0insgesamt\0\
insgesammt\0insgesamt\0\
Insitut\0Institut\0\
Insitution\0Institution\0\
instandgehalten\0instand gehalten,in Stand gehalten\0\
instandgesetzt\0instand gesetzt,in Stand gesetzt\0\
instandhalten\0instand halten,in Stand halten\0\
instandsetzen\0instand setzen,in Stand setzen\0\
instandzusetzen\0instand zu setzen,in Stand zu setzen\0\
Instituion\0Institution\0\
Instiut\0Institut\0\
Instiution\0Institution\0\
Instutition*\0Institution*\0\
inszinieren\0inszenieren\0\
Inszinierung\0Inszenierung\0\
integiert\0integriert\0\
intelektuell*\0intellektuell*\0\
intenational\0international\0\
intepretiert\0interpretiert\0\
Interese\0Interesse\0\
interesiert\0interessiert\0\
Intergration\0Integration\0\
intergriert\0integriert\0\
Internetpräsens\0Internetpräsenz\0\
interresiert\0interessiert\0\
Interresse\0Interesse\0\
interressiert\0interessiert\0\
Intiative\0Initiative\0\
intressiert\0interessiert\0\
Intrument*\0Instrument*\0\
Inverstor\0Investor\0\
inwischen\0inzwischen\0\
irgend ein\0irgendein\0\
irgend eine\0irgendeine\0\
irgend einem\0irgendeinem\0\
irgend einen\0irgendeinen\0\
irgend einer\0irgendeiner\0\
irgend eines\0irgendeines\0\
irgentwie\0irgendwie\0\
irrtümlicher Weise\0irrtümlicherweise\0\
ist meis\0ist meist\0\
ist meisten\0ist meistens\0\
italenisch\0italienisch\0\
italiensch\0italienisch\0\
italiensich\0italienisch\0\
Jägerbatallion\0Jägerbataillon\0\
Jäner\0Jänner\0\
Jahhundert\0Jahrhundert\0\
Jahhunderte\0Jahrhunderte\0\
Jahhunderts\0Jahrhunderts\0\
Jahrhudert\0Jahrhundert\0\
Jahrhunder\0Jahrhundert\0\
Jahrundert\0Jahrhundert\0\
Jahrunderte\0Jahrhunderte\0\
Jahrunderts\0Jahrhunderts\0\
Jahrzent\0Jahrzehnt\0\
Jahrzente\0Jahrzehnte\0\
Jahundert\0Jahrhundert\0\
Jahunderte\0Jahrhunderte\0\
Jahunderts\0Jahrhunderts\0\
Janur\0Januar\0\
Jarh\0Jahr\0\
Jarhundert\0Jahrhundert\0\
Jarhunderte\0Jahrhunderte\0\
Jarhunderts\0Jahrhunderts\0\
jdoch\0jedoch\0\
jedch\0jedoch\0\
jeoch\0jedoch\0\
jeodch\0jedoch\0\
jeweil\0jeweils\0\
jeweis\0jeweils\0\
Jounalist\0Journalist\0\
Jubiliäum\0Jubiläum\0\
Jungend*\0Jugend*\0\
Justitz\0Justiz\0\
Könföderierte\0Konföderierte\0\
könglich\0königlich\0\
Köngreich\0Königreich\0\
Königsreich\0Königreich\0\
Königstum\0Königtum\0\
könnnen\0können,Können\0\
Kabaret\0Kabarett\0\
Kaiserlautern\0Kaiserslautern\0\
Kandidad\0Kandidat\0\
Kanditat\0Kandidat\0\
Kappelle\0Kapelle\0\
Karierre\0Karriere\0\
Karrikaturist\0Karikaturist\0\
karrikieren\0karikieren\0\
Kasette*\0Kassette*\0\
kathegorisch\0kategorisch\0\
Kenntnise\0Kenntnis\0\
Kenntniss\0Kenntnis\0\
Kennzeichnug\0Kennzeichnung\0\
Kentnis\0Kenntnis\0\
Kentnisse\0Kenntnisse\0\
Kirchtum\0Kirchturm\0\
klassich\0klassisch\0\
klassiche\0klassische\0\
klassichen\0klassischen\0\
klassicher\0klassischer\0\
Klink\0Klinik\0\
km2\0km²\0\
kmh\0km/h\0\
Kofession*\0Konfession*\0\
Kollission*\0Kollision*\0\
Kollonade\0Kolonnade\0\
Komandant\0Kommandant\0\
Komandanten\0Kommandanten\0\
Komando\0Kommando\0\
Komandos\0Kommandos\0\
komerziell\0kommerziell\0\
Komissar\0Kommissar\0\
Komissariat\0Kommissariat\0\
komissarisch\0kommissarisch\0\
Komission\0Kommission\0\
komlett\0komplett\0\
Kommilitionen\0Kommilitonen\0\
Kommision\0Kommission\0\
Kommitee\0Komitee\0\
Kommittee\0Komitee\0\
kommmen\0kommen\0\
Kommunkation\0Kommunikation\0\
Kompentenz\0Kompetenz\0\
Konförderierte\0Konföderierte\0\
Konkurenz*\0Konkurrenz*\0\
konkurieren*\0konkurrieren*\0\
konkuriert*\0konkurriert*\0\
Konservationslexikon\0Konversationslexikon\0\
Kontak\0Kontakt\0\
konte\0konnte\0\
Kontigent*\0Kontingent*\0\
konventionnell\0konventionell\0\
korregieren\0korrigieren\0\
korregiert\0korrigiert\0\
Krankeit*\0Krankheit*\0\
Krankenaus\0Krankenhaus\0\
Kreuzug*\0Kreuzung*,Kreuzzug*\0\
Kriche\0Kirche\0\
Kriegschiff\0Kriegsschiff\0\
kummulieren\0kumulieren\0\
Kunsstoff*\0Kunststoff*\0\
Kunstaustellung*\0Kunstausstellung*\0\
Kunstoff\0Kunststoff\0\
Kunstoffe\0Kunststoffe\0\
Kurfüst*\0Kurfürst*\0\
kurzeitig*\0kurzzeitig*\0\
läd\0lädt\0\
läst\0lässt\0\
Landesaustellung\0Landesausstellung\0\
Landesprache\0Landessprache\0\
Landwirschaft\0Landwirtschaft\0\
landwirschaftlich\0landwirtschaftlich\0\
langläufig\0landläufig\0\
Lapalie\0Lappalie\0\
Lassithi\0Lasithi\0\
lateinsch\0lateinisch\0\
lateinsche\0lateinische\0\
lateinschen\0lateinischen\0\
lateinscher\0lateinischer\0\
lateinsches\0lateinisches\0\
Lebenstil\0Lebensstil\0\
Lebenweise\0Lebensweise\0\
legänder\0legendär\0\
Leibzig\0Leipzig\0\
Leichathlet*\0Leichtathlet*\0\
Leichnahm\0Leichnam\0\
letze\0letzte\0\
letzem\0letztem\0\
letzen\0letzten\0\
letzendlich\0letztendlich\0\
letzer\0letzter\0\
letzere\0letztere\0\
letzerem\0letzterem\0\
letzeren\0letzteren\0\
letzerer\0letzterer\0\
letzeres\0letzteres\0\
letzes\0letztes\0\
letzlich\0letztlich\0\
letztenendes\0letzten Endes\0\
Lexikas\0Lexika\0\
Liason\0Liaison\0\
ließt\0er/sie/es liest; ließ; fließt\0\
liess\0ließ\0\
liesse\0ließe\0\
liessen\0ließen\0\
Lilliputaner\0Liliputaner\0\
literaisch\0literarisch\0\
literatisch\0literarisch\0\
lizensieren\0lizenzieren\0\
lizensiert\0lizenziert\0\
lizensierte\0lizenzierte\0\
lizensiertem\0lizenziertem\0\
lizensierten\0lizenzierten\0\
lizensierter\0lizenzierter\0\
lizensiertes\0lizenziertes\0\
Lizensierung\0Lizenzierung\0\
los zu werden\0loszuwerden\0\
Louisana\0Louisiana\0\
Lousiana\0Louisiana\0\
Luwig\0Ludwig\0\
Lybien\0Libyen\0\
lybisch\0libysch\0\
lybische\0libysche\0\
lybischem\0libyschem\0\
lybischen\0libyschen\0\
lybischer\0libyscher\0\
lybisches\0libysches\0\
Märtyrium\0Martyrium\0\
mässig\0mäßig\0\
mässige\0mäßige\0\
mässigem\0mäßigem\0\
mässigen\0mäßigen\0\
mässiger\0mäßiger\0\
mässiges\0mäßiges\0\
möglicht\0möglich,möglichst\0\
machmal\0manchmal\0\
Manhatan\0Manhattan\0\
Manhatta\0Manhattan\0\
Manhatten\0Manhattan\0\
Manhetten\0Manhattan\0\
Manmschaft\0Mannschaft\0\
Mannöver\0Manöver\0\
Mannhattan\0Manhattan\0\
Mannschaf\0Mannschaft\0\
Mannschaftt\0Mannschaft\0\
Mannshcaft\0Mannschaft\0\
Mansardach\0Mansarddach\0\
Mansardendach\0Mansarddach\0\
Manschaft\0Mannschaft\0\
Mansnchaften\0Mannschaft\0\
Manssarddach\0Mansarddach\0\
marrokanisch*\0marokkanisch*\0\
marrokkanisch*\0marokkanisch*\0\
Marrokko\0Marokko\0\
Marroko\0Marokko\0\
Marylin\0meist Marilyn\0\
Marytrium\0Martyrium\0\
Maschiene\0Maschine\0\
Maschienen\0Maschinen\0\
Mass\0Maß\0\
Massgabe\0Maßgabe\0\
Massgaben\0Maßgaben\0\
massgebend\0maßgebend\0\
massgebende\0maßgebende\0\
massgebendem\0maßgebendem\0\
massgebenden\0maßgebenden\0\
massgebender\0maßgebender\0\
massgebendes\0maßgebendes\0\
massgeblich\0maßgeblich\0\
massgebliche\0maßgebliche\0\
massgeblichem\0maßgeblichem\0\
massgeblichen\0maßgeblichen\0\
massgeblicher\0maßgeblicher\0\
massgebliches\0maßgebliches\0\
masslos\0maßlos\0\
masslose\0maßlose\0\
masslosen\0maßlosen\0\
massloser\0maßloser\0\
massloses\0maßloses\0\
Massnahme\0Maßnahme\0\
Massnahmen\0Maßnahmen\0\
Matraze\0Matratze\0\
Matritze\0Matrize,Matrix\0\
Maximillian\0meist Maximilian\0\
Meßgerät\0Messgerät\0\
Meßgeräte\0Messgeräte\0\
Meßsystem\0Messsystem\0\
Medailie\0Medaille\0\
Medaillie\0Medaille\0\
Medailliengewinner\0Medaillengewinner\0\
Medailliengewinnerin\0Medaillengewinnerin\0\
Medallie\0Medaille\0\
Medalliengewinner\0Medaillengewinner\0\
Medalliengewinnerin\0Medaillengewinnerin\0\
medizinsch\0medizinisch\0\
medizisch\0medizinisch\0\
medizische\0medizinische\0\
medizischem\0medizinischem\0\
medizischen\0medizinischen\0\
medizischer\0medizinischer\0\
medizisches\0medizinisches\0\
Meerespiegel\0Meeresspiegel\0\
Meeresspegel\0Meeresspiegel\0\
mehere\0mehrere\0\
meheren\0mehreren\0\
meherer\0mehrerer\0\
mehre\0meist mehrere\0\
mehren\0gelegentlich mehreren\0\
mehrer\0häufig mehrerer,mehrere\0\
mehrerere\0mehrere\0\
mehrtätige\0mehrtägige\0\
meißt\0meist\0\
meißten\0meisten\0\
meißtens\0meistens\0\
meisst\0meist\0\
meist gelesene*\0meistgelesene*\0\
meist gesehene*\0meistgesehene*\0\
meist gesuchte*\0meistgesuchte*\0\
meistbesuchtesten\0meistbesuchten\0\
meits\0meist\0\
mengemässig\0mengenmäßig\0\
mengenmässig\0mengenmäßig\0\
Mensche\0Menschen\0\
Menscheit\0Menschheit\0\
Menschens\0Menschen\0\
Messystem\0Messsystem\0\
Metallegierung\0Metalllegierung\0\
Metereologe\0Meteorologe\0\
Metereologie\0Meteorologie\0\
metereologisch\0meteorologisch\0\
Meterologie\0Meteorologie\0\
meterologisch\0meteorologisch\0\
Mettal\0Metall\0\
mhd\0mittelhochdeutsch\0\
Micheal\0meist Michael\0\
Miglied\0Mitglied\0\
Milionen\0Millionen\0\
Militärdikatur\0Militärdiktatur\0\
Millarde\0Milliarde\0\
Millarden*\0Milliarden*\0\
Millenium\0Millennium\0\
Millione\0Millionen\0\
Millitär\0Militär\0\
millitärisch\0militärisch\0\
Millon\0Million\0\
Millonen\0Millionen\0\
Miltär\0Militär\0\
miltärisch\0militärisch\0\
Miltitär\0Militär\0\
miltitärisch\0militärisch\0\
minimalste\0minimale\0\
minimalster\0minimaler\0\
minimalstes\0minimales\0\
Ministerpäsident\0Ministerpräsident\0\
mit einander\0miteinander\0\
mit einen\0mit einem\0\
mit samt\0mitsamt\0\
mit zunehmenden Alter\0mit zunehmendem Alter\0\
Mitgleid\0Mitglied\0\
mitlerweile\0mittlerweile\0\
Mitlgiled\0Mitglied\0\
Mitlied\0Mitglied\0\
Mittelater\0Mittelalter\0\
mittelaterlich\0mittelalterlich\0\
mittelständige\0mittelständische\0\
mittelständigen\0mittelständischen\0\
mittelständiger\0mittelständischer\0\
mittelständiges\0mittelständisches\0\
Mitteralter\0Mittelalter\0\
mitteralterlich\0mittelalterlich\0\
Mitterand\0Mitterrand\0\
Mittglied\0Mitglied\0\
mittlerweilen\0mittlerweile\0\
Mittschnitt\0Mitschnitt\0\
mnachmal\0manchmal\0\
Mobiletelefon\0Mobiltelefon\0\
moeglich\0möglich\0\
moegliche\0mögliche\0\
moeglichen\0möglichen\0\
moeglicher\0möglicher\0\
moegliches\0mögliches\0\
mordern\0modern\0\
morderne\0moderne\0\
mordernen\0modernen\0\
morderner\0moderner\0\
mordernes\0modernes\0\
morgends\0morgens\0\
morgentlich*\0morgendlich*\0\
muß\0muss\0\
mußte\0musste\0\
mußten\0mussten\0\
Museeum\0Museum\0\
mutmasslich\0mutmaßlich\0\
mutmassliche\0mutmaßliche\0\
mutmasslichem\0mutmaßlichem\0\
mutmasslichen\0mutmaßlichen\0\
mutmasslicher\0mutmaßlicher\0\
mutmassliches\0mutmaßliches\0\
nächst gelegene*\0nächstgelegene*\0\
nächst größere*\0nächstgrößere*\0\
nächst höhere*\0nächsthöhere*\0\
nächst kleinere*\0nächstkleinere*\0\
nächst niedrigere*\0nächstniedrigere*\0\
nächst tiefere*\0nächsttiefere*\0\
nähmlich\0nämlich\0\
nördöstlich*\0nordöstlich*\0\
nördwestlich*\0nordwestlich*\0\
nachdem Krieg\0nach dem Krieg\0\
Nachkommens\0Nachkommen\0\
Nahaufname\0Nahaufnahme\0\
nahegelegenste\0nächstgelegene\0\
naheste\0nächste\0\
nahesten\0nächsten\0\
namenlich\0namentlich\0\
namenslos\0namenlos\0\
Namne\0Namen\0\
narzistisch\0narzisstisch\0\
Natiomnal*\0National*\0\
Nazionalsoz*\0Nationalsoz*\0\
nciht\0nicht\0\
Nervösität\0Nervosität\0\
nich\0nicht\0\
niedersächisch\0niedersächsisch\0\
niedersächsiche\0niedersächsische\0\
niedersächsichen\0niedersächsischen\0\
niedrieg\0niedrig\0\
Niesche\0Nische\0\
nihct\0nicht\0\
nix\0nichts\0\
nocheinmal\0noch einmal\0\
nordeutsch\0norddeutsch\0\
Nordeutschland\0Norddeutschland\0\
nordlich\0nördlich\0\
normanisch*\0normannisch*\0\
notwenig*\0notwendig*\0\
numehr\0nunmehr\0\
Numerus Clausus\0Numerus clausus\0\
objekiv\0objektiv\0\
obrige\0obige\0\
obrigen\0obigen\0\
obriger\0obiger\0\
offizell*\0offiziell*\0\
Offizer\0Offizier\0\
offiziel\0offiziell\0\
offiziele*\0offizielle*\0\
offziell\0offiziell\0\
offzielle\0offizielle\0\
ofiziell\0offiziell\0\
Olympiamedaillie*\0Olympiamedaille*\0\
Olympiamedallie*\0Olympiamedaille*\0\
Olympische Bronzemedaille\0olympische Bronzemedaille\0\
Olympische Goldmedaille\0olympische Goldmedaille\0\
Olympische Silbermedaille\0olympische Silbermedaille\0\
Omlett\0Omelett\0\
on Bord\0an Bord\0\
optimalste\0optimale\0\
optimalster\0optimaler\0\
optimalstes\0optimales\0\
Ordnug\0Ordnung\0\
Ordung\0Ordnung\0\
organisert\0organisiert\0\
Organistion\0Organisation\0\
Organsiation\0Organisation\0\
organsich\0organisch\0\
Organsisation\0Organisation\0\
Orgeon\0Oregon\0\
orginal\0original\0\
orginale\0originale\0\
orginalen\0originalen\0\
orginell\0originell\0\
orignal\0original\0\
orignell\0originell\0\
Orsteil\0Ortsteil\0\
Orsteile\0Ortsteile\0\
Ortteil\0Ortsteil\0\
ouml\0Ö/ö\0\
Overtüre\0Ouvertüre\0\
Päsident\0Präsident\0\
Packet\0Paket\0\
palästinesisch\0palästinensisch\0\
Palete\0Palette\0\
Paleten\0Paletten\0\
Pallete\0Palette\0\
Palleten\0Paletten\0\
Pallette\0Palette\0\
Palletten\0Paletten\0\
paralell\0parallel\0\
Parcour\0Parcours\0\
parralel\0parallel\0\
parrallel\0parallel\0\
patroullieren\0patrouillieren\0\
patroulliert\0patrouilliert\0\
Pavillion\0Pavillon\0\
Peleponnes*\0Peloponnes*\0\
Pepperoni\0Peperoni\0\
perönlich*\0persönlich*\0\
Perlmut\0Perlmutt\0\
persöhnlich*\0persönlich*\0\
Persönlichleit\0Persönlichkeit\0\
Philantrop*\0Philanthrop*\0\
Philipinen\0Philippinen\0\
Philipinisch\0Philippinisch\0\
philipinischer\0philippinischer\0\
Philippienen\0Philippinen\0\
Philisoph\0Philosoph\0\
Philisophie\0Philosophie\0\
philisophisch\0philosophisch\0\
Phillipinen\0Philippinen\0\
Philosopie\0Philosophie\0\
Philosph\0Philosoph\0\
Philosphie\0Philosophie\0\
philosphisch\0philosophisch\0\
Philsophie\0Philosophie\0\
philsophisch\0philosophisch\0\
photografiert\0fotografiert,photographiert\0\
piktoresk\0pittoresk\0\
Planze\0Pflanze\0\
Planzen*\0Pflanzen*\0\
Politk\0Politik\0\
Politker\0Politiker\0\
politsch\0politisch\0\
politsche\0politische\0\
politschen\0politischen\0\
politscher\0politischer\0\
politsches\0politisches\0\
poltisch*\0politisch*\0\
portugiesich*\0portugiesisch*\0\
Positon\0Position\0\
postiv\0positiv\0\
prinzipell*\0prinzipiell*\0\
Prinzipen\0Prinzipien\0\
Priveleg\0Privileg\0\
priveligiert\0privilegiert\0\
Priviligien*\0Privilegien*\0\
priviligiert\0privilegiert\0\
Progrom\0Pogrom\0\
projezieren\0projizieren\0\
projeziert\0projiziert\0\
Prophezeihung*\0Prophezeiung*\0\
Provinzhaupstadt\0Provinzhauptstadt\0\
Prozeße\0Prozesse\0\
Psychatrie\0Psychiatrie\0\
pysikalisch\0physikalisch\0\
Quattrologie\0Tetralogie\0\
Rückgrad\0Rückgrat\0\
Rückrad\0Rückgrat\0\
Rückrat\0Rückgrat\0\
Ralley\0Rallye\0\
Ralleyfahrer\0Rallyefahrer\0\
rechlich\0rechtlich\0\
Rechtsprache\0Rechtssprache\0\
Rechtspruch\0Rechtsspruch\0\
Rechtssprechung\0Rechtsprechung\0\
Rechtstaat\0Rechtsstaat\0\
rechtstaatlich\0rechtsstaatlich\0\
rechtwinklich\0rechtwinklig\0\
rechtwinkling\0rechtwinklig\0\
rechzeitig\0rechtzeitig\0\
Reeling\0Reling\0\
Reflektion\0Reflexion\0\
regelmässig\0regelmäßig\0\
regelmässige\0regelmäßige\0\
regelmässigen\0regelmäßigen\0\
regelmässiger\0regelmäßiger\0\
regelmässiges\0regelmäßiges\0\
Reichtags*\0Reichstags*\0\
relgiös\0religiös\0\
Relgion*\0Religion*\0\
reliösen\0religiösen\0\
religös\0religiös\0\
religösen\0religiösen\0\
Religiösität\0Religiosität\0\
Religon\0Religion\0\
Religonen\0Religionen\0\
Relion\0Religion\0\
Remineszenz\0Reminiszenz\0\
Rendevous\0Rendezvous\0\
Rennaisance\0Renaissance\0\
Rennaissance\0Renaissance\0\
Renomee\0Renommee\0\
renomiert\0renommiert\0\
Renomme\0Renommee\0\
repäsentieren\0repräsentieren\0\
repäsentiert\0repräsentiert\0\
Reperatur\0Reparatur\0\
Resourcen\0Ressourcen\0\
Rhytmen\0Rhythmen\0\
rhytmisch\0rhythmisch\0\
rhytmische\0rhythmische\0\
Rhytmus\0Rhythmus\0\
Richtline\0Richtlinie\0\
Richung\0Richtung\0\
rigde\0ridge\0\
rihgt\0right\0\
Riskio\0Risiko\0\
Risko\0Risiko\0\
Rossevelt\0Roosevelt\0\
russich\0russisch\0\
russiche\0russische\0\
russichen\0russischen\0\
russicher\0russischer\0\
russsich\0russisch\0\
russsisch\0russisch\0\
russsische\0russische\0\
russsischen\0russischen\0\
Rythmen\0Rhythmen\0\
rythmisch\0rhythmisch\0\
rythmische\0rhythmische\0\
Rythmus\0Rhythmus\0\
sächisch\0sächsisch\0\
sächsich\0sächsisch\0\
sächsiche\0sächsische\0\
sächsichen\0sächsischen\0\
S-Bahnstation\0S-Bahn-Station\0\
Santiago de Compostella\0Santiago de Compostela\0\
Sarkopharg\0Sarkophag\0\
sassen\0saßen\0\
satzungsgemäss\0satzungsgemäß\0\
schafte\0schaffte\0\
Schaupiel*\0Schauspiel*\0\
Scheiz\0Schweiz\0\
schillernste*\0schillerndste*\0\
schliessen\0schließen\0\
schliesslich\0schließlich\0\
schliesst\0schließt\0\
Schrifsteller*\0Schriftsteller*\0\
Schriftseller\0Schriftsteller\0\
schweizer\0Schweizer\0\
seemänisch\0seemännisch\0\
Seeman\0Seemann\0\
Sehenwürdigkeit\0Sehenswürdigkeit\0\
Sehenwürdigkeiten\0Sehenswürdigkeiten\0\
sehenwert\0sehenswert\0\
seinem eigenem\0seinem eigenen\0\
seit dem\0seitdem\0\
seit dem die\0seitdem die\0\
seit dem ein\0seitdem ein\0\
seit dem hat\0seitdem hat\0\
seit dem ist\0seitdem ist\0\
seit dem war\0seitdem war\0\
seperat\0separat\0\
seperate\0separate\0\
seperatem\0separatem\0\
seperaten\0separaten\0\
Seperation\0Separation\0\
Seperatist*\0Separatist*\0\
Septmber\0September\0\
Septmeber\0September\0\
Seriösität\0Seriosität\0\
sich er sich\0er sich\0\
sicher gestellt\0sichergestellt\0\
sicher stellen\0sicherstellen\0\
sicher stellt*\0sicherstellt*\0\
sicher zu stellen\0sicherzustellen\0\
sie Zeit ihres Lebens\0sie zeit ihres Lebens\0\
Silbermedaillie*\0Silbermedaille*\0\
Silbermedallie*\0Silbermedaille*\0\
Siluette\0Silhouette\0\
sinvoll\0sinnvoll\0\
Situtation\0Situation\0\
Skagerak\0Skagerrak\0\
so das der\0so dass der\0\
so das die\0so dass die\0\
so das er\0so dass er\0\
so das sie\0so dass sie\0\
sobald als möglich\0so bald als möglich\0\
sobald wie möglich\0so bald wie möglich\0\
sodaß\0sodass,so dass\0\
sodas\0sodass,so dass\0\
sogenante\0sogenannte\0\
sogenanten\0sogenannten\0\
sonder\0sondern\0\
Souveranität\0Souveränität\0\
soweit wie\0so weit wie\0\
Sowietunion\0Sowjetunion\0\
spezialiseren\0spezialisieren\0\
spezialisert*\0spezialisiert*\0\
speziel\0speziell\0\
sponsorte\0sponserte\0\
Spritualität\0Spiritualität\0\
sprituell\0spirituell\0\
Stömung\0Strömung\0\
stösst\0stößt\0\
Staatstreich\0Staatsstreich\0\
Stadbild\0Stadtbild\0\
Staddteil\0Stadtteil\0\
Stadteil\0Stadtteil\0\
Stadteile\0Stadtteile\0\
Stadteilen\0Stadtteilen\0\
Stadteils\0Stadtteils\0\
Standart\0Standard\0\
Standarts\0Standards\0\
statt fand\0stattfand\0\
statt finden\0stattfinden\0\
statt findet\0stattfindet\0\
statt gegeben\0stattgegeben\0\
Stehgreif\0Stegreif\0\
stellverteten\0stellvertreten\0\
Stellverteter\0Stellvertreter\0\
stiess\0stieß\0\
Stimmulation\0Stimulation\0\
Stoss\0Stoß\0\
stossen\0stoßen\0\
Stossfänger\0Stoßfänger\0\
Stossstange\0Stoßstange\0\
Strasse\0Straße\0\
strukur*\0struktur*\0\
subsummieren\0subsumieren\0\
subsummiert\0subsumiert\0\
sumieren\0summieren\0\
sumiert\0summiert\0\
svw\0svw., bzw., so viel wie\0\
symetrisch\0symmetrisch\0\
symphatisiert\0sympathisiert\0\
Synomym\0Synonym\0\
Synomyn\0Synonym\0\
Syphon\0Siphon\0\
Sytem\0System\0\
Sytematik\0Systematik\0\
sytematisch\0systematisch\0\
Tag- und Nachtgleiche\0Tagundnachtgleiche,Tag-und-Nacht-Gleiche\0\
Taiwanese\0Taiwaner\0\
Taiwanesen\0Taiwaner\0\
tasächlich\0tatsächlich\0\
tatächlich\0tatsächlich\0\
Teakwondo\0Taekwondo\0\
teiweise\0teilweise\0\
Temparatur\0Temperatur\0\
tendentiell*\0tendenziell*\0\
Terasse\0Terrasse\0\
Terassen\0Terrassen\0\
Terrabyte\0Terabyte\0\
Tocher\0Tochter\0\
Tolleranz\0Toleranz\0\
tollerieren\0tolerieren\0\
tolleriert\0toleriert\0\
Tradion*\0Tradition*\0\
traditionel\0traditionell\0\
Traditon*\0Tradition*\0\
Tradtion*\0Tradition*\0\
Trainig*\0Training*\0\
Transskript\0Transkript\0\
Triologie\0Trilogie\0\
Triptichon\0Triptychon\0\
Triumpf\0Triumph\0\
trotzdessen\0trotzdem\0\
trozdem\0trotzdem\0\
Tryptichon\0Triptychon\0\
Tryptychon\0Triptychon\0\
Tunier\0Turnier\0\
Turismus\0Tourismus\0\
Turist\0Tourist\0\
U-Bahnnetz\0U-Bahn-Netz\0\
U-Bahnstation\0U-Bahn-Station\0\
U-Bahntunnel\0U-Bahn-Tunnel\0\
U-Bootkrieg\0U-Boot-Krieg\0\
umbennant\0umbenannt\0\
umbennen\0umbenennen\0\
umbennenen\0umbenennen\0\
umbennennen\0umbenennen\0\
Umbennennung\0Umbenennung\0\
Umbennenung\0Umbenennung\0\
Umbennung\0Umbenennung,Umnennung\0\
umd\0und,um\0\
Umgangsprache\0Umgangssprache\0\
umgangsprachlich\0umgangssprachlich\0\
umgangsprachliche\0umgangssprachliche\0\
umgangsprachlicher\0umgangssprachlicher\0\
umgenannt\0umbenannt\0\
umittelbar\0unmittelbar\0\
umstrittend*\0umstritten*\0\
umzubennen\0umzubenennen,umzunennen\0\
unabhängig von einander\0unabhängig voneinander\0\
Unabhängikeit\0Unabhängigkeit\0\
Unabhängkeit\0Unabhängigkeit\0\
unabhänig\0unabhängig\0\
Unabhänigkeit\0Unabhängigkeit\0\
unauthorisiert\0unautorisiert\0\
unbenannt wurde\0umbenannt wurde\0\
und sowie\0und/sowie\0\
und und\0und\0\
Unfang\0Umfang\0\
ungekehrt\0umgekehrt\0\
Univerität\0Universität\0\
Universiät\0Universität\0\
Universtät\0Universität\0\
Universtität\0Universität\0\
unsymetrisch\0unsymmetrisch\0\
unteranderem\0unter anderem\0\
Untergund\0Untergrund\0\
Untericht\0Unterricht\0\
unterichtet\0unterrichtet\0\
unteriridisch\0unterirdisch\0\
Unternehmes*\0Unternehmens*\0\
Unternehms*\0Unternehmens*\0\
unterstüzt\0unterstützt\0\
Unterstüzung\0Unterstützung\0\
Unversität\0Universität\0\
unwegbar\0unwägbar,unwegsam\0\
urprünglich*\0ursprünglich*\0\
Urprung\0Ursprung\0\
urspünglich*\0ursprünglich*\0\
Ursurpator\0Usurpator\0\
us-amerikanischen\0US-amerikanischen,amerikanischen\0\
usprünglich*\0ursprünglich*\0\
variert\0variiert\0\
varrieren\0variieren\0\
Vehrkehr*\0Verkehr*\0\
Vekehr*\0Verkehr*\0\
venezuelanisch*\0venezolanisch*\0\
venizianisch*\0venezianisch*\0\
veröffendlicht\0veröffentlicht\0\
Veröffendlichung\0Veröffentlichung\0\
veröffentlich\0veröffentlicht\0\
verabeitet\0verarbeitet\0\
Verabeitung*\0Verarbeitung*\0\
veraltert*\0veraltet*\0\
verantworlich*\0verantwortlich*\0\
Veranwtortung\0Verantwortung\0\
Verbauch*\0Verbrauch*\0\
verbeitet*\0verbreitet*\0\
Verbeitung*\0Verbreitung*\0\
verbreiteste*\0verbreitetste*\0\
verbreiteteste*\0verbreitetste*\0\
vereingt*\0vereinigt*\0\
vereiningt\0vereinigt\0\
vergößert*\0vergrößert*\0\
Vergößerung\0Vergrößerung\0\
vergleichweise\0vergleichsweise\0\
vergrössern\0vergrößern\0\
vergrössert\0vergrößert\0\
vergrösserte\0vergrößerte\0\
vergrösserten\0vergrößerten\0\
vergrösserter\0vergrößerter\0\
Vergrösserung\0Vergrößerung\0\
verhältnismässig\0verhältnismäßig\0\
verhaeltnismaessig\0verhältnismäßig\0\
verheiratetet\0verheiratet\0\
verkündetet\0verkündet\0\
verliess\0verließ\0\
verplichtet\0verpflichtet\0\
verschiedende*\0verschiedene*\0\
verschiedendste*\0verschiedenste*\0\
Verschleiss\0Verschleiß\0\
verschohnen\0verschonen\0\
verspühren\0verspüren\0\
verspührt\0verspürt\0\
Verständis\0Verständnis\0\
Vertäge\0Verträge\0\
vertaglich\0vertraglich\0\
Verteidung\0Verteidigung\0\
Verwaltungsitz\0Verwaltungssitz\0\
Verwandschaft\0Verwandtschaft\0\
verwandschaftlich*\0verwandtschaftlich*\0\
Veträge\0Verträge\0\
Vetrag\0Vertrag\0\
vetraglich\0vertraglich\0\
vetraut\0vertraut\0\
vieleicht\0vielleicht\0\
vom Autoren\0vom Autor\0\
vom dem\0von dem,vom\0\
vom der\0von der,vom,der\0\
von einander\0voneinander\0\
von einander entfernt\0voneinander entfernt\0\
von einander getrennt\0voneinander getrennt\0\
von einander unterscheiden\0voneinander unterscheiden\0\
von einander unterschieden\0voneinander unterschieden\0\
von einander zu\0voneinander zu\0\
von nöten\0vonnöten,z. B. vonnöten sein\0\
von statten\0vonstatten\0\
von von\0von\0\
vor allen in\0vor allem in\0\
vorallem\0vor allem\0\
vorallen\0vor allem\0\
voran bringen\0voranbringen\0\
voran gegangen*\0vorangegangen*\0\
voran zu bringen\0voranzubringen\0\
voran zu treiben\0voranzutreiben\0\
Vorang\0Vorrang\0\
vorangig\0vorrangig\0\
voraus gegangen*\0vorausgegangen*\0\
Vorausetzung\0Voraussetzung\0\
Vorausetzungen\0Voraussetzungen\0\
vorausichtlich\0voraussichtlich\0\
Vorfahrens\0Vorfahren\0\
Vorgesetze\0Vorgesetzte\0\
vorkommene\0vorkommende\0\
Vormachtsstellung\0Vormachtstellung\0\
vorrüber*\0vorüber*\0\
vorranging\0vorrangig\0\
vorraus*\0voraus*\0\
vorweg genommen*\0vorweggenommen*\0\
währe\0wäre\0\
währendessen\0währenddessen\0\
wärend\0während\0\
Würtemberg\0Württemberg\0\
würtembergische\0württembergische\0\
wachesen\0wachsen\0\
Wachholder\0Wacholder\0\
wahr genommen\0wahrgenommen\0\
Walfahrer\0Wallfahrer\0\
Walfahrt\0Wallfahrt\0\
Walfahrtskirche\0Wallfahrtskirche\0\
Walfahrtsort\0Wallfahrtsort\0\
war Zeit ihres Lebens\0war zeit ihres Lebens\0\
war Zeit seines Lebens\0war zeit seines Lebens\0\
Warheit\0Wahrheit\0\
warscheinlich\0wahrscheinlich\0\
Webblog*\0Weblog*\0\
Webpräsens\0Webpräsenz\0\
Wehrmutstropfen\0Wermutstropfen\0\
weisen daraufhin\0weisen darauf hin\0\
weiss\0weiß\0\
Weisswein\0Weißwein\0\
weist daraufhin\0weist darauf hin\0\
weiterere\0weitere\0\
weitereren\0weiteren\0\
weitesgehend\0weitestgehend\0\
Weltanschaung\0Weltanschauung\0\
Wepräsenz\0Webpräsenz\0\
wesendlich\0wesentlich\0\
wichig\0wichtig\0\
wichtigeste\0wichtigste\0\
Widerstandkämpfer\0Widerstandskämpfer\0\
widerum\0wiederum\0\
wieder kehrend*\0wiederkehrend*\0\
Wiedererichtung\0Wiedererrichtung\0\
Wiedersacher\0Widersacher\0\
wiedersetzen\0widersetzen\0\
wiederspiegeln\0widerspiegeln\0\
wiederspiegelt\0widerspiegelt\0\
wiederspiegelte\0widerspiegelte\0\
wiederspiegelten\0widerspiegelten\0\
Wiedersprüche\0Widersprüche\0\
wiedersprüchlich\0widersprüchlich\0\
wiedersprüchliche\0widersprüchliche\0\
wiedersprüchlichen\0widersprüchlichen\0\
wiedersprechen\0widersprechen\0\
wiedersprechend\0widersprechend\0\
wiedersprechende\0widersprechende\0\
Wiederspruch\0Widerspruch\0\
Wiederstand\0Widerstand\0\
Wiederstandskampf\0Widerstandskampf\0\
wiederstehen\0widerstehen\0\
wiederzuspiegeln\0widerzuspiegeln\0\
Wihelm\0Wilhelm\0\
Wikipeda\0Wikipedia\0\
Wikpedia\0Wikipedia\0\
wirtschaflich\0wirtschaftlich\0\
wissenschaflich\0wissenschaftlich\0\
wissenschafltich\0wissenschaftlich\0\
Wissentschaft\0Wissenschaft\0\
wissentschaftlich\0wissenschaftlich\0\
Wochende\0Wochenende\0\
woduch\0wodurch\0\
Wolfang\0Wolfgang\0\
wurd\0wurde\0\
wurde wurde\0wurde\0\
zahreich\0zahlreich\0\
zeimlich\0ziemlich\0\
zeitgenösisch\0zeitgenössisch\0\
zeitgenössich\0zeitgenössisch\0\
zerissen\0zerrissen\0\
Ziffernblatt\0Zifferblatt\0\
Zohne\0Zone\0\
zu allererst\0zuallererst\0\
zu Folge\0zufolge,zur Folge\0\
zu letzt\0zuletzt\0\
zu teil werden\0zuteilwerden\0\
zu teil wird\0zuteilwird\0\
zu teil wurde\0zuteilwurde\0\
zu zu\0zu,zuzu\0\
zu zuordnen*\0zuzuordnen*\0\
zu zuwenden*\0zuzuwenden*\0\
zuammen\0zusammen\0\
Zuammenhang\0Zusammenhang\0\
zueigen\0zu eigen\0\
zuende\0zu Ende\0\
zufrieden geben\0zufriedengeben\0\
zugrundeliegen\0zugrunde liegen,zu Grunde liegen\0\
zugrundeliegt\0zugrunde liegt,zu Grunde liegt\0\
zum dem\0zu dem,zum\0\
zum den\0zu den,zu dem,zum\0\
zum erstem\0zum ersten\0\
zumindestens\0zumindest\0\
zunehmends\0zunehmend\0\
zurück blicken\0zurückblicken\0\
zurück erobert\0zurückerobert\0\
zurück ge*\0zurückge*\0\
zurück gegangen*\0zurückgegangen*\0\
zurück ging\0zurückging\0\
zurück greif*\0zurückgreif*\0\
zurück kehrte\0zurückkehrte\0\
zurück trat\0zurücktrat\0\
zurück verfolgen\0zurückverfolgen\0\
zurück verfolgt\0zurückverfolgt\0\
zurück ziehen\0zurückziehen\0\
zurück zog\0zurückzog\0\
zurück zu bekommen\0zurückzubekommen\0\
zurück zu bringen\0zurückzubringen\0\
zurück zu drängen\0zurückzudrängen\0\
zurück zu erobern\0zurückzuerobern\0\
zurück zu führen\0zurückzuführen\0\
zurück zu gewinnen\0zurückzugewinnen\0\
zurück zu holen\0zurückzuholen\0\
zurück zu kehren\0zurückzukehren\0\
zurück zu ziehen\0zurückzuziehen\0\
zurück zuführen\0zurückzuführen\0\
zur der\0zu der,zur\0\
zur dieser\0zu dieser\0\
zur einem\0zu einem\0\
zur einer\0zu einer,zur\0\
zur ihr\0zu ihr\0\
zur ihrem\0zu ihrem\0\
zur ihren\0zu ihren\0\
zur ihrer\0zu ihrer,zur\0\
zur seiner\0zu seiner,zur\0\
zurecht\0zurecht\0\
zurecht finden\0zurechtfinden\0\
zurecht kam\0zurechtkam\0\
zurecht kommen\0zurechtkommen\0\
zurecht kommt\0zurechtkommt\0\
zurecht zu finden\0zurechtzufinden\0\
zurecht zu kommen\0zurechtzukommen\0\
zurfolge\0zur Folge,zufolge\0\
zusätlich\0zusätzlich\0\
zusamen\0zusammen\0\
Zusamenhang\0Zusammenhang\0\
zusammen arbeiten\0zusammenarbeiten\0\
zusammen arbeitete\0zusammenarbeitete\0\
zusammen arbeiteten\0zusammenarbeiteten\0\
zusammen gearbeitet\0zusammengearbeitet\0\
zusammen gefasst\0zusammengefasst\0\
zusammen geschlossen*\0zusammengeschlossen*\0\
zusammen schloss*\0zusammenschloss*\0\
zusammen zu arbeiten\0zusammenzuarbeiten\0\
zusammen zu schließen\0zusammenzuschließen\0\
zusammmen\0zusammen\0\
zusehens\0zusehends\0\
zustätzlich\0zusätzlich\0\
zustandegekommen\0zustande gekommen,zu Stande gekommen\0\
zustandekam\0zustande kam,zu Stande kam\0\
zustandekommt\0zustande kommt,zu Stande kommt\0\
Zweidrittel\0zwei Drittel\0\
Zweidrittel-Mehrheit\0Zweidrittelmehrheit\0\
Zweiliga*\0Zweitliga*\0\
";

/// lint's `typos-en.txt`, in the order lint's own sort leaves it: 4234 entries.
static EN: &str = "\
abandonned\0abandoned\0\
abbout\0about\0\
aberation\0aberration\0\
abilties\0abilities\0\
abilty\0ability\0\
abondon\0abandon\0\
abondoned\0abandoned\0\
abondoning\0abandoning\0\
abondons\0abandons\0\
aborigene\0aborigine\0\
abortificant\0abortifacient\0\
abotu\0about\0\
abouta\0about a\0\
aboutit\0about it\0\
aboutthe\0about the\0\
abreviate\0abbreviate\0\
abreviated\0abbreviated\0\
abreviation\0abbreviation\0\
abritrary\0arbitrary\0\
absail\0abseil\0\
absailing\0abseiling\0\
abscence\0absence\0\
absense\0absence\0\
absolutly\0absolutely\0\
absorbsion\0absorption\0\
absorbtion\0absorption\0\
abudance\0abundance\0\
abundacies\0abundances\0\
abundancies\0abundances\0\
abundunt\0abundant\0\
abutts\0abuts\0\
acadamy\0academy\0\
acadmic\0academic\0\
accademic\0academic\0\
accademy\0academy\0\
acccused\0accused\0\
accelleration\0acceleration\0\
accension\0accession, ascension\0\
acceptence\0acceptance\0\
acceptible\0acceptable\0\
accesories\0accessories\0\
accessable\0accessible\0\
accidant\0accident\0\
accidentaly\0accidentally\0\
accidently\0accidentally\0\
acclimitization\0acclimatization\0\
accomadate\0accommodate\0\
accomadated\0accommodated\0\
accomadates\0accommodates\0\
accomadating\0accommodating\0\
accomadation\0accommodation\0\
accomadations\0accommodations\0\
accomdate\0accommodate\0\
accomodate\0accommodate\0\
accomodated\0accommodated\0\
accomodates\0accommodates\0\
accomodating\0accommodating\0\
accomodation\0accommodation\0\
accomodations\0accommodations\0\
accompanyed\0accompanied\0\
accordeon\0accordion\0\
accordian\0accordion\0\
accoring\0according\0\
accoustic\0acoustic\0\
accquainted\0acquainted\0\
accrediation\0accreditation\0\
accredidation\0accreditation\0\
accross\0across\0\
accussed\0accused\0\
acedemic\0academic\0\
acheive\0achieve\0\
acheived\0achieved\0\
acheivement\0achievement\0\
acheivements\0achievements\0\
acheives\0achieves\0\
acheiving\0achieving\0\
acheivment\0achievement\0\
acheivments\0achievements\0\
achievment\0achievement\0\
achievments\0achievements\0\
achive\0achieve, archive\0\
achived\0achieved, archived\0\
achivement\0achievement\0\
achivements\0achievements\0\
acknowldeged\0acknowledged\0\
acknowledgeing\0acknowledging\0\
ackward\0awkward, backward\0\
acommodate\0accommodate\0\
acomplish\0accomplish\0\
acomplished\0accomplished\0\
acomplishment\0accomplishment\0\
acomplishments\0accomplishments\0\
acording\0according\0\
acordingly\0accordingly\0\
acquaintence\0acquaintance\0\
acquaintences\0acquaintances\0\
acquiantence\0acquaintance\0\
acquiantences\0acquaintances\0\
acquited\0acquitted\0\
activites\0activities\0\
activly\0actively\0\
actualy\0actually\0\
acuracy\0accuracy\0\
acused\0accused\0\
acustom\0accustom\0\
acustommed\0accustomed\0\
adavanced\0advanced\0\
adbandon\0abandon\0\
addional\0additional\0\
addionally\0additionally\0\
additinally\0additionally\0\
additionaly\0additionally\0\
additonal\0additional\0\
additonally\0additionally\0\
addmission\0admission\0\
addopt\0adopt\0\
addopted\0adopted\0\
addoptive\0adoptive\0\
addres\0address, adders\0\
addresable\0addressable\0\
addresed\0addressed\0\
addresing\0addressing\0\
addressess\0addresses\0\
addtion\0addition\0\
addtional\0additional\0\
adecuate\0adequate\0\
adequit\0adequate\0\
adhearing\0adhering\0\
adherance\0adherence\0\
admendment\0amendment\0\
admininistrative\0administrative\0\
adminstered\0administered\0\
adminstrate\0administrate\0\
adminstration\0administration\0\
adminstrative\0administrative\0\
adminstrator\0administrator\0\
admissability\0admissibility\0\
admissable\0admissible\0\
admited\0admitted\0\
admitedly\0admittedly\0\
adn\0and\0\
adolecent\0adolescent\0\
adquire\0acquire\0\
adquired\0acquired\0\
adquires\0acquires\0\
adquiring\0acquiring\0\
adres\0address\0\
adresable\0addressable\0\
adresing\0addressing\0\
adress\0address\0\
adressable\0addressable\0\
adressed\0addressed\0\
adressing\0addressing, dressing\0\
adventrous\0adventurous\0\
advertisment\0advertisement\0\
advertisments\0advertisements\0\
advesary\0adversary\0\
adviced\0advised\0\
aeriel\0aerial\0\
aeriels\0aerials\0\
afair\0affair\0\
afficianados\0aficionados\0\
afficionado\0aficionado\0\
afficionados\0aficionados\0\
affilate\0affiliate\0\
affilliate\0affiliate\0\
affort\0afford, effort\0\
aforememtioned\0aforementioned\0\
againnst\0against\0\
agains\0against\0\
agaisnt\0against\0\
aganist\0against\0\
aggaravates\0aggravates\0\
aggreed\0agreed\0\
aggreement\0agreement\0\
aggregious\0egregious\0\
aggresive\0aggressive\0\
agian\0again\0\
agianst\0against\0\
agin\0again\0\
agina\0again, angina\0\
aginst\0against\0\
agravate\0aggravate\0\
agre\0agree\0\
agred\0agreed\0\
agreeement\0agreement\0\
agreemnt\0agreement\0\
agregate\0aggregate\0\
agregates\0aggregates\0\
agreing\0agreeing\0\
agression\0aggression\0\
agressive\0aggressive\0\
agressively\0aggressively\0\
agressor\0aggressor\0\
agricultue\0agriculture\0\
agriculure\0agriculture\0\
agricuture\0agriculture\0\
agrieved\0aggrieved\0\
ahev\0have\0\
ahppen\0happen\0\
ahve\0have\0\
aicraft\0aircraft\0\
aiport\0airport\0\
airbourne\0airborne\0\
aircaft\0aircraft\0\
aircrafts\0aircraft\0\
airporta\0airports\0\
airrcraft\0aircraft\0\
aisian\0asian\0\
albiet\0albeit\0\
alchohol\0alcohol\0\
alchoholic\0alcoholic\0\
alchol\0alcohol\0\
alcholic\0alcoholic\0\
alcohal\0alcohol\0\
alcoholical\0alcoholic\0\
aledge\0allege\0\
aledged\0alleged\0\
aledges\0alleges\0\
alege\0allege\0\
aleged\0alleged\0\
alegience\0allegiance\0\
algebraical\0algebraic\0\
algorhitms\0algorithms\0\
algoritm\0algorithm\0\
algoritms\0algorithms\0\
alientating\0alienating\0\
alledge\0allege\0\
alledged\0alleged\0\
alledgedly\0allegedly\0\
alledges\0alleges\0\
allegedely\0allegedly\0\
allegedy\0allegedly\0\
allegely\0allegedly\0\
allegence\0allegiance\0\
allegience\0allegiance\0\
allign\0align\0\
alligned\0aligned\0\
alliviate\0alleviate\0\
allopone\0allophone\0\
allopones\0allophones\0\
allready\0already\0\
allthough\0although\0\
alltime\0all-time\0\
alltogether\0altogether\0\
almsot\0almost\0\
alochol\0alcohol\0\
alomst\0almost\0\
alot\0a lot, allot\0\
alotted\0allotted\0\
alowed\0allowed\0\
alowing\0allowing\0\
alreayd\0already\0\
alse\0else\0\
alsot\0also\0\
alternitives\0alternatives\0\
altho\0although\0\
althought\0although\0\
altough\0although\0\
alusion\0allusion, illusion\0\
alwasy\0always\0\
alwyas\0always\0\
amalgomated\0amalgamated\0\
amatuer\0amateur\0\
amature\0armature, amateur\0\
amendmant\0amendment\0\
Amercia\0America\0\
amerliorate\0ameliorate\0\
amke\0make\0\
amking\0making\0\
ammend\0amend\0\
ammended\0amended\0\
ammendment\0amendment\0\
ammendments\0amendments\0\
ammount\0amount\0\
ammused\0amused\0\
amoung\0among\0\
amoungst\0amongst\0\
amung\0among\0\
amunition\0ammunition\0\
analagous\0analogous\0\
analitic\0analytic\0\
analogeous\0analogous\0\
anarchim\0anarchism\0\
anarchistm\0anarchism\0\
anbd\0and\0\
ancestory\0ancestry\0\
ancilliary\0ancillary\0\
andd\0and\0\
andriod\0android\0\
androgenous\0androgynous\0\
androgeny\0androgyny\0\
anihilation\0annihilation\0\
aniversary\0anniversary\0\
annoint\0anoint\0\
annointed\0anointed\0\
annointing\0anointing\0\
annoints\0anoints\0\
annouced\0announced\0\
annualy\0annually\0\
annuled\0annulled\0\
anohter\0another\0\
anomolies\0anomalies\0\
anomolous\0anomalous\0\
anomoly\0anomaly\0\
anonimity\0anonymity\0\
anounced\0announced\0\
anouncement\0announcement\0\
ansalisation\0nasalisation\0\
ansalization\0nasalization\0\
ansestors\0ancestors\0\
antartic\0antarctic\0\
anthromorphization\0anthropomorphization\0\
anthropolgist\0anthropologist\0\
anthropolgy\0anthropology\0\
anual\0annual\0\
anulled\0annulled\0\
anwsered\0answered\0\
anyhwere\0anywhere\0\
anyother\0any other\0\
anytying\0anything\0\
aparent\0apparent\0\
aparment\0apartment\0\
apenines\0apennines, Apennines\0\
aplication\0application\0\
aplied\0applied\0\
apolegetics\0apologetics\0\
apon\0upon, apron\0\
apparant\0apparent\0\
apparantly\0apparently\0\
appart\0apart\0\
appartment\0apartment\0\
appartments\0apartments\0\
appealling\0appealing, appalling\0\
appeareance\0appearance\0\
appearence\0appearance\0\
appearences\0appearances\0\
appenines\0apennines, Apennines\0\
apperance\0appearance\0\
apperances\0appearances\0\
appereance\0appearance\0\
appereances\0appearances\0\
applicaiton\0application\0\
applicaitons\0applications\0\
appologies\0apologies\0\
appology\0apology\0\
apprearance\0appearance\0\
apprieciate\0appreciate\0\
approachs\0approaches\0\
appropiate\0appropriate\0\
appropraite\0appropriate\0\
appropropiate\0appropriate\0\
approproximate\0approximate\0\
approxamately\0approximately\0\
approxiately\0approximately\0\
approximitely\0approximately\0\
aprehensive\0apprehensive\0\
apropriate\0appropriate\0\
aproval\0approval\0\
aproximate\0approximate\0\
aproximately\0approximately\0\
aquaduct\0aqueduct\0\
aquaintance\0acquaintance\0\
aquainted\0acquainted\0\
aquiantance\0acquaintance\0\
aquire\0acquire\0\
aquired\0acquired\0\
aquiring\0acquiring\0\
aquisition\0acquisition\0\
aquitted\0acquitted\0\
aranged\0arranged\0\
arangement\0arrangement\0\
arbitarily\0arbitrarily\0\
arbitary\0arbitrary\0\
archaelogical\0archaeological\0\
archaelogists\0archaeologists\0\
archaelogy\0archaeology\0\
archaoelogy\0archeology, archaeology\0\
archaology\0archeology, archaeology\0\
archeaologist\0archeologist, archaeologist\0\
archeaologists\0archeologists, archaeologists\0\
archetect\0architect\0\
archetects\0architects\0\
archetectural\0architectural\0\
archetecturally\0architecturally\0\
archetecture\0architecture\0\
archiac\0archaic\0\
archictect\0architect\0\
archimedian\0archimedean\0\
architecht\0architect\0\
architechturally\0architecturally\0\
architechture\0architecture\0\
architechtures\0architectures\0\
architectual\0architectural\0\
archtype\0archetype\0\
archtypes\0archetypes\0\
aready\0already\0\
areodynamics\0aerodynamics\0\
argubly\0arguably\0\
arguement\0argument\0\
arguements\0arguments\0\
arised\0arose\0\
arival\0arrival\0\
armamant\0armament\0\
armistace\0armistice\0\
arogant\0arrogant\0\
arogent\0arrogant\0\
aroud\0around\0\
arrangment\0arrangement\0\
arrangments\0arrangements\0\
arrengement\0arrangement\0\
arrengements\0arrangements\0\
arround\0around\0\
artcile\0article\0\
artical\0article\0\
artice\0article\0\
articel\0article\0\
artifical\0artificial\0\
artifically\0artificially\0\
artillary\0artillery\0\
arund\0around\0\
asetic\0ascetic\0\
asfar\0as far\0\
asign\0assign\0\
aslo\0also\0\
asociated\0associated\0\
asorbed\0absorbed\0\
asphyxation\0asphyxiation\0\
assasin\0assassin\0\
assasinate\0assassinate\0\
assasinated\0assassinated\0\
assasinates\0assassinates\0\
assasination\0assassination\0\
assasinations\0assassinations\0\
assasined\0assassinated\0\
assasins\0assassins\0\
assassintation\0assassination\0\
assemple\0assemble\0\
assertation\0assertion\0\
asside\0aside\0\
assisnate\0assassinate\0\
assit\0assist\0\
assitant\0assistant\0\
assocation\0association\0\
assoicate\0associate\0\
assoicated\0associated\0\
assoicates\0associates\0\
assosication\0assassination\0\
asssassans\0assassins\0\
assualt\0assault\0\
assualted\0assaulted\0\
assymetric\0asymmetric\0\
assymetrical\0asymmetrical\0\
asteriod\0asteroid\0\
asthetic\0aesthetic\0\
asthetical\0aesthetical\0\
asthetically\0aesthetically\0\
asume\0assume\0\
aswell\0as well\0\
atain\0attain\0\
atempting\0attempting\0\
atheistical\0atheistic\0\
athenean\0athenian\0\
atheneans\0athenians\0\
athiesm\0atheism\0\
athiest\0atheist\0\
atorney\0attorney\0\
atribute\0attribute\0\
atributed\0attributed\0\
atributes\0attributes\0\
attaindre\0attainder, attained\0\
attemp\0attempt\0\
attemped\0attempted\0\
attemt\0attempt\0\
attemted\0attempted\0\
attemting\0attempting\0\
attemts\0attempts\0\
attendence\0attendance\0\
attendent\0attendant\0\
attendents\0attendants\0\
attened\0attended\0\
attension\0attention\0\
attitide\0attitude\0\
attributred\0attributed\0\
attrocities\0atrocities\0\
audeince\0audience\0\
auromated\0automated\0\
austrailia\0Australia\0\
austrailian\0Australian\0\
auther\0author\0\
authobiographic\0autobiographic\0\
authobiography\0autobiography\0\
authorative\0authoritative\0\
authorites\0authorities\0\
authorithy\0authority\0\
authoritiers\0authorities\0\
authoritive\0authoritative\0\
authrorities\0authorities\0\
autochtonous\0autochthonous\0\
autoctonous\0autochthonous\0\
automaticly\0automatically\0\
automibile\0automobile\0\
automonomous\0autonomous\0\
autor\0author\0\
autority\0authority\0\
auxilary\0auxiliary\0\
auxillaries\0auxiliaries\0\
auxillary\0auxiliary\0\
auxilliaries\0auxiliaries\0\
auxilliary\0auxiliary\0\
availabe\0available\0\
availablity\0availability\0\
availaible\0available\0\
availble\0available\0\
availiable\0available\0\
availible\0available\0\
avalable\0available\0\
avalance\0avalanche\0\
avaliable\0available\0\
avation\0aviation\0\
avengence\0a vengeance\0\
averageed\0averaged\0\
avilable\0available\0\
awared\0awarded\0\
awya\0away\0\
azn\0asian\0\
baceause\0because\0\
backgorund\0background\0\
backrounds\0backgrounds\0\
bakc\0back\0\
banannas\0bananas\0\
bandwith\0bandwidth\0\
bankrupcy\0bankruptcy\0\
banruptcy\0bankruptcy\0\
baout\0about, bout\0\
basicaly\0basically\0\
basicly\0basically\0\
bcak\0back\0\
beachead\0beachhead\0\
beacuse\0because\0\
beastiality\0bestiality\0\
beatiful\0beautiful\0\
beaurocracy\0bureaucracy\0\
beaurocratic\0bureaucratic\0\
beautyfull\0beautiful\0\
becamae\0became\0\
becames\0becomes, became\0\
becasue\0because\0\
beccause\0because\0\
becomeing\0becoming\0\
becomming\0becoming\0\
becouse\0because\0\
becuase\0because\0\
bedore\0before\0\
beeing\0being\0\
befoer\0before\0\
beggin\0begin, begging\0\
begginer\0beginner\0\
begginers\0beginners\0\
beggining\0beginning\0\
begginings\0beginnings\0\
beggins\0begins\0\
begining\0beginning\0\
beginnig\0beginning\0\
behavour\0behavior, behaviour\0\
beleagured\0beleaguered\0\
beleif\0belief\0\
beleive\0believe\0\
beleived\0believed\0\
beleives\0believes\0\
beleiving\0believing\0\
beligum\0belgium\0\
belive\0believe\0\
belived\0believed, beloved\0\
belives\0believes, beliefs\0\
belligerant\0belligerent\0\
bellweather\0bellwether\0\
bemusemnt\0bemusement\0\
beneficary\0beneficiary\0\
beng\0being\0\
benificial\0beneficial\0\
benifit\0benefit\0\
benifits\0benefits\0\
bergamont\0bergamot\0\
Bernouilli\0Bernoulli\0\
beseige\0besiege\0\
beseiged\0besieged\0\
beseiging\0besieging\0\
beteen\0between\0\
betwen\0between\0\
beween\0between\0\
bewteen\0between\0\
bilateraly\0bilaterally\0\
billingualism\0bilingualism\0\
binominal\0binomial\0\
bizzare\0bizarre\0\
blaim\0blame\0\
blaimed\0blamed\0\
blessure\0blessing\0\
Blitzkreig\0Blitzkrieg\0\
boaut\0bout, boat, about\0\
bodydbuilder\0bodybuilder\0\
bombardement\0bombardment\0\
bombarment\0bombardment\0\
bondary\0boundary\0\
Bonnano\0Bonanno\0\
borke\0broke\0\
boundry\0boundary\0\
bouyancy\0buoyancy\0\
bouyant\0buoyant\0\
boyant\0buoyant\0\
Brasillian\0Brazilian\0\
breakthough\0breakthrough\0\
breakthroughts\0breakthroughs\0\
breif\0brief\0\
breifly\0briefly\0\
brethen\0brethren\0\
bretheren\0brethren\0\
briliant\0brilliant\0\
brillant\0brilliant\0\
brimestone\0brimstone\0\
Britian\0Britain\0\
Brittish\0British\0\
broacasted\0broadcast\0\
broadacasting\0broadcasting\0\
broady\0broadly\0\
Buddah\0Buddha\0\
Buddist\0Buddhist\0\
buisness\0business\0\
buisnessman\0businessman\0\
buoancy\0buoyancy\0\
buring\0burying, burning, burin, during\0\
burried\0buried\0\
busines\0business\0\
busineses\0business, businesses\0\
busness\0business\0\
bussiness\0business\0\
caculater\0calculator\0\
cacuses\0caucuses\0\
cahracters\0characters\0\
calaber\0caliber\0\
calander\0calendar, calender, colander\0\
calculater\0calculator\0\
calculs\0calculus\0\
calenders\0calendars\0\
caligraphy\0calligraphy\0\
caluclate\0calculate\0\
caluclated\0calculated\0\
caluculate\0calculate\0\
caluculated\0calculated\0\
calulate\0calculate\0\
calulated\0calculated\0\
calulater\0calculator\0\
Cambrige\0Cambridge\0\
camoflage\0camouflage\0\
campain\0campaign\0\
campains\0campaigns\0\
candadate\0candidate\0\
candiate\0candidate\0\
candidiate\0candidate\0\
cannister\0canister\0\
cannisters\0canisters\0\
cannnot\0cannot\0\
cannonical\0canonical\0\
cannotation\0connotation\0\
cannotations\0connotations\0\
cant\0cannot, can not, can't\0\
caost\0coast\0\
caperbility\0capability\0\
Capetown\0Cape Town\0\
capible\0capable\0\
captial\0capital\0\
captued\0captured\0\
capturd\0captured\0\
carachter\0character\0\
caracterized\0characterized\0\
carcas\0carcass, Caracas\0\
carefull\0careful\0\
careing\0caring\0\
carismatic\0charismatic\0\
Carmalite\0Carmelite\0\
Carnagie\0Carnegie\0\
Carnagie-Mellon\0Carnegie-Mellon\0\
carnege\0carnage, Carnegie\0\
carnige\0carnage, Carnegie\0\
Carnigie\0Carnegie\0\
Carnigie-Mellon\0Carnegie-Mellon\0\
carniverous\0carnivorous\0\
carreer\0career\0\
carrers\0careers\0\
Carribbean\0Caribbean\0\
Carribean\0Caribbean\0\
cartdridge\0cartridge\0\
Carthagian\0Carthaginian\0\
carthographer\0cartographer\0\
cartilege\0cartilage\0\
cartilidge\0cartilage\0\
cartrige\0cartridge\0\
casette\0cassette\0\
casion\0caisson\0\
cassawory\0cassowary\0\
cassowarry\0cassowary\0\
casue\0cause\0\
casued\0caused\0\
casues\0causes\0\
casuing\0causing\0\
casulaties\0casualties\0\
casulaty\0casualty\0\
catagories\0categories\0\
catagorized\0categorized\0\
catagory\0category\0\
Cataline\0Catiline, Catalina\0\
catapillar\0caterpillar\0\
catapillars\0caterpillars\0\
catapiller\0caterpillar\0\
catapillers\0caterpillars\0\
catepillar\0caterpillar\0\
catepillars\0caterpillars\0\
catergorize\0categorize\0\
catergorized\0categorized\0\
caterpilar\0caterpillar\0\
caterpilars\0caterpillars\0\
caterpiller\0caterpillar\0\
caterpillers\0caterpillars\0\
cathlic\0catholic\0\
catholocism\0catholicism\0\
catterpilar\0caterpillar\0\
catterpilars\0caterpillars\0\
catterpillar\0caterpillar\0\
catterpillars\0caterpillars\0\
cattleship\0battleship\0\
causalities\0casualties\0\
Ceasar\0Caesar\0\
Celcius\0Celsius\0\
cellpading\0cellpadding\0\
cementary\0cemetery\0\
cemetarey\0cemetery\0\
cemetaries\0cemeteries\0\
cemetary\0cemetery\0\
cencus\0census\0\
censur\0censor, censure\0\
cententenial\0centennial\0\
centruies\0centuries\0\
centruy\0century\0\
centuties\0centuries\0\
centuty\0century\0\
ceratin\0certain, keratin\0\
cerimonial\0ceremonial\0\
cerimonies\0ceremonies\0\
cerimonious\0ceremonious\0\
cerimony\0ceremony\0\
ceromony\0ceremony\0\
certainity\0certainty\0\
certian\0certain\0\
cervial\0cervical, servile, serval\0\
chalenging\0challenging\0\
challange\0challenge\0\
challanged\0challenged\0\
challege\0challenge\0\
Champange\0Champagne\0\
changable\0changeable\0\
charachter\0character\0\
charachters\0characters\0\
charactersistic\0characteristic\0\
charactor\0character\0\
charactors\0characters\0\
charasmatic\0charismatic\0\
charaterized\0characterized\0\
chariman\0chairman\0\
charistics\0characteristics\0\
chasr\0chaser, chase\0\
cheif\0chief\0\
cheifs\0chiefs\0\
chemcial\0chemical\0\
chemcially\0chemically\0\
chemestry\0chemistry\0\
chemicaly\0chemically\0\
childbird\0childbirth\0\
childen\0children\0\
choosen\0chosen\0\
chracter\0character\0\
chuch\0church\0\
churchs\0churches\0\
Cincinatti\0Cincinnati\0\
Cincinnatti\0Cincinnati\0\
circulaton\0circulation\0\
circumsicion\0circumcision\0\
circut\0circuit\0\
ciricuit\0circuit\0\
ciriculum\0curriculum\0\
civillian\0civilian\0\
claer\0clear\0\
claerer\0clearer\0\
claerly\0clearly\0\
claimes\0claims\0\
clas\0class\0\
clasic\0classic\0\
clasical\0classical\0\
clasically\0classically\0\
cleareance\0clearance\0\
clera\0clear, sclera\0\
clincial\0clinical\0\
clinicaly\0clinically\0\
cmo\0com\0\
cmoputer\0computer\0\
co-incided\0coincided\0\
coctail\0cocktail\0\
coform\0conform\0\
cognizent\0cognizant\0\
coincedentally\0coincidentally\0\
colaborations\0collaborations\0\
colateral\0collateral\0\
colelctive\0collective\0\
collaberative\0collaborative\0\
collecton\0collection\0\
collegue\0colleague\0\
collegues\0colleagues\0\
collonade\0colonnade\0\
collonies\0colonies\0\
collony\0colony\0\
collosal\0colossal\0\
colonizators\0colonizers\0\
comander\0commander, commandeer\0\
comando\0commando\0\
comandos\0commandos\0\
comany\0company\0\
comapany\0company\0\
comback\0comeback\0\
combanations\0combinations\0\
combinatins\0combinations\0\
combusion\0combustion\0\
comdemnation\0condemnation\0\
comemmorates\0commemorates\0\
comemoretion\0commemoration\0\
comision\0commission\0\
comisioned\0commissioned\0\
comisioner\0commissioner\0\
comisioning\0commissioning\0\
comisions\0commissions\0\
comission\0commission\0\
comissioned\0commissioned\0\
comissioner\0commissioner\0\
comissioning\0commissioning\0\
comissions\0commissions\0\
comited\0committed\0\
comiting\0committing\0\
comitted\0committed\0\
comittee\0committee\0\
comitting\0committing\0\
commandoes\0commandos\0\
commedic\0comedic\0\
commemerative\0commemorative\0\
commemmorate\0commemorate\0\
commemmorating\0commemorating\0\
commerical\0commercial\0\
commerically\0commercially\0\
commericial\0commercial\0\
commericially\0commercially\0\
commerorative\0commemorative\0\
comming\0coming\0\
comminication\0communication\0\
commision\0commission\0\
commisioned\0commissioned\0\
commisioner\0commissioner\0\
commisioning\0commissioning\0\
commisions\0commissions\0\
commited\0committed\0\
commitee\0committee\0\
commiting\0committing\0\
committe\0committee\0\
committment\0commitment\0\
committments\0commitments\0\
commmemorated\0commemorated\0\
commongly\0commonly\0\
commonweath\0commonwealth\0\
commuications\0communications\0\
commuinications\0communications\0\
communciation\0communication\0\
communiation\0communication\0\
communites\0communities\0\
compability\0compatibility\0\
comparision\0comparison\0\
comparisions\0comparisons\0\
comparitive\0comparative\0\
comparitively\0comparatively\0\
compatabilities\0compatibilities\0\
compatability\0compatibility\0\
compatable\0compatible\0\
compatablities\0compatibilities\0\
compatablity\0compatibility\0\
compatiable\0compatible\0\
compatiblities\0compatibilities\0\
compatiblity\0compatibility\0\
compeitions\0competitions\0\
compensantion\0compensation\0\
competance\0competence\0\
competant\0competent\0\
competative\0competitive\0\
competion\0competition, completion\0\
competitiion\0competition\0\
competive\0competitive\0\
competiveness\0competitiveness\0\
comphrehensive\0comprehensive\0\
compitent\0competent\0\
completedthe\0completed the\0\
completelyl\0completely\0\
completetion\0completion\0\
complier\0compiler\0\
componant\0component\0\
comprable\0comparable\0\
comprimise\0compromise\0\
compulsary\0compulsory\0\
compulsery\0compulsory\0\
computarized\0computerized\0\
concensus\0consensus\0\
concider\0consider\0\
concidered\0considered\0\
concidering\0considering\0\
conciders\0considers\0\
concieted\0conceited\0\
concieved\0conceived\0\
concious\0conscious\0\
conciously\0consciously\0\
conciousness\0consciousness\0\
condamned\0condemned\0\
condemmed\0condemned\0\
condidtion\0condition\0\
condidtions\0conditions\0\
conditionsof\0conditions of\0\
conected\0connected\0\
conection\0connection\0\
conesencus\0consensus\0\
confidental\0confidential\0\
confidentally\0confidentially\0\
confids\0confides\0\
configureable\0configurable\0\
confortable\0comfortable\0\
congradulations\0congratulations\0\
congresional\0congressional\0\
conived\0connived\0\
conjecutre\0conjecture\0\
conjuction\0conjunction\0\
Conneticut\0Connecticut\0\
conotations\0connotations\0\
conquerd\0conquered\0\
conquerer\0conqueror\0\
conquerers\0conquerors\0\
conqured\0conquered\0\
conscent\0consent\0\
consciouness\0consciousness\0\
consdider\0consider\0\
consdidered\0considered\0\
consdiered\0considered\0\
consectutive\0consecutive\0\
consenquently\0consequently\0\
consentrate\0concentrate\0\
consentrated\0concentrated\0\
consentrates\0concentrates\0\
consept\0concept\0\
consequentually\0consequently\0\
consequeseces\0consequences\0\
consern\0concern\0\
conserned\0concerned\0\
conserning\0concerning\0\
conservitive\0conservative\0\
consiciousness\0consciousness\0\
consicousness\0consciousness\0\
considerd\0considered\0\
consideres\0considered\0\
consious\0conscious\0\
consistant\0consistent\0\
consistantly\0consistently\0\
consituencies\0constituencies\0\
consituency\0constituency\0\
consituted\0constituted\0\
consitution\0constitution\0\
consitutional\0constitutional\0\
consolodate\0consolidate\0\
consolodated\0consolidated\0\
consonent\0consonant\0\
consonents\0consonants\0\
consorcium\0consortium\0\
conspiracys\0conspiracies\0\
conspiriator\0conspirator\0\
constaints\0constraints\0\
constanly\0constantly\0\
constarnation\0consternation\0\
constatn\0constant\0\
constinually\0continually\0\
constituant\0constituent\0\
constituants\0constituents\0\
constituion\0constitution\0\
constituional\0constitutional\0\
consttruction\0construction\0\
constuction\0construction\0\
consulant\0consultant\0\
consumate\0consummate\0\
consumated\0consummated\0\
contaiminate\0contaminate\0\
containes\0contains\0\
contamporaries\0contemporaries\0\
contamporary\0contemporary\0\
contempoary\0contemporary\0\
contemporaneus\0contemporaneous\0\
contempory\0contemporary\0\
contendor\0contender\0\
contibute\0contribute\0\
contibuted\0contributed\0\
contibutes\0contributes\0\
contigent\0contingent\0\
contined\0continued\0\
continous\0continuous\0\
continously\0continuously\0\
continueing\0continuing\0\
contravercial\0controversial\0\
contraversy\0controversy\0\
contributer\0contributor\0\
contributers\0contributors\0\
contritutions\0contributions\0\
controled\0controlled\0\
controling\0controlling\0\
controll\0control\0\
controlls\0controls\0\
controvercial\0controversial\0\
controvercy\0controversy\0\
controveries\0controversies\0\
controversal\0controversial\0\
controversey\0controversy\0\
controvertial\0controversial\0\
controvery\0controversy\0\
contruction\0construction\0\
contstruction\0construction\0\
conveinent\0convenient\0\
convenant\0covenant\0\
convential\0conventional\0\
convertables\0convertibles\0\
convertion\0conversion\0\
conviced\0convinced\0\
convienient\0convenient\0\
coordiantion\0coordination\0\
coorperation\0cooperation, corporation\0\
coorperations\0corporations\0\
copmetitors\0competitors\0\
coputer\0computer\0\
copywrite\0copyright\0\
coridal\0cordial\0\
cornmitted\0committed\0\
corosion\0corrosion\0\
corparate\0corporate\0\
corperations\0corporations\0\
correcters\0correctors\0\
correponding\0corresponding\0\
correposding\0corresponding\0\
correspondant\0correspondent\0\
correspondants\0correspondents\0\
corridoors\0corridors\0\
corrispond\0correspond\0\
corrispondant\0correspondent\0\
corrispondants\0correspondents\0\
corrisponded\0corresponded\0\
corrisponding\0corresponding\0\
corrisponds\0corresponds\0\
costitution\0constitution\0\
coucil\0council\0\
coudl\0could, cloud\0\
councellor\0councillor, counselor, councilor\0\
councellors\0councillors, counselors, councilors\0\
counries\0countries\0\
countains\0contains\0\
countires\0countries\0\
countrie's\0countries, countries', country's\0\
coururier\0courier, couturier\0\
coverted\0converted, covered, coveted\0\
cpoy\0coy, copy\0\
creaeted\0created\0\
creche\0crèche\0\
creedence\0credence\0\
critereon\0criterion\0\
criterias\0criteria\0\
criticists\0critics\0\
critising\0criticising, criticizing\0\
critisising\0criticising\0\
critisism\0criticism\0\
critisisms\0criticisms\0\
critisize\0criticise, criticize\0\
critisized\0criticised, criticized\0\
critisizes\0criticises, criticizes\0\
critisizing\0criticising, criticizing\0\
critized\0criticized\0\
critizing\0criticizing\0\
crockodiles\0crocodiles\0\
crowm\0crown\0\
crtical\0critical\0\
crticised\0criticised\0\
crucifiction\0crucifixion\0\
crusies\0cruises\0\
crystalisation\0crystallisation\0\
culiminating\0culminating\0\
cumulatative\0cumulative\0\
curch\0church\0\
curcuit\0circuit\0\
currenly\0currently\0\
curriculem\0curriculum\0\
cxan\0cyan\0\
cyclinder\0cylinder\0\
dacquiri\0daiquiri\0\
daed\0dead\0\
dael\0deal, dial, dahl\0\
dalmation\0dalmatian\0\
damenor\0demeanor\0\
dammage\0damage\0\
Dardenelles\0Dardanelles\0\
daugher\0daughter\0\
debateable\0debatable\0\
decendant\0descendant\0\
decendants\0descendants\0\
decendent\0descendant\0\
decendents\0descendants\0\
decideable\0decidable\0\
decidely\0decidedly\0\
decieved\0deceived\0\
decison\0decision\0\
decomissioned\0decommissioned\0\
decomposit\0decompose\0\
decomposited\0decomposed\0\
decompositing\0decomposing\0\
decomposits\0decomposes\0\
decress\0decrees\0\
decribe\0describe\0\
decribed\0described\0\
decribes\0describes\0\
decribing\0describing\0\
dectect\0detect\0\
defendent\0defendant\0\
defendents\0defendants\0\
deffensively\0defensively\0\
deffine\0define\0\
deffined\0defined\0\
definance\0defiance\0\
definate\0definite\0\
definately\0definitely\0\
definatly\0definitely\0\
definetly\0definitely\0\
definining\0defining\0\
definit\0definite\0\
definitly\0definitely\0\
definiton\0definition\0\
defintion\0definition\0\
degrate\0degrade\0\
delagates\0delegates\0\
delapidated\0dilapidated\0\
delerious\0delirious\0\
delevopment\0development\0\
deliberatly\0deliberately\0\
delusionally\0delusively\0\
demenor\0demeanor\0\
demographical\0demographic\0\
demolision\0demolition\0\
demorcracy\0democracy\0\
demostration\0demonstration\0\
denegrating\0denigrating\0\
densly\0densely\0\
deparment\0department\0\
deparmental\0departmental\0\
deparments\0departments\0\
dependance\0dependence\0\
dependancy\0dependency\0\
dependant\0dependent\0\
deram\0dram, dream\0\
deriviated\0derived\0\
derivitive\0derivative\0\
derogitory\0derogatory\0\
descendands\0descendants\0\
descibed\0described\0\
descision\0decision\0\
descisions\0decisions\0\
descriibes\0describes\0\
descripters\0descriptors\0\
descripton\0description\0\
desctruction\0destruction\0\
descuss\0discuss\0\
desgined\0designed\0\
deside\0decide\0\
desigining\0designing\0\
desinations\0destinations\0\
desintegrated\0disintegrated\0\
desintegration\0disintegration\0\
desireable\0desirable\0\
desitned\0destined\0\
desktiop\0desktop\0\
desorder\0disorder\0\
desoriented\0disoriented\0\
desparate\0desperate, disparate\0\
despict\0depict\0\
despiration\0desperation\0\
dessicated\0desiccated\0\
dessigned\0designed\0\
destablized\0destabilized\0\
destory\0destroy\0\
detailled\0detailed\0\
detatched\0detached\0\
deteoriated\0deteriorated\0\
deteriate\0deteriorate\0\
deterioriating\0deteriorating\0\
determinining\0determining\0\
detremental\0detrimental\0\
devasted\0devastated\0\
develope\0develop\0\
developement\0development\0\
developped\0developed\0\
develpment\0development\0\
devels\0delves\0\
devestated\0devastated\0\
devestating\0devastating\0\
devide\0divide\0\
devided\0divided\0\
devistating\0devastating\0\
devolopement\0development\0\
diablical\0diabolical\0\
diamons\0diamonds\0\
diaster\0disaster\0\
dichtomy\0dichotomy\0\
diconnects\0disconnects\0\
dicover\0discover\0\
dicovered\0discovered\0\
dicovering\0discovering\0\
dicovers\0discovers\0\
dicovery\0discovery\0\
dicussed\0discussed\0\
didnt\0didn't\0\
diea\0idea, die\0\
dieing\0dying, dyeing\0\
dieties\0deities\0\
diety\0deity\0\
diferent\0different\0\
diferrent\0different\0\
differentiatiations\0differentiations\0\
differnt\0different\0\
difficulity\0difficulty\0\
diffrent\0different\0\
dificulties\0difficulties\0\
dificulty\0difficulty\0\
dimenions\0dimensions\0\
dimention\0dimension\0\
dimentional\0dimensional\0\
dimentions\0dimensions\0\
dimesnional\0dimensional\0\
diminuitive\0diminutive\0\
dimunitive\0diminutive\0\
diosese\0diocese\0\
diphtong\0diphthong\0\
diphtongs\0diphthongs\0\
diplomancy\0diplomacy\0\
dipthong\0diphthong\0\
dipthongs\0diphthongs\0\
dirived\0derived\0\
disagreeed\0disagreed\0\
disapeared\0disappeared\0\
disapointing\0disappointing\0\
disappearred\0disappeared\0\
disaproval\0disapproval\0\
disasterous\0disastrous\0\
disatisfaction\0dissatisfaction\0\
disatisfied\0dissatisfied\0\
disatrous\0disastrous\0\
discontentment\0discontent\0\
discribe\0describe\0\
discribed\0described\0\
discribes\0describes\0\
discribing\0describing\0\
disctinction\0distinction\0\
disctinctive\0distinctive\0\
disemination\0dissemination\0\
disenchanged\0disenchanted\0\
disiplined\0disciplined\0\
disobediance\0disobedience\0\
disobediant\0disobedient\0\
disolved\0dissolved\0\
disover\0discover\0\
dispair\0despair\0\
disparingly\0disparagingly\0\
dispence\0dispense\0\
dispenced\0dispensed\0\
dispencing\0dispensing\0\
dispicable\0despicable\0\
dispite\0despite\0\
dispostion\0disposition\0\
disproportiate\0disproportionate\0\
disputandem\0disputandum\0\
disricts\0districts\0\
dissagreement\0disagreement\0\
dissapear\0disappear\0\
dissapearance\0disappearance\0\
dissapeared\0disappeared\0\
dissapearing\0disappearing\0\
dissapears\0disappears\0\
dissappear\0disappear\0\
dissappears\0disappears\0\
dissappointed\0disappointed\0\
dissarray\0disarray\0\
dissobediance\0disobedience\0\
dissobediant\0disobedient\0\
dissobedience\0disobedience\0\
dissobedient\0disobedient\0\
distiction\0distinction\0\
distingish\0distinguish\0\
distingished\0distinguished\0\
distingishes\0distinguishes\0\
distingishing\0distinguishing\0\
distingquished\0distinguished\0\
distrubution\0distribution\0\
distruction\0destruction\0\
distructive\0destructive\0\
ditributed\0distributed\0\
diversed\0diverse, diverged\0\
divice\0device\0\
divison\0division\0\
divisons\0divisions\0\
doccument\0document\0\
doccumented\0documented\0\
doccuments\0documents\0\
docrines\0doctrines\0\
doctines\0doctrines\0\
documenatry\0documentary\0\
doens\0does\0\
doesnt\0doesn't\0\
doign\0doing\0\
dominaton\0domination\0\
dominent\0dominant\0\
dominiant\0dominant\0\
donig\0doing\0\
dosen't\0doesn't\0\
doub\0doubt, daub\0\
doulbe\0double\0\
dowloads\0downloads\0\
dramtic\0dramatic\0\
draughtman\0draughtsman\0\
Dravadian\0Dravidian\0\
dreasm\0dreams\0\
driectly\0directly\0\
drnik\0drink\0\
druming\0drumming\0\
drummless\0drumless\0\
dum\0dumb\0\
dupicate\0duplicate\0\
durig\0during\0\
durring\0during\0\
duting\0during\0\
dyas\0dryas\0\
eahc\0each\0\
ealier\0earlier\0\
earlies\0earliest\0\
earnt\0earned\0\
ecclectic\0eclectic\0\
eceonomy\0economy\0\
ecidious\0deciduous\0\
eclispe\0eclipse\0\
ecomonic\0economic\0\
ect\0etc\0\
eearly\0early\0\
efel\0evil\0\
effeciency\0efficiency\0\
effecient\0efficient\0\
effeciently\0efficiently\0\
efficency\0efficiency\0\
efficent\0efficient\0\
efficently\0efficiently\0\
efford\0effort, afford\0\
effords\0efforts, affords\0\
effulence\0effluence\0\
eigth\0eighth, eight\0\
eiter\0either\0\
elction\0election\0\
electic\0eclectic, electric\0\
electon\0election, electron\0\
electrial\0electrical\0\
electricly\0electrically\0\
electricty\0electricity\0\
elementay\0elementary\0\
eleminated\0eliminated\0\
eleminating\0eliminating\0\
eles\0eels\0\
eletricity\0electricity\0\
elicided\0elicited\0\
eligable\0eligible\0\
elimentary\0elementary\0\
ellected\0elected\0\
elphant\0elephant\0\
embarass\0embarrass\0\
embarassed\0embarrassed\0\
embarassing\0embarrassing\0\
embarassment\0embarrassment\0\
embargos\0embargoes\0\
embarras\0embarrass\0\
embarrased\0embarrassed\0\
embarrasing\0embarrassing\0\
embarrasment\0embarrassment\0\
embezelled\0embezzled\0\
emblamatic\0emblematic\0\
eminate\0emanate\0\
eminated\0emanated\0\
emision\0emission\0\
emited\0emitted\0\
emiting\0emitting\0\
emition\0emission, emotion\0\
emmediately\0immediately\0\
emmigrated\0emigrated, immigrated\0\
emminent\0eminent, imminent\0\
emminently\0eminently\0\
emmisaries\0emissaries\0\
emmisarries\0emissaries\0\
emmisarry\0emissary\0\
emmisary\0emissary\0\
emmision\0emission\0\
emmisions\0emissions\0\
emmited\0emitted\0\
emmiting\0emitting\0\
emmitted\0emitted\0\
emmitting\0emitting\0\
emnity\0enmity\0\
emperical\0empirical\0\
emphaised\0emphasised\0\
emphsis\0emphasis\0\
emphysyma\0emphysema\0\
empirial\0empirical, imperial\0\
emprisoned\0imprisoned\0\
enameld\0enameled\0\
enchancement\0enhancement\0\
encouraing\0encouraging\0\
encryptiion\0encryption\0\
encylopedia\0encyclopedia\0\
endevors\0endeavors\0\
endevour\0endeavour\0\
endig\0ending\0\
endolithes\0endoliths\0\
enduce\0induce\0\
ened\0need\0\
enflamed\0inflamed\0\
enforceing\0enforcing\0\
engagment\0engagement\0\
engeneer\0engineer\0\
engeneering\0engineering\0\
engieneer\0engineer\0\
engieneers\0engineers\0\
enlargment\0enlargement\0\
enlargments\0enlargements\0\
Enlish\0English, enlist\0\
enourmous\0enormous\0\
enourmously\0enormously\0\
ensconsed\0ensconced\0\
entaglements\0entanglements\0\
enteratinment\0entertainment\0\
enthusiatic\0enthusiastic\0\
entitity\0entity\0\
entitlied\0entitled\0\
entrepeneur\0entrepreneur\0\
entrepeneurs\0entrepreneurs\0\
enviorment\0environment\0\
enviormental\0environmental\0\
enviormentally\0environmentally\0\
enviorments\0environments\0\
enviornment\0environment\0\
enviornmental\0environmental\0\
enviornmentalist\0environmentalist\0\
enviornmentally\0environmentally\0\
enviornments\0environments\0\
enviroment\0environment\0\
enviromental\0environmental\0\
enviromentalist\0environmentalist\0\
enviromentally\0environmentally\0\
enviroments\0environments\0\
envolutionary\0evolutionary\0\
envrionments\0environments\0\
enxt\0next\0\
epidsodes\0episodes\0\
epsiode\0episode\0\
equialent\0equivalent\0\
equilibium\0equilibrium\0\
equilibrum\0equilibrium\0\
equiped\0equipped\0\
equippment\0equipment\0\
equitorial\0equatorial\0\
equivelant\0equivalent\0\
equivelent\0equivalent\0\
equivilant\0equivalent\0\
equivilent\0equivalent\0\
equivlalent\0equivalent\0\
erally\0orally, really\0\
eratic\0erratic\0\
eratically\0erratically\0\
eraticly\0erratically\0\
erested\0arrested, erected\0\
errupted\0erupted\0\
esential\0essential\0\
esitmated\0estimated\0\
esle\0else\0\
especialy\0especially\0\
essencial\0essential\0\
essense\0essence\0\
essentail\0essential\0\
essentialy\0essentially\0\
essentual\0essential\0\
essesital\0essential\0\
estabishes\0establishes\0\
establising\0establishing\0\
ethnocentricm\0ethnocentrism\0\
ethose\0those, ethos\0\
Europian\0European\0\
Europians\0Europeans\0\
Eurpean\0European\0\
Eurpoean\0European\0\
evenhtually\0eventually\0\
eventally\0eventually\0\
eventhough\0even though\0\
eventially\0eventually\0\
eventualy\0eventually\0\
everthing\0everything\0\
everytime\0every time\0\
everyting\0everything\0\
eveyr\0every\0\
evidentally\0evidently\0\
exagerate\0exaggerate\0\
exagerated\0exaggerated\0\
exagerates\0exaggerates\0\
exagerating\0exaggerating\0\
exagerrate\0exaggerate\0\
exagerrated\0exaggerated\0\
exagerrates\0exaggerates\0\
exagerrating\0exaggerating\0\
examinated\0examined\0\
exampt\0exempt\0\
exapansion\0expansion\0\
excact\0exact\0\
excange\0exchange\0\
excecute\0execute\0\
excecuted\0executed\0\
excecutes\0executes\0\
excecuting\0executing\0\
excecution\0execution\0\
excedded\0exceeded\0\
excelent\0excellent\0\
excell\0excel\0\
excellance\0excellence\0\
excellant\0excellent\0\
excells\0excels\0\
excercise\0exercise\0\
exchanching\0exchanging\0\
excisted\0existed\0\
exculsivly\0exclusively\0\
execising\0exercising\0\
exection\0execution\0\
exectued\0executed\0\
exeedingly\0exceedingly\0\
exelent\0excellent\0\
exellent\0excellent\0\
exemple\0example\0\
exept\0except\0\
exeptional\0exceptional\0\
exerbate\0exacerbate\0\
exerbated\0exacerbated\0\
exerciese\0exercises\0\
exerpt\0excerpt\0\
exerpts\0excerpts\0\
exersize\0exercise\0\
exerternal\0external\0\
exhalted\0exalted\0\
exhibtion\0exhibition\0\
exibition\0exhibition\0\
exibitions\0exhibitions\0\
exicting\0exciting\0\
exinct\0extinct\0\
existance\0existence\0\
existant\0existent\0\
existince\0existence\0\
exliled\0exiled\0\
exludes\0excludes\0\
exmaple\0example\0\
exonorate\0exonerate\0\
exoskelaton\0exoskeleton\0\
expalin\0explain\0\
expatriot\0expatriate\0\
expeced\0expected\0\
expecially\0especially\0\
expeditonary\0expeditionary\0\
expeiments\0experiments\0\
expell\0expel\0\
expells\0expels\0\
experiance\0experience\0\
experianced\0experienced\0\
expiditions\0expeditions\0\
expierence\0experience\0\
explaination\0explanation\0\
explaning\0explaining\0\
explictly\0explicitly\0\
exploititive\0exploitative\0\
explotation\0exploitation\0\
expropiated\0expropriated\0\
expropiation\0expropriation\0\
exressed\0expressed\0\
extemely\0extremely\0\
extention\0extension\0\
extentions\0extensions\0\
extered\0exerted\0\
extermist\0extremist\0\
extint\0extinct, extant\0\
extradiction\0extradition\0\
extraterrestial\0extraterrestrial\0\
extraterrestials\0extraterrestrials\0\
extravagent\0extravagant\0\
extrememly\0extremely\0\
extremeophile\0extremophile\0\
extremly\0extremely\0\
extrordinarily\0extraordinarily\0\
extrordinary\0extraordinary\0\
eyar\0year, eyas\0\
eyars\0years, eyas\0\
eyasr\0years, eyas\0\
faciliate\0facilitate\0\
faciliated\0facilitated\0\
faciliates\0facilitates\0\
facilites\0facilities\0\
facillitate\0facilitate\0\
facinated\0fascinated\0\
facist\0fascist\0\
familes\0families\0\
familliar\0familiar\0\
famoust\0famous\0\
fanatism\0fanaticism\0\
Farenheit\0Fahrenheit\0\
fatc\0fact\0\
faught\0fought\0\
favoutrable\0favourable\0\
feasable\0feasible\0\
Febuary\0February\0\
Feburary\0February\0\
fedreally\0federally\0\
feromone\0pheromone\0\
fertily\0fertility\0\
fianite\0finite\0\
fianlly\0finally\0\
ficticious\0fictitious\0\
fictious\0fictitious\0\
fidn\0find\0\
fiel\0feel, field, file, phial\0\
fiels\0feels, fields, files, phials\0\
fiercly\0fiercely\0\
fightings\0fighting\0\
filiament\0filament\0\
fimilies\0families\0\
finacial\0financial\0\
finaly\0finally\0\
financialy\0financially\0\
firends\0friends\0\
firts\0flirts, first\0\
fisionable\0fissionable\0\
flamable\0flammable\0\
flawess\0flawless\0\
fleed\0fled, freed\0\
Flemmish\0Flemish\0\
florescent\0fluorescent\0\
flourescent\0fluorescent\0\
flourine\0fluorine\0\
flourishment\0flourishing\0\
fluorish\0flourish\0\
follwoing\0following\0\
folowing\0following\0\
fomed\0formed\0\
fomr\0from, form\0\
fonetic\0phonetic\0\
fontrier\0fontier\0\
foootball\0football\0\
forbad\0forbade\0\
forbiden\0forbidden\0\
foreward\0foreword\0\
forfiet\0forfeit\0\
forhead\0forehead\0\
foriegn\0foreign\0\
Formalhaut\0Fomalhaut\0\
formallize\0formalize\0\
formallized\0formalized\0\
formaly\0formally, formerly\0\
formelly\0formerly\0\
formidible\0formidable\0\
formost\0foremost\0\
forsaw\0foresaw\0\
forseeable\0foreseeable\0\
fortelling\0foretelling\0\
forunner\0forerunner\0\
foucs\0focus\0\
foudn\0found\0\
fougth\0fought\0\
foundaries\0foundries\0\
foundary\0foundry\0\
Foundland\0Newfoundland\0\
fourties\0forties\0\
fourty\0forty\0\
fouth\0fourth\0\
foward\0forward\0\
Fransiscan\0Franciscan\0\
Fransiscans\0Franciscans\0\
freind\0friend\0\
freindly\0friendly\0\
frequentily\0frequently\0\
frome\0from\0\
fromed\0formed\0\
froniter\0frontier\0\
fucntion\0function\0\
fucntioning\0functioning\0\
fufill\0fulfill\0\
fufilled\0fulfilled\0\
fulfiled\0fulfilled\0\
fullfill\0fulfill\0\
fullfilled\0fulfilled\0\
fundametal\0fundamental\0\
fundametals\0fundamentals\0\
funguses\0fungi\0\
funtion\0function\0\
furuther\0further\0\
futher\0further\0\
futhermore\0furthermore\0\
futhroc\0futhark, futhorc\0\
gae\0game, Gael, gale\0\
galatic\0galactic\0\
Galations\0Galatians\0\
gallaxies\0galaxies\0\
galvinized\0galvanized\0\
Gameboy\0Game Boy\0\
ganerate\0generate\0\
ganes\0games\0\
ganster\0gangster\0\
garantee\0guarantee\0\
garanteed\0guaranteed\0\
garantees\0guarantees\0\
gardai\0gardaí\0\
garnison\0garrison\0\
gauarana\0guaraná\0\
gaurantee\0guarantee\0\
gauranteed\0guaranteed\0\
gaurantees\0guarantees\0\
gaurd\0guard, gourd\0\
gaurentee\0guarantee\0\
gaurenteed\0guaranteed\0\
gaurentees\0guarantees\0\
geneological\0genealogical\0\
geneologies\0genealogies\0\
geneology\0genealogy\0\
generaly\0generally\0\
generatting\0generating\0\
genialia\0genitalia\0\
geographicial\0geographical\0\
geometrician\0geometer\0\
geometricians\0geometers\0\
gerat\0great\0\
Ghandi\0Gandhi\0\
glight\0flight\0\
gnawwed\0gnawed\0\
godess\0goddess\0\
godesses\0goddesses\0\
Godounov\0Godunov\0\
gogin\0going, Gauguin\0\
goign\0going\0\
gonig\0going\0\
Gothenberg\0Gothenburg\0\
Gottleib\0Gottlieb\0\
gouvener\0governor\0\
govement\0government\0\
govenment\0government\0\
govenrment\0government\0\
goverance\0governance\0\
goverment\0government\0\
govermental\0governmental\0\
governer\0governor\0\
governmnet\0government\0\
govorment\0government\0\
govormental\0governmental\0\
govornment\0government\0\
gracefull\0graceful\0\
graet\0great\0\
grafitti\0graffiti\0\
gramatically\0grammatically\0\
grammaticaly\0grammatically\0\
grammer\0grammar\0\
grat\0great\0\
gratuitious\0gratuitous\0\
greatful\0grateful\0\
greatfully\0gratefully\0\
greif\0grief\0\
gridles\0griddles\0\
gropu\0group\0\
grwo\0grow\0\
Guaduloupe\0Guadalupe, Guadeloupe\0\
Guadulupe\0Guadalupe, Guadeloupe\0\
guage\0gauge\0\
guarentee\0guarantee\0\
guarenteed\0guaranteed\0\
guarentees\0guarantees\0\
Guatamala\0Guatemala\0\
Guatamalan\0Guatemalan\0\
guerrila\0guerrilla\0\
guerrilas\0guerrillas\0\
guidence\0guidance\0\
Guilia\0Giulia\0\
Guilio\0Giulio\0\
Guiness\0Guinness\0\
Guiseppe\0Giuseppe\0\
gunanine\0guanine\0\
gurantee\0guarantee\0\
guranteed\0guaranteed\0\
gurantees\0guarantees\0\
guttaral\0guttural\0\
gutteral\0guttural\0\
habaeus\0habeas\0\
habeus\0habeas\0\
Habsbourg\0Habsburg\0\
haemorrage\0haemorrhage\0\
haev\0have, heave\0\
halarious\0hilarious\0\
Hallowean\0Hallowe'en, Halloween\0\
halp\0help\0\
hapen\0happen\0\
hapened\0happened\0\
hapening\0happening\0\
happend\0happened\0\
happended\0happened\0\
happenned\0happened\0\
harased\0harassed\0\
harases\0harasses\0\
harasment\0harassment\0\
harasments\0harassments\0\
harassement\0harassment\0\
harras\0harass\0\
harrased\0harassed\0\
harrases\0harasses\0\
harrasing\0harassing\0\
harrasment\0harassment\0\
harrasments\0harassments\0\
harrassed\0harassed\0\
harrasses\0harassed\0\
harrassing\0harassing\0\
harrassment\0harassment\0\
harrassments\0harassments\0\
hasnt\0hasn't\0\
Hatian\0Haitian\0\
haviest\0heaviest\0\
headquarer\0headquarter\0\
headquater\0headquarter\0\
headquatered\0headquartered\0\
headquaters\0headquarters\0\
healthercare\0healthcare\0\
heared\0heard\0\
heathy\0healthy\0\
Heidelburg\0Heidelberg\0\
heigher\0higher\0\
heirarchy\0hierarchy\0\
heiroglyphics\0hieroglyphics\0\
helment\0helmet\0\
helpfull\0helpful\0\
helpped\0helped\0\
hemmorhage\0hemorrhage\0\
herad\0heard, Hera\0\
heridity\0heredity\0\
heroe\0hero\0\
heros\0heroes\0\
hertiage\0heritage\0\
hertzs\0hertz\0\
hesistant\0hesitant\0\
heterogenous\0heterogeneous\0\
hieght\0height\0\
hierachical\0hierarchical\0\
hierachies\0hierarchies\0\
hierachy\0hierarchy\0\
hierarcical\0hierarchical\0\
hierarcy\0hierarchy\0\
hieroglph\0hieroglyph\0\
hieroglphs\0hieroglyphs\0\
higer\0higher\0\
higest\0highest\0\
higway\0highway\0\
hillarious\0hilarious\0\
himselv\0himself\0\
hinderance\0hindrance\0\
hinderence\0hindrance\0\
hindrence\0hindrance\0\
hipopotamus\0hippopotamus\0\
hismelf\0himself\0\
histocompatability\0histocompatibility\0\
historicians\0historians\0\
hitsingles\0hit singles\0\
holf\0hold\0\
holliday\0holiday\0\
homestate\0home state\0\
homogeneize\0homogenize\0\
homogeneized\0homogenized\0\
honory\0honorary\0\
horrifing\0horrifying\0\
hosited\0hoisted\0\
hospitible\0hospitable\0\
hounour\0honour\0\
housr\0hours, house\0\
howver\0however\0\
hsitorians\0historians\0\
hstory\0history\0\
hten\0then, hen, the\0\
htere\0there, here\0\
htey\0they\0\
htikn\0think\0\
hting\0thing\0\
htink\0think\0\
htis\0this\0\
humer\0humor, humour\0\
humerous\0humorous, humerus\0\
huminoid\0humanoid\0\
humoural\0humoral\0\
humurous\0humorous\0\
husban\0husband\0\
hvae\0have\0\
hvaing\0having\0\
hvea\0have, heave\0\
hwihc\0which\0\
hwile\0while\0\
hwole\0whole\0\
hydogen\0hydrogen\0\
hydropile\0hydrophile\0\
hydropilic\0hydrophilic\0\
hydropobe\0hydrophobe\0\
hydropobic\0hydrophobic\0\
hygeine\0hygiene\0\
hypocracy\0hypocrisy\0\
hypocrasy\0hypocrisy\0\
hypocricy\0hypocrisy\0\
hypocrit\0hypocrite\0\
hypocrits\0hypocrites\0\
iconclastic\0iconoclastic\0\
idaeidae\0idea\0\
idaes\0ideas\0\
idealogies\0ideologies\0\
idealogy\0ideology\0\
identicial\0identical\0\
identifers\0identifiers\0\
ideosyncratic\0idiosyncratic\0\
idesa\0ideas, ides\0\
idiosyncracy\0idiosyncrasy\0\
Ihaca\0Ithaca\0\
illegimacy\0illegitimacy\0\
illegitmate\0illegitimate\0\
illess\0illness\0\
illiegal\0illegal\0\
illution\0illusion\0\
ilness\0illness\0\
ilogical\0illogical\0\
imagenary\0imaginary\0\
imagin\0imagine\0\
imaginery\0imaginary, imagery\0\
imanent\0eminent, imminent\0\
imcomplete\0incomplete\0\
imediately\0immediately\0\
imense\0immense\0\
imigrant\0emigrant, immigrant\0\
imigrated\0emigrated, immigrated\0\
imigration\0emigration, immigration\0\
iminent\0eminent, imminent, immanent\0\
immediatley\0immediately\0\
immediatly\0immediately\0\
immidately\0immediately\0\
immidiately\0immediately\0\
immitate\0imitate\0\
immitated\0imitated\0\
immitating\0imitating\0\
immitator\0imitator\0\
immunosupressant\0immunosuppressant\0\
impecabbly\0impeccably\0\
impedence\0impedance\0\
implamenting\0implementing\0\
impliment\0implement\0\
implimented\0implemented\0\
imploys\0employs\0\
importamt\0important\0\
impressario\0impresario\0\
imprioned\0imprisoned\0\
imprisonned\0imprisoned\0\
improvision\0improvisation\0\
improvments\0improvements\0\
inablility\0inability\0\
inaccessable\0inaccessible\0\
inadiquate\0inadequate\0\
inadquate\0inadequate\0\
inadvertant\0inadvertent\0\
inadvertantly\0inadvertently\0\
inagurated\0inaugurated\0\
inaguration\0inauguration\0\
inappropiate\0inappropriate\0\
inaugures\0inaugurates\0\
inbalance\0imbalance\0\
inbalanced\0imbalanced\0\
inbetween\0between\0\
incarcirated\0incarcerated\0\
incidentially\0incidentally\0\
incidently\0incidentally\0\
inclreased\0increased\0\
includ\0include\0\
includng\0including\0\
incompatabilities\0incompatibilities\0\
incompatability\0incompatibility\0\
incompatable\0incompatible\0\
incompatablities\0incompatibilities\0\
incompatablity\0incompatibility\0\
incompatiblities\0incompatibilities\0\
incompatiblity\0incompatibility\0\
incompetance\0incompetence\0\
incompetant\0incompetent\0\
incomptable\0incompatible\0\
incomptetent\0incompetent\0\
inconsistant\0inconsistent\0\
incoroporated\0incorporated\0\
incorperation\0incorporation\0\
incorportaed\0incorporated\0\
incorprates\0incorporates\0\
incorruptable\0incorruptible\0\
incramentally\0incrementally\0\
increadible\0incredible\0\
incredable\0incredible\0\
inctroduce\0introduce\0\
inctroduced\0introduced\0\
incuding\0including\0\
incunabla\0incunabula\0\
indefinately\0indefinitely\0\
indefineable\0undefinable\0\
indefinitly\0indefinitely\0\
indentical\0identical\0\
indepedantly\0independently\0\
indepedence\0independence\0\
independance\0independence\0\
independant\0independent\0\
independantly\0independently\0\
independece\0independence\0\
independendet\0independent\0\
indespensable\0indispensable\0\
indespensible\0indispensable\0\
indictement\0indictment\0\
indigineous\0indigenous\0\
indipendence\0independence\0\
indipendent\0independent\0\
indipendently\0independently\0\
indispensible\0indispensable\0\
indisputible\0indisputable\0\
indisputibly\0indisputably\0\
indite\0indict\0\
individualy\0individually\0\
indpendent\0independent\0\
indpendently\0independently\0\
indulgue\0indulge\0\
indutrial\0industrial\0\
indviduals\0individuals\0\
inefficienty\0inefficiently\0\
inevatible\0inevitable\0\
inevitible\0inevitable\0\
inevititably\0inevitably\0\
infalability\0infallibility\0\
infallable\0infallible\0\
infectuous\0infectious\0\
infered\0inferred\0\
infilitrate\0infiltrate\0\
infilitrated\0infiltrated\0\
infilitration\0infiltration\0\
infinit\0infinite\0\
inflamation\0inflammation\0\
influencial\0influential\0\
influented\0influenced\0\
infomation\0information\0\
informtion\0information\0\
infrantryman\0infantryman\0\
infrigement\0infringement\0\
ingenius\0ingenious\0\
ingreediants\0ingredients\0\
inhabitans\0inhabitants\0\
inherantly\0inherently\0\
inheritage\0heritage, inheritance\0\
inheritence\0inheritance\0\
inital\0initial\0\
initally\0initially\0\
initation\0initiation\0\
initiaitive\0initiative\0\
inlcuding\0including\0\
inmigrant\0immigrant\0\
inmigrants\0immigrants\0\
innoculated\0inoculated\0\
inocence\0innocence\0\
inofficial\0unofficial\0\
inot\0into\0\
inpeach\0impeach\0\
inpolite\0impolite\0\
inprisonment\0imprisonment\0\
inproving\0improving\0\
insectiverous\0insectivorous\0\
insensative\0insensitive\0\
inseperable\0inseparable\0\
insistance\0insistence\0\
insitution\0institution\0\
insitutions\0institutions\0\
inspite\0in spite, inspire\0\
instade\0instead\0\
instatance\0instance\0\
institue\0institute\0\
instuction\0instruction\0\
instuments\0instruments\0\
instutionalized\0institutionalized\0\
instutions\0intuitions\0\
insurence\0insurance\0\
intelectual\0intellectual\0\
inteligence\0intelligence\0\
inteligent\0intelligent\0\
intenational\0international\0\
intented\0intended, indented\0\
intepretation\0interpretation\0\
intepretator\0interpretor\0\
interational\0international\0\
interbread\0interbreed, interbred\0\
interchangable\0interchangeable\0\
interchangably\0interchangeably\0\
intercontinetal\0intercontinental\0\
intered\0interred, interned\0\
interelated\0interrelated\0\
interferance\0interference\0\
interfereing\0interfering\0\
intergrated\0integrated\0\
intergration\0integration\0\
interm\0interim\0\
internation\0international\0\
interpet\0interpret\0\
interrim\0interim\0\
interrugum\0interregnum\0\
intertaining\0entertaining\0\
interupt\0interrupt\0\
intervines\0intervenes\0\
intevene\0intervene\0\
intial\0initial\0\
intially\0initially\0\
intrduced\0introduced\0\
intrest\0interest\0\
introdued\0introduced\0\
intruduced\0introduced\0\
intrument\0instrument\0\
intrumental\0instrumental\0\
intruments\0instruments\0\
intrusted\0entrusted\0\
intutive\0intuitive\0\
intutively\0intuitively\0\
inudstry\0industry\0\
inumerable\0enumerable, innumerable\0\
inventer\0inventor\0\
invertibrates\0invertebrates\0\
investingate\0investigate\0\
involvment\0involvement\0\
irelevent\0irrelevant\0\
iresistable\0irresistible\0\
iresistably\0irresistibly\0\
iresistible\0irresistible\0\
iresistibly\0irresistibly\0\
iritable\0irritable\0\
iritated\0irritated\0\
ironicly\0ironically\0\
irregardless\0regardless\0\
irrelevent\0irrelevant\0\
irreplacable\0irreplaceable\0\
irresistable\0irresistible\0\
irresistably\0irresistibly\0\
isnt\0isn't\0\
Israelies\0Israelis\0\
issueing\0issuing\0\
itnroduced\0introduced\0\
iunior\0junior\0\
iwll\0will\0\
iwth\0with\0\
Janurary\0January\0\
Januray\0January\0\
Japanes\0Japanese\0\
jaques\0jacques\0\
jeapardy\0jeopardy\0\
jewllery\0jewellery\0\
Johanine\0Johannine\0\
jorunal\0journal\0\
Jospeh\0Joseph\0\
jouney\0journey\0\
journied\0journeyed\0\
journies\0journeys\0\
jstu\0just\0\
jsut\0just\0\
Juadaism\0Judaism\0\
Juadism\0Judaism\0\
judical\0judicial\0\
judisuary\0judiciary\0\
juducial\0judicial\0\
juristiction\0jurisdiction\0\
juristictions\0jurisdictions\0\
kindergarden\0kindergarten\0\
klenex\0kleenex\0\
knifes\0knives\0\
knive\0knife\0\
knowlege\0knowledge\0\
knowlegeable\0knowledgeable\0\
knwo\0know\0\
knwos\0knows\0\
konw\0know\0\
konws\0knows\0\
kwno\0know\0\
labatory\0lavatory, laboratory\0\
labled\0labelled, labeled\0\
labratory\0laboratory\0\
laguage\0language\0\
laguages\0languages\0\
larg\0large\0\
largst\0largest\0\
larrry\0larry\0\
lastr\0last\0\
lattitude\0latitude\0\
launchs\0launch, launches\0\
launhed\0launched\0\
lavae\0larvae\0\
layed\0laid\0\
lazyness\0laziness\0\
leage\0league\0\
leanr\0lean, learn, leaner\0\
leathal\0lethal\0\
lefted\0left\0\
legitamate\0legitimate\0\
legitmate\0legitimate\0\
leibnitz\0leibniz\0\
lenght\0length\0\
leran\0learn\0\
lerans\0learns\0\
leutenant\0lieutenant\0\
levetate\0levitate\0\
levetated\0levitated\0\
levetates\0levitates\0\
levetating\0levitating\0\
levle\0level\0\
liasion\0liaison\0\
liason\0liaison\0\
liasons\0liaisons\0\
libary\0library\0\
libell\0libel\0\
libguistic\0linguistic\0\
libguistics\0linguistics\0\
libitarianisn\0libertarianism\0\
lible\0libel, liable\0\
lieing\0lying\0\
liek\0like\0\
liekd\0liked\0\
liesure\0leisure\0\
lieuenant\0lieutenant\0\
lieved\0lived\0\
liftime\0lifetime\0\
lightyear\0light year\0\
lightyears\0light years\0\
likelyhood\0likelihood\0\
linnaena\0linnaean\0\
lippizaner\0lipizzaner\0\
liquify\0liquefy\0\
liscense\0license, licence\0\
lisence\0license, licence\0\
lisense\0license, licence\0\
listners\0listeners\0\
litature\0literature\0\
literaly\0literally\0\
literture\0literature\0\
littel\0little\0\
litterally\0literally\0\
liuke\0like\0\
livley\0lively\0\
lmits\0limits\0\
loev\0love\0\
lonelyness\0loneliness\0\
longitudonal\0longitudinal\0\
lonley\0lonely\0\
lonly\0lonely, only\0\
loosing\0losing\0\
lotharingen\0lothringen\0\
lsat\0last\0\
lukid\0likud\0\
lveo\0love\0\
lvoe\0love\0\
Lybia\0Libya\0\
maching\0machine, marching, matching\0\
mackeral\0mackerel\0\
magasine\0magazine\0\
magincian\0magician\0\
magnificient\0magnificent\0\
magolia\0magnolia\0\
mailny\0mainly\0\
maintainance\0maintenance\0\
maintainence\0maintenance\0\
maintance\0maintenance\0\
maintenence\0maintenance\0\
maintinaing\0maintaining\0\
maintioned\0mentioned\0\
majoroty\0majority\0\
maked\0marked, made\0\
makse\0makes\0\
Malcom\0Malcolm\0\
maltesian\0Maltese\0\
mamal\0mammal\0\
mamalian\0mammalian\0\
managable\0manageable, manageably\0\
managment\0management\0\
maneouvre\0manoeuvre\0\
maneouvred\0manoeuvred\0\
maneouvres\0manoeuvres\0\
maneouvring\0manoeuvring\0\
manisfestations\0manifestations\0\
manoeuverability\0maneuverability\0\
manouver\0maneuver, manoeuvre\0\
manouverability\0maneuverability, manoeuvrability, manoeuverability\0\
manouverable\0maneuverable, manoeuvrable\0\
manouvers\0maneuvers, manoeuvres\0\
mantained\0maintained\0\
manuever\0maneuver, manoeuvre\0\
manuevers\0maneuvers, manoeuvres\0\
manufacturedd\0manufactured\0\
manufature\0manufacture\0\
manufatured\0manufactured\0\
manufaturing\0manufacturing\0\
manuver\0maneuver\0\
mariage\0marriage\0\
marjority\0majority\0\
markes\0marks\0\
marketting\0marketing\0\
marmelade\0marmalade\0\
marrage\0marriage\0\
marraige\0marriage\0\
marrtyred\0martyred\0\
marryied\0married\0\
Massachussets\0Massachusetts\0\
Massachussetts\0Massachusetts\0\
massmedia\0mass media\0\
masterbation\0masturbation\0\
mataphysical\0metaphysical\0\
materalists\0materialist\0\
mathamatics\0mathematics\0\
mathematican\0mathematician\0\
mathematicas\0mathematics\0\
matheticians\0mathematicians\0\
mathmatically\0mathematically\0\
mathmatician\0mathematician\0\
mathmaticians\0mathematicians\0\
mccarthyst\0mccarthyist\0\
mchanics\0mechanics\0\
meaninng\0meaning\0\
mear\0wear, mere, mare\0\
mechandise\0merchandise\0\
medacine\0medicine\0\
medeival\0medieval\0\
medevial\0medieval\0\
mediciney\0mediciny\0\
medievel\0medieval\0\
mediterainnean\0mediterranean\0\
Mediteranean\0Mediterranean\0\
meerkrat\0meerkat\0\
melieux\0milieux\0\
membranaphone\0membranophone\0\
memeber\0member\0\
menally\0mentally\0\
meranda\0veranda, Miranda\0\
mercentile\0mercantile\0\
messanger\0messenger\0\
messenging\0messaging\0\
metalic\0metallic\0\
metalurgic\0metallurgic\0\
metalurgical\0metallurgical\0\
metalurgy\0metallurgy\0\
metamorphysis\0metamorphosis\0\
metaphoricial\0metaphorical\0\
meterologist\0meteorologist\0\
meterology\0meteorology\0\
methaphor\0metaphor\0\
methaphors\0metaphors\0\
Michagan\0Michigan\0\
micoscopy\0microscopy\0\
midwifes\0midwives\0\
mileau\0milieu\0\
milennia\0millennia\0\
milennium\0millennium\0\
mileu\0milieu\0\
miliary\0military\0\
milion\0million\0\
miliraty\0military\0\
millenia\0millennia\0\
millenial\0millennial\0\
millenialism\0millennialism\0\
millenium\0millennium\0\
millepede\0millipede\0\
millioniare\0millionaire\0\
millitary\0military\0\
millon\0million\0\
miltary\0military\0\
minature\0miniature\0\
minerial\0mineral\0\
miniscule\0minuscule\0\
ministery\0ministry\0\
minstries\0ministries\0\
minstry\0ministry\0\
minumum\0minimum\0\
mirrorred\0mirrored\0\
miscelaneous\0miscellaneous\0\
miscellanious\0miscellaneous\0\
miscellanous\0miscellaneous\0\
mischeivous\0mischievous\0\
mischevious\0mischievous\0\
mischievious\0mischievous\0\
misdameanor\0misdemeanor\0\
misdameanors\0misdemeanors\0\
misdemenor\0misdemeanor\0\
misdemenors\0misdemeanors\0\
misfourtunes\0misfortunes\0\
misile\0missile\0\
Misouri\0Missouri\0\
mispell\0misspell\0\
mispelled\0misspelled\0\
mispelling\0misspelling\0\
missen\0mizzen\0\
Missisipi\0Mississippi\0\
Missisippi\0Mississippi\0\
missle\0missile\0\
missonary\0missionary\0\
misterious\0mysterious\0\
mistery\0mystery\0\
misteryous\0mysterious\0\
mkae\0make\0\
mkaes\0makes\0\
mkaing\0making\0\
mkea\0make\0\
moderm\0modem\0\
modle\0model\0\
moent\0moment\0\
moeny\0money\0\
mohammedans\0muslims\0\
moil\0mohel,soil\0\
moleclues\0molecules\0\
momento\0memento\0\
monestaries\0monasteries\0\
monestary\0monastery, monetary\0\
monickers\0monikers\0\
monolite\0monolithic\0\
Monserrat\0Montserrat\0\
montains\0mountains\0\
montanous\0mountainous\0\
Montnana\0Montana\0\
monts\0months\0\
montypic\0monotypic\0\
moreso\0more, more so\0\
morgage\0mortgage\0\
Morisette\0Morissette\0\
Morrisette\0Morissette\0\
morroccan\0moroccan\0\
morrocco\0morocco\0\
morroco\0morocco\0\
mortage\0mortgage\0\
mosture\0moisture\0\
motiviated\0motivated\0\
mounth\0month\0\
movei\0movie\0\
movment\0movement\0\
mroe\0more\0\
mucuous\0mucous\0\
muder\0murder\0\
mudering\0murdering\0\
muhammadan\0muslim\0\
multicultralism\0multiculturalism\0\
multipled\0multiplied\0\
multiplers\0multipliers\0\
munbers\0numbers\0\
muncipalities\0municipalities\0\
muncipality\0municipality\0\
munnicipality\0municipality\0\
muscels\0mussels, muscles\0\
muscial\0musical\0\
muscician\0musician\0\
muscicians\0musicians\0\
mutiliated\0mutilated\0\
myraid\0myriad\0\
mysef\0myself\0\
mysogynist\0misogynist\0\
mysogyny\0misogyny\0\
mysterous\0mysterious\0\
Mythraic\0Mithraic\0\
naieve\0naive\0\
Naploeon\0Napoleon\0\
Napolean\0Napoleon\0\
Napoleonian\0Napoleonic\0\
naturaly\0naturally\0\
naturely\0naturally\0\
naturual\0natural\0\
naturually\0naturally\0\
Nazereth\0Nazareth\0\
neccesarily\0necessarily\0\
neccesary\0necessary\0\
neccessarily\0necessarily\0\
neccessary\0necessary\0\
neccessities\0necessities\0\
necesarily\0necessarily\0\
necesary\0necessary\0\
necessiate\0necessitate\0\
neglible\0negligible\0\
negligable\0negligible\0\
negociate\0negotiate\0\
negociation\0negotiation\0\
negociations\0negotiations\0\
negotation\0negotiation\0\
neice\0niece, nice\0\
neigborhood\0neighborhood\0\
neigbour\0neighbour, neighbor\0\
neigbourhood\0neighbourhood\0\
neigbouring\0neighbouring, neighboring\0\
neigbours\0neighbours, neighbors\0\
neolitic\0neolithic\0\
nessasarily\0necessarily\0\
nessecary\0necessary\0\
nestin\0nesting\0\
neverthless\0nevertheless\0\
newletters\0newsletters\0\
Newyorker\0New Yorker\0\
nickle\0nickel\0\
nightfa;;\0nightfall\0\
nightime\0nighttime\0\
nineth\0ninth\0\
ninteenth\0nineteenth\0\
ninties\01990s\0\
ninty\0ninety\0\
nkow\0know\0\
nkwo\0know\0\
nmae\0name\0\
noncombatents\0noncombatants\0\
nonsence\0nonsense\0\
nontheless\0nonetheless\0\
noone\0no one\0\
norhern\0northern\0\
northen\0northern\0\
northereastern\0northeastern\0\
notabley\0notably\0\
noteable\0notable\0\
noteably\0notably\0\
noteriety\0notoriety\0\
noth\0north\0\
nothern\0northern\0\
noticable\0noticeable\0\
noticably\0noticeably\0\
noticeing\0noticing\0\
noticible\0noticeable\0\
notwhithstanding\0notwithstanding\0\
noveau\0nouveau\0\
Novermber\0November\0\
nowdays\0nowadays\0\
nowe\0now\0\
nto\0not\0\
nucular\0nuclear\0\
nuculear\0nuclear\0\
nuisanse\0nuisance\0\
Nullabour\0Nullarbor\0\
numberous\0numerous\0\
Nuremburg\0Nuremberg\0\
nusance\0nuisance\0\
nutritent\0nutrient\0\
nutritents\0nutrients\0\
nuturing\0nurturing\0\
obediance\0obedience\0\
obediant\0obedient\0\
obession\0obsession\0\
obssessed\0obsessed\0\
obstacal\0obstacle\0\
obstancles\0obstacles\0\
obstruced\0obstructed\0\
ocasion\0occasion\0\
ocasional\0occasional\0\
ocasionally\0occasionally\0\
ocasionaly\0occasionally\0\
ocasioned\0occasioned\0\
ocasions\0occasions\0\
ocassion\0occasion\0\
ocassional\0occasional\0\
ocassionally\0occasionally\0\
ocassionaly\0occasionally\0\
ocassioned\0occasioned\0\
ocassions\0occasions\0\
occaison\0occasion\0\
occassion\0occasion\0\
occassional\0occasional\0\
occassionally\0occasionally\0\
occassionaly\0occasionally\0\
occassioned\0occasioned\0\
occassions\0occasions\0\
occationally\0occasionally\0\
occour\0occur\0\
occurance\0occurrence\0\
occurances\0occurrences\0\
occured\0occurred\0\
occurence\0occurrence\0\
occurences\0occurrences\0\
occuring\0occurring\0\
occurr\0occur\0\
occurrance\0occurrence\0\
occurrances\0occurrences\0\
octohedra\0octahedra\0\
octohedral\0octahedral\0\
octohedron\0octahedron\0\
ocuntries\0countries\0\
ocuntry\0country\0\
ocurr\0occur\0\
ocurrance\0occurrence\0\
ocurred\0occurred\0\
ocurrence\0occurrence\0\
offcers\0officers\0\
offcially\0officially\0\
offereings\0offerings\0\
offical\0official\0\
offically\0officially\0\
officals\0officials\0\
officaly\0officially\0\
officialy\0officially\0\
offred\0offered\0\
oftenly\0often\0\
oging\0going, ogling\0\
ok\0OK\0\
omision\0omission\0\
omited\0omitted\0\
omiting\0omitting\0\
omlette\0omelette\0\
ommision\0omission\0\
ommited\0omitted\0\
ommiting\0omitting\0\
ommitted\0omitted\0\
ommitting\0omitting\0\
omniverous\0omnivorous\0\
omniverously\0omnivorously\0\
omre\0more\0\
onot\0note, not\0\
onyl\0only\0\
openess\0openness\0\
oponent\0opponent\0\
oportunity\0opportunity\0\
opose\0oppose\0\
oposite\0opposite\0\
oposition\0opposition\0\
oppenly\0openly\0\
oppinion\0opinion\0\
opponant\0opponent\0\
oppononent\0opponent\0\
oppositition\0opposition\0\
oppossed\0opposed\0\
opprotunity\0opportunity\0\
opression\0oppression\0\
opressive\0oppressive\0\
opthalmic\0ophthalmic\0\
opthalmologist\0ophthalmologist\0\
opthalmology\0ophthalmology\0\
opthamologist\0ophthalmologist\0\
optmizations\0optimizations\0\
optomism\0optimism\0\
orded\0ordered\0\
organim\0organism\0\
organistion\0organisation\0\
organiztion\0organization\0\
orgin\0origin, organ\0\
orginal\0original\0\
orginally\0originally\0\
orginize\0organise\0\
oridinarily\0ordinarily\0\
origanaly\0originally\0\
originall\0original, originally\0\
originaly\0originally\0\
originially\0originally\0\
originnally\0originally\0\
origional\0original\0\
orignally\0originally\0\
orignially\0originally\0\
otehr\0other\0\
oublisher\0publisher\0\
ouevre\0oeuvre\0\
oustanding\0outstanding\0\
overshaddowed\0overshadowed\0\
overthere\0over there\0\
overwelming\0overwhelming\0\
overwheliming\0overwhelming\0\
owrk\0work\0\
owudl\0would\0\
oxigen\0oxygen\0\
oximoron\0oxymoron\0\
p0enis\0penis\0\
paide\0paid\0\
paitience\0patience\0\
palce\0place, palace\0\
paleolitic\0paleolithic\0\
paliamentarian\0parliamentarian\0\
Palistian\0Palestinian\0\
Palistinian\0Palestinian\0\
Palistinians\0Palestinians\0\
pallete\0palette\0\
pamflet\0pamphlet\0\
pamplet\0pamphlet\0\
pantomine\0pantomime\0\
Papanicalou\0Papanicolaou\0\
paralel\0parallel\0\
paralell\0parallel\0\
paralelly\0parallelly\0\
paralely\0parallelly\0\
parallely\0parallelly\0\
paranthesis\0parenthesis\0\
paraphenalia\0paraphernalia\0\
parellels\0parallels\0\
parituclar\0particular\0\
parliment\0parliament\0\
parrakeets\0parakeets\0\
parralel\0parallel\0\
parrallel\0parallel\0\
parrallell\0parallel\0\
parrallelly\0parallelly\0\
parrallely\0parallelly\0\
partialy\0partially\0\
particually\0particularly\0\
particualr\0particular\0\
particuarly\0particularly\0\
particularily\0particularly\0\
particulary\0particularly\0\
pary\0party\0\
pased\0passed\0\
pasengers\0passengers\0\
passerbys\0passersby\0\
pasttime\0pastime\0\
pastural\0pastoral\0\
paticular\0particular\0\
pattented\0patented\0\
pavillion\0pavilion\0\
payed\0paid\0\
pblisher\0publisher\0\
pbulisher\0publisher\0\
peacefuland\0peaceful and\0\
peageant\0pageant\0\
peculure\0peculiar\0\
pedestrain\0pedestrian\0\
peformed\0performed\0\
peice\0piece\0\
Peloponnes\0Peloponnesus\0\
penatly\0penalty\0\
penerator\0penetrator\0\
penisula\0peninsula\0\
penisular\0peninsular\0\
penninsula\0peninsula\0\
penninsular\0peninsular\0\
pennisula\0peninsula\0\
Pennyslvania\0Pennsylvania\0\
pensinula\0peninsula\0\
peom\0poem\0\
peoms\0poems\0\
peopel\0people\0\
peotry\0poetry\0\
perade\0parade\0\
percepted\0perceived\0\
percieve\0perceive\0\
percieved\0perceived\0\
perenially\0perennially\0\
perfomance\0performance\0\
perfomers\0performers\0\
performence\0performance\0\
performes\0performed, performs\0\
perhasp\0perhaps\0\
perheaps\0perhaps\0\
perhpas\0perhaps\0\
peripathetic\0peripatetic\0\
peristent\0persistent\0\
perjery\0perjury\0\
perjorative\0pejorative\0\
permanant\0permanent\0\
permenant\0permanent\0\
permenantly\0permanently\0\
permissable\0permissible\0\
perogative\0prerogative\0\
peronal\0personal\0\
perosnality\0personality\0\
perphas\0perhaps\0\
perpindicular\0perpendicular\0\
perseverence\0perseverance\0\
persistance\0persistence\0\
persistant\0persistent\0\
personel\0personnel, personal\0\
personell\0personnel\0\
personnell\0personnel\0\
persuded\0persuaded\0\
persue\0pursue\0\
persued\0pursued\0\
persuing\0pursuing\0\
persuit\0pursuit\0\
persuits\0pursuits\0\
pertubation\0perturbation\0\
pertubations\0perturbations\0\
pessiary\0pessary\0\
petetion\0petition\0\
Pharoah\0Pharaoh\0\
phenomenom\0phenomenon\0\
phenomenonal\0phenomenal\0\
phenomenonly\0phenomenally\0\
phenomonenon\0phenomenon\0\
phenomonon\0phenomenon\0\
phenonmena\0phenomena\0\
Philipines\0Philippines\0\
philisopher\0philosopher\0\
philisophical\0philosophical\0\
philisophy\0philosophy\0\
Phillipine\0Philippine\0\
Phillipines\0Philippines\0\
Phillippines\0Philippines\0\
phillosophically\0philosophically\0\
philospher\0philosopher\0\
philosphies\0philosophies\0\
philosphy\0philosophy\0\
Phonecian\0Phoenecian\0\
phongraph\0phonograph\0\
phylosophical\0philosophical\0\
physicaly\0physically\0\
piblisher\0publisher\0\
pich\0pitch\0\
pilgrimmage\0pilgrimage\0\
pilgrimmages\0pilgrimages\0\
pinapple\0pineapple\0\
pinnaple\0pineapple\0\
pinoneered\0pioneered\0\
plagarism\0plagiarism\0\
planation\0plantation\0\
planed\0planned\0\
plantiff\0plaintiff\0\
plateu\0plateau\0\
plausable\0plausible\0\
playright\0playwright\0\
playwrite\0playwright\0\
playwrites\0playwrights\0\
pleasent\0pleasant\0\
plebicite\0plebiscite\0\
plesant\0pleasant\0\
poenis\0penis\0\
poeoples\0peoples\0\
poety\0poetry\0\
poisin\0poison\0\
polical\0political\0\
polinator\0pollinator\0\
polinators\0pollinators\0\
politican\0politician\0\
politicans\0politicians\0\
poltical\0political\0\
polute\0pollute\0\
poluted\0polluted\0\
polutes\0pollutes\0\
poluting\0polluting\0\
polution\0pollution\0\
polyphonyic\0polyphonic\0\
polysaccaride\0polysaccharide\0\
polysaccharid\0polysaccharide\0\
pomegranite\0pomegranate\0\
pomotion\0promotion\0\
poportional\0proportional\0\
popoulation\0population\0\
popularaty\0popularity\0\
populare\0popular\0\
populer\0popular\0\
portait\0portrait\0\
portayed\0portrayed\0\
portraing\0portraying\0\
Portugese\0Portuguese\0\
portuguease\0portuguese\0\
portugues\0Portuguese\0\
posess\0possess\0\
posessed\0possessed\0\
posesses\0possesses\0\
posessing\0possessing\0\
posession\0possession\0\
posessions\0possessions\0\
posion\0poison\0\
positon\0position, positron\0\
possable\0possible\0\
possably\0possibly\0\
posseses\0possesses\0\
possesing\0possessing\0\
possesion\0possession\0\
possessess\0possesses\0\
possibile\0possible\0\
possibilty\0possibility\0\
possiblility\0possibility\0\
possiblilty\0possibility\0\
possiblities\0possibilities\0\
possiblity\0possibility\0\
possition\0position\0\
Postdam\0Potsdam\0\
posthomous\0posthumous\0\
postion\0position\0\
postive\0positive\0\
potatos\0potatoes\0\
potrait\0portrait\0\
potrayed\0portrayed\0\
poulations\0populations\0\
poverful\0powerful\0\
poweful\0powerful\0\
powerfull\0powerful\0\
ppublisher\0publisher\0\
practial\0practical\0\
practially\0practically\0\
practicaly\0practically\0\
practicioner\0practitioner\0\
practicioners\0practitioners\0\
practicly\0practically\0\
practioner\0practitioner\0\
practioners\0practitioners\0\
prairy\0prairie\0\
prarie\0prairie\0\
praries\0prairies\0\
pratice\0practice\0\
preample\0preamble\0\
precedessor\0predecessor\0\
preceed\0precede\0\
preceeded\0preceded\0\
preceeding\0preceding\0\
preceeds\0precedes\0\
precentage\0percentage\0\
precice\0precise\0\
precisly\0precisely\0\
precurser\0precursor\0\
predecesors\0predecessors\0\
predicatble\0predictable\0\
predicitons\0predictions\0\
predomiantly\0predominately\0\
prefered\0preferred\0\
prefering\0preferring\0\
preferrably\0preferably\0\
pregancies\0pregnancies\0\
preiod\0period\0\
preliferation\0proliferation\0\
premeire\0premiere\0\
premeired\0premiered\0\
premillenial\0premillennial\0\
preminence\0preeminence\0\
premission\0permission\0\
Premonasterians\0Premonstratensians\0\
preocupation\0preoccupation\0\
prepair\0prepare\0\
prepartion\0preparation\0\
prepatory\0preparatory\0\
preperation\0preparation\0\
preperations\0preparations\0\
preriod\0period\0\
presedential\0presidential\0\
presense\0presence\0\
presidenital\0presidential\0\
presidental\0presidential\0\
presitgious\0prestigious\0\
prespective\0perspective\0\
prestigeous\0prestigious\0\
prestigous\0prestigious\0\
presumabely\0presumably\0\
presumibly\0presumably\0\
pretection\0protection\0\
prevelant\0prevalent\0\
preverse\0perverse\0\
previvous\0previous\0\
pricipal\0principal\0\
priciple\0principle\0\
priestood\0priesthood\0\
primarly\0primarily\0\
primative\0primitive\0\
primatively\0primitively\0\
primatives\0primitives\0\
primordal\0primordial\0\
principaly\0principality\0\
principial\0principal\0\
principlaity\0principality\0\
principly\0principally\0\
prinicipal\0principal\0\
privalege\0privilege\0\
privaleges\0privileges\0\
priveledges\0privileges\0\
privelege\0privilege\0\
priveleged\0privileged\0\
priveleges\0privileges\0\
privelige\0privilege\0\
priveliged\0privileged\0\
priveliges\0privileges\0\
privelleges\0privileges\0\
privilage\0privilege\0\
priviledge\0privilege\0\
priviledges\0privileges\0\
privledge\0privilege\0\
privte\0private\0\
probabilaty\0probability\0\
probablistic\0probabilistic\0\
probablly\0probably\0\
probalibity\0probability\0\
probaly\0probably\0\
probelm\0problem\0\
proccess\0process\0\
proccessing\0processing\0\
procede\0proceed, precede\0\
proceded\0proceeded, preceded\0\
procedes\0proceeds, precedes\0\
procedger\0procedure\0\
proceding\0proceeding, preceding\0\
procedings\0proceedings\0\
proceedure\0procedure\0\
proces\0process\0\
processer\0processor\0\
proclaimation\0proclamation\0\
proclamed\0proclaimed\0\
proclaming\0proclaiming\0\
proclomation\0proclamation\0\
profesion\0profusion, profession\0\
profesor\0professor\0\
professer\0professor\0\
proffesed\0professed\0\
proffesion\0profession\0\
proffesional\0professional\0\
proffesor\0professor\0\
profilic\0prolific\0\
progessed\0progressed\0\
programable\0programmable\0\
progrom\0pogrom, program\0\
progroms\0pogroms, programs\0\
prohabition\0prohibition\0\
prologomena\0prolegomena\0\
prominance\0prominence\0\
prominant\0prominent\0\
prominantly\0prominently\0\
prominately\0prominently, predominately\0\
promiscous\0promiscuous\0\
promotted\0promoted\0\
pronomial\0pronominal\0\
pronouced\0pronounced\0\
pronounched\0pronounced\0\
pronounciation\0pronunciation\0\
proove\0prove\0\
prooved\0proved\0\
prophacy\0prophecy\0\
propietary\0proprietary\0\
propmted\0prompted\0\
propoganda\0propaganda\0\
propogate\0propagate\0\
propogates\0propagates\0\
propogation\0propagation\0\
propostion\0proposition\0\
propotions\0proportions\0\
propper\0proper\0\
propperly\0properly\0\
proprietory\0proprietary\0\
proseletyzing\0proselytizing\0\
protaganist\0protagonist\0\
protaganists\0protagonists\0\
protocal\0protocol\0\
protoganist\0protagonist\0\
protrayed\0portrayed\0\
protruberance\0protuberance\0\
protruberances\0protuberances\0\
prouncements\0pronouncements\0\
provacative\0provocative\0\
provded\0provided\0\
provicial\0provincial\0\
provinicial\0provincial\0\
provisiosn\0provision\0\
provisonal\0provisional\0\
proximty\0proximity\0\
pseudononymous\0pseudonymous\0\
pseudonyn\0pseudonym\0\
psuedo\0pseudo\0\
psycology\0psychology\0\
psyhic\0psychic\0\
pubilsher\0publisher\0\
pubisher\0publisher\0\
publiaher\0publisher\0\
publically\0publicly\0\
publicaly\0publicly\0\
publicher\0publisher\0\
publihser\0publisher\0\
publisehr\0publisher\0\
publiser\0publisher\0\
publisger\0publisher\0\
publisheed\0published\0\
publisherr\0publisher\0\
publishher\0publisher\0\
publishor\0publisher\0\
publishre\0publisher\0\
publissher\0publisher\0\
publlisher\0publisher\0\
publsiher\0publisher\0\
publusher\0publisher\0\
puchasing\0purchasing\0\
Pucini\0Puccini\0\
Puertorrican\0Puerto Rican\0\
Puertorricans\0Puerto Ricans\0\
pulisher\0publisher\0\
pumkin\0pumpkin\0\
puplisher\0publisher\0\
puritannical\0puritanical\0\
purposedly\0purposely\0\
purpotedly\0purportedly\0\
pursuade\0persuade\0\
pursuaded\0persuaded\0\
pursuades\0persuades\0\
pususading\0persuading\0\
puting\0putting\0\
pwoer\0power\0\
pyscic\0psychic\0\
qtuie\0quite, quiet\0\
quantaty\0quantity\0\
quantitiy\0quantity\0\
quarantaine\0quarantine\0\
Queenland\0Queensland\0\
questonable\0questionable\0\
quicklyu\0quickly\0\
quinessential\0quintessential\0\
quitted\0quit\0\
quizes\0quizzes\0\
qutie\0quite, quiet\0\
rabinnical\0rabbinical\0\
racaus\0raucous\0\
radiactive\0radioactive\0\
radify\0ratify\0\
raelly\0really\0\
rarified\0rarefied\0\
reaccurring\0recurring\0\
reacing\0reaching\0\
reacll\0recall\0\
readmition\0readmission\0\
realitvely\0relatively\0\
realsitic\0realistic\0\
realtions\0relations\0\
realy\0really\0\
realyl\0really\0\
reasearch\0research\0\
rebiulding\0rebuilding\0\
rebllions\0rebellions\0\
rebounce\0rebound\0\
reccomend\0recommend\0\
reccomendations\0recommendations\0\
reccomended\0recommended\0\
reccomending\0recommending\0\
reccommend\0recommend\0\
reccommended\0recommended\0\
reccommending\0recommending\0\
reccuring\0recurring\0\
receeded\0receded\0\
receeding\0receding\0\
receivedfrom\0received from\0\
recepient\0recipient\0\
recepients\0recipients\0\
receving\0receiving\0\
rechargable\0rechargeable\0\
reched\0reached\0\
recide\0reside\0\
recided\0resided\0\
recident\0resident\0\
recidents\0residents\0\
reciding\0residing\0\
reciepents\0recipients\0\
reciept\0receipt\0\
recieve\0receive\0\
recieved\0received\0\
reciever\0receiver\0\
recievers\0receivers\0\
recieves\0receives\0\
recieving\0receiving\0\
recipiant\0recipient\0\
recipiants\0recipients\0\
recived\0received\0\
recivership\0receivership\0\
recogise\0recognise\0\
recogize\0recognize\0\
recomend\0recommend\0\
recomended\0recommended\0\
recomending\0recommending\0\
recomends\0recommends\0\
recommedations\0recommendations\0\
recompence\0recompense\0\
reconaissance\0reconnaissance\0\
reconcilation\0reconciliation\0\
reconized\0recognized\0\
reconnaisance\0reconnaissance\0\
reconnaissence\0reconnaissance\0\
recontructed\0reconstructed\0\
recordproducer\0record producer\0\
recquired\0required\0\
recrational\0recreational\0\
recrod\0record\0\
recuiting\0recruiting\0\
recuring\0recurring\0\
recurrance\0recurrence\0\
rediculous\0ridiculous\0\
reedeming\0redeeming\0\
reenforced\0reinforced\0\
refect\0reflect\0\
refedendum\0referendum\0\
referal\0referral\0\
referece\0reference\0\
refereces\0references\0\
refered\0referred\0\
referemce\0reference\0\
referemces\0references\0\
referencs\0references\0\
referenece\0reference\0\
refereneced\0referenced\0\
refereneces\0references\0\
referiang\0referring\0\
refering\0referring\0\
refernce\0reference,references\0\
refernces\0references\0\
referrence\0reference\0\
referrences\0references\0\
referrs\0refers\0\
reffered\0referred\0\
refference\0reference\0\
reffering\0referring\0\
refrence\0reference\0\
refrences\0references\0\
refrers\0refers\0\
refridgeration\0refrigeration\0\
refridgerator\0refrigerator\0\
refromist\0reformist\0\
refusla\0refusal\0\
regardes\0regards\0\
regluar\0regular\0\
reguarly\0regularly\0\
regulaion\0regulation\0\
regulaotrs\0regulators\0\
regularily\0regularly\0\
rehersal\0rehearsal\0\
reicarnation\0reincarnation\0\
reigining\0reigning\0\
reknown\0renown\0\
reknowned\0renowned\0\
rela\0real\0\
relaly\0really\0\
relatiopnship\0relationship\0\
relativly\0relatively\0\
relected\0reelected\0\
releive\0relieve\0\
releived\0relieved\0\
releiver\0reliever\0\
releses\0releases\0\
relevence\0relevance\0\
relevent\0relevant\0\
reliablity\0reliability\0\
relient\0reliant\0\
religeous\0religious\0\
religous\0religious\0\
religously\0religiously\0\
relinqushment\0relinquishment\0\
relitavely\0relatively\0\
relized\0realised, realized\0\
relpacement\0replacement\0\
remaing\0remaining\0\
remeber\0remember\0\
rememberable\0memorable\0\
rememberance\0remembrance\0\
remembrence\0remembrance\0\
remenant\0remnant\0\
remenicent\0reminiscent\0\
reminent\0remnant\0\
reminescent\0reminiscent\0\
reminscent\0reminiscent\0\
reminsicent\0reminiscent\0\
rendevous\0rendezvous\0\
rendezous\0rendezvous\0\
renedered\0rende\0\
renewl\0renewal\0\
rennovate\0renovate\0\
rennovated\0renovated\0\
rennovating\0renovating\0\
rennovation\0renovation\0\
rentors\0renters\0\
reoccurrence\0recurrence\0\
reorganision\0reorganisation\0\
repatition\0repetition, repartition\0\
repblic\0republic\0\
repblican\0republican\0\
repblicans\0republicans\0\
repblics\0republics\0\
repectively\0respectively\0\
repeition\0repetition\0\
repentence\0repentance\0\
repentent\0repentant\0\
repeteadly\0repeatedly\0\
repetion\0repetition\0\
repid\0rapid\0\
reponse\0response\0\
reponsible\0responsible\0\
reportadly\0reportedly\0\
represantative\0representative\0\
representive\0representative\0\
representives\0representatives\0\
reproducable\0reproducible\0\
reprtoire\0repertoire\0\
repsectively\0respectively\0\
reptition\0repetition\0\
repubic\0republic\0\
repubican\0republican\0\
repubicans\0republicans\0\
repubics\0republics\0\
republi\0republic\0\
republian\0republican\0\
republians\0republicans\0\
republis\0republics\0\
repulic\0republic\0\
repulican\0republican\0\
repulicans\0republicans\0\
repulics\0republics\0\
requirment\0requirement\0\
requred\0required\0\
resaurant\0restaurant\0\
resembelance\0resemblance\0\
resembes\0resembles\0\
resemblence\0resemblance\0\
resevoir\0reservoir\0\
residental\0residential\0\
resignement\0resignment\0\
resistable\0resistible\0\
resistence\0resistance\0\
resistent\0resistant\0\
respectivly\0respectively\0\
responce\0response\0\
responibilities\0responsibilities\0\
responisble\0responsible\0\
responnsibilty\0responsibility\0\
responsability\0responsibility\0\
responsibile\0responsible\0\
responsibilites\0responsibilities\0\
responsiblities\0responsibilities\0\
responsiblity\0responsibility\0\
ressemblance\0resemblance\0\
ressemble\0resemble\0\
ressembled\0resembled\0\
ressemblence\0resemblance\0\
ressembling\0resembling\0\
resssurecting\0resurrecting\0\
ressurect\0resurrect\0\
ressurected\0resurrected\0\
ressurection\0resurrection\0\
ressurrection\0resurrection\0\
restarant\0restaurant\0\
restarants\0restaurants\0\
restaraunt\0restaurant\0\
restaraunteur\0restaurateur\0\
restaraunteurs\0restaurateurs\0\
restaraunts\0restaurants\0\
restauranteurs\0restaurateurs\0\
restauration\0restoration\0\
restauraunt\0restaurant\0\
resteraunt\0restaurant\0\
resteraunts\0restaurants\0\
resticted\0restricted\0\
restraunt\0restraint, restaurant\0\
resturant\0restaurant\0\
resturants\0restaurants\0\
resturaunt\0restaurant\0\
resturaunts\0restaurants\0\
resurecting\0resurrecting\0\
retalitated\0retaliated\0\
retalitation\0retaliation\0\
retreive\0retrieve\0\
returnd\0returned\0\
revaluated\0reevaluated\0\
reveiw\0review\0\
reveral\0reversal\0\
reversable\0reversible\0\
revolutionar\0revolutionary\0\
rewitten\0rewritten\0\
rewriet\0rewrite\0\
rference\0reference\0\
rferences\0references\0\
rhymme\0rhyme\0\
rhythem\0rhythm\0\
rhythim\0rhythm\0\
rhytmic\0rhythmic\0\
rigeur\0rigueur, rigour, rigor\0\
rigourous\0rigorous\0\
rininging\0ringing\0\
rised\0rose\0\
Rockerfeller\0Rockefeller\0\
rococco\0rococo\0\
rocord\0record\0\
roomate\0roommate\0\
rougly\0roughly\0\
rucuperate\0recuperate\0\
rudimentatry\0rudimentary\0\
rulle\0rule\0\
runing\0running\0\
runnung\0running\0\
russina\0Russian\0\
Russion\0Russian\0\
rwite\0write\0\
rythem\0rhythm\0\
rythim\0rhythm\0\
rythm\0rhythm\0\
rythmic\0rhythmic\0\
rythyms\0rhythms\0\
sacrafice\0sacrifice\0\
sacreligious\0sacrilegious\0\
sacrifical\0sacrificial\0\
saftey\0safety\0\
safty\0safety\0\
salery\0salary\0\
sanctionning\0sanctioning\0\
sandwhich\0sandwich\0\
Sanhedrim\0Sanhedrin\0\
santioned\0sanctioned\0\
sargant\0sergeant\0\
sargeant\0sergeant\0\
sasy\0says, sassy\0\
satelite\0satellite\0\
satelites\0satellites\0\
Saterday\0Saturday\0\
Saterdays\0Saturdays\0\
satisfactority\0satisfactorily\0\
satric\0satiric\0\
satrical\0satirical\0\
satrically\0satirically\0\
sattelite\0satellite\0\
sattelites\0satellites\0\
saught\0sought\0\
saveing\0saving\0\
saxaphone\0saxophone\0\
scaleable\0scalable\0\
scandanavia\0Scandinavia\0\
scaricity\0scarcity\0\
scavanged\0scavenged\0\
schedual\0schedule\0\
scholarhip\0scholarship\0\
scholarstic\0scholastic, scholarly\0\
scientfic\0scientific\0\
scientifc\0scientific\0\
scientis\0scientist\0\
scince\0science\0\
scinece\0science\0\
scirpt\0script\0\
scoll\0scroll\0\
screenwrighter\0screenwriter\0\
scrutinity\0scrutiny\0\
scuptures\0sculptures\0\
seach\0search\0\
seached\0searched\0\
seaches\0searches\0\
secceeded\0seceded, succeeded\0\
seceed\0succeed, secede\0\
seceeded\0succeeded, seceded\0\
secratary\0secretary\0\
secretery\0secretary\0\
sedereal\0sidereal\0\
seeked\0sought\0\
segementation\0segmentation\0\
seguoys\0segues\0\
seige\0siege\0\
seing\0seeing\0\
seinor\0senior\0\
seldomly\0seldom\0\
senarios\0scenarios\0\
sence\0sense, since\0\
senstive\0sensitive\0\
sensure\0censure\0\
seperate\0separate\0\
seperated\0separated\0\
seperately\0separately\0\
seperates\0separates\0\
seperating\0separating\0\
seperation\0separation\0\
seperatism\0separatism\0\
seperatist\0separatist\0\
sepina\0subpoena\0\
sepulchure\0sepulchre, sepulcher\0\
sepulcre\0sepulchre, sepulcher\0\
sergent\0sergeant\0\
settelement\0settlement\0\
settlment\0settlement\0\
severeal\0several\0\
severley\0severely\0\
severly\0severely\0\
sevice\0service\0\
shadasloo\0shadaloo\0\
shaddow\0shadow\0\
shadoloo\0shadaloo\0\
shamen\0shaman, shamans\0\
sheat\0sheath, sheet, cheat\0\
sheild\0shield\0\
sherif\0sheriff\0\
shineing\0shining\0\
shiped\0shipped\0\
shiping\0shipping\0\
shopkeeepers\0shopkeepers\0\
shorly\0shortly\0\
shortwhile\0short while\0\
shoudl\0should\0\
shoudln\0should, shouldn't\0\
shouldnt\0shouldn't\0\
shreak\0shriek\0\
shrinked\0shrunk\0\
sicne\0since\0\
sideral\0sidereal\0\
sieze\0seize, size\0\
siezed\0seized, sized\0\
siezing\0seizing, sizing\0\
siezure\0seizure\0\
siezures\0seizures\0\
siginificant\0significant\0\
signficant\0significant\0\
signficiant\0significant\0\
signfies\0signifies\0\
signifantly\0significantly\0\
significently\0significantly\0\
signifigant\0significant\0\
signifigantly\0significantly\0\
signitories\0signatories\0\
signitory\0signatory\0\
similarily\0similarly\0\
similiar\0similar\0\
similiarity\0similarity\0\
similiarly\0similarly\0\
simmilar\0similar\0\
simpley\0simply\0\
simplier\0simpler\0\
simultanous\0simultaneous\0\
simultanously\0simultaneously\0\
sincerley\0sincerely\0\
singsog\0singsong\0\
sinse\0sines, since\0\
Sionist\0Zionist\0\
Sionists\0Zionists\0\
Sixtin\0Sistine\0\
Skagerak\0Skagerrak\0\
skateing\0skating\0\
slaugterhouses\0slaughterhouses\0\
slighly\0slightly\0\
slippy\0slippery\0\
slowy\0slowly\0\
smae\0same\0\
smealting\0smelting\0\
smoe\0some\0\
sneeks\0sneaks\0\
snese\0sneeze\0\
socalism\0socialism\0\
socities\0societies\0\
soem\0some\0\
sofware\0software\0\
sohw\0show\0\
soilders\0soldiers\0\
solatary\0solitary\0\
soley\0solely\0\
soliders\0soldiers\0\
soliliquy\0soliloquy\0\
soluable\0soluble\0\
somene\0someone\0\
somtimes\0sometimes\0\
somwhere\0somewhere\0\
sophicated\0sophisticated\0\
sophmore\0sophomore\0\
sorceror\0sorcerer\0\
sorrounding\0surrounding\0\
sotry\0story\0\
sotyr\0satyr, story\0\
soudn\0sound\0\
soudns\0sounds\0\
sould\0could, should, sold, soul\0\
sountrack\0soundtrack\0\
sourth\0south\0\
sourthern\0southern\0\
souvenier\0souvenir\0\
souveniers\0souvenirs\0\
soveits\0soviets\0\
sovereignity\0sovereignty\0\
soverign\0sovereign\0\
soverignity\0sovereignty\0\
soverignty\0sovereignty\0\
spainish\0Spanish\0\
speach\0speech\0\
specfic\0specific\0\
speciallized\0specialised, specialized\0\
specif\0specific, specify\0\
specifiying\0specifying\0\
speciman\0specimen\0\
spectauclar\0spectacular\0\
spectaulars\0spectaculars\0\
spects\0aspects, expects\0\
spectum\0spectrum\0\
speices\0species\0\
spendour\0splendour\0\
spermatozoan\0spermatozoon\0\
spoace\0space\0\
sponser\0sponsor\0\
sponsered\0sponsored\0\
spontanous\0spontaneous\0\
sponzored\0sponsored\0\
spoonfulls\0spoonfuls\0\
sppeches\0speeches\0\
spreaded\0spread\0\
sprech\0speech\0\
spred\0spread\0\
spriritual\0spiritual\0\
spritual\0spiritual\0\
sqaure\0square\0\
stablility\0stability\0\
stainlees\0stainless\0\
staion\0station\0\
standars\0standards\0\
stange\0strange\0\
startegic\0strategic\0\
startegies\0strategies\0\
startegy\0strategy\0\
stateman\0statesman\0\
statememts\0statements\0\
statment\0statement\0\
steriods\0steroids\0\
sterotypes\0stereotypes\0\
stilus\0stylus\0\
stingent\0stringent\0\
stiring\0stirring\0\
stirrs\0stirs\0\
stlye\0style\0\
stomache\0stomach\0\
stong\0strong\0\
stopry\0story\0\
storeis\0stories\0\
storise\0stories\0\
stornegst\0strongest\0\
stoyr\0story\0\
stpo\0stop\0\
stradegies\0strategies\0\
stradegy\0strategy\0\
strat\0start, strata\0\
stratagically\0strategically\0\
streemlining\0streamlining\0\
stregth\0strength\0\
strenghen\0strengthen\0\
strenghened\0strengthened\0\
strenghening\0strengthening\0\
strenght\0strength\0\
strenghten\0strengthen\0\
strenghtened\0strengthened\0\
strenghtening\0strengthening\0\
strengtened\0strengthened\0\
strenous\0strenuous\0\
strictist\0strictest\0\
strikely\0strikingly\0\
strnad\0strand\0\
stroy\0story, destroy\0\
structual\0structural\0\
stubborness\0stubbornness\0\
stucture\0structure\0\
stuctured\0structured\0\
studdy\0study\0\
studing\0studying\0\
stuggling\0struggling\0\
sturcture\0structure\0\
subcatagories\0subcategories\0\
subcatagory\0subcategory\0\
subconsiously\0subconsciously\0\
subjudgation\0subjugation\0\
submachne\0submachine\0\
subpecies\0subspecies\0\
subsidary\0subsidiary\0\
subsiduary\0subsidiary\0\
subsquent\0subsequent\0\
subsquently\0subsequently\0\
substace\0substance\0\
substancial\0substantial\0\
substatial\0substantial\0\
substituded\0substituted\0\
substract\0subtract\0\
substracted\0subtracted\0\
substracting\0subtracting\0\
substraction\0subtraction\0\
substracts\0subtracts\0\
subtances\0substances\0\
subterranian\0subterranean\0\
suburburban\0suburban\0\
succceeded\0succeeded\0\
succcesses\0successes\0\
succedded\0succeeded\0\
succeded\0succeeded\0\
succeds\0succeeds\0\
succesful\0successful\0\
succesfully\0successfully\0\
succesfuly\0successfully\0\
succesion\0succession\0\
succesive\0successive\0\
successfull\0successful\0\
successully\0successfully\0\
succsess\0success\0\
succsessfull\0successful\0\
suceed\0succeed\0\
suceeded\0succeeded\0\
suceeding\0succeeding\0\
suceeds\0succeeds\0\
sucesful\0successful\0\
sucesfully\0successfully\0\
sucesfuly\0successfully\0\
sucesion\0succession\0\
sucess\0success\0\
sucesses\0successes\0\
sucessful\0successful\0\
sucessfull\0successful\0\
sucessfully\0successfully\0\
sucessfuly\0successfully\0\
sucession\0succession\0\
sucessive\0successive\0\
sucessor\0successor\0\
sucessot\0successor\0\
sucide\0suicide\0\
sucidial\0suicidal\0\
sufferage\0suffrage\0\
sufferred\0suffered\0\
sufferring\0suffering\0\
sufficent\0sufficient\0\
sufficently\0sufficiently\0\
sumary\0summary\0\
sunglases\0sunglasses\0\
suop\0soup\0\
superceeded\0superseded\0\
superintendant\0superintendent\0\
suphisticated\0sophisticated\0\
suplimented\0supplemented\0\
supose\0suppose\0\
suposed\0supposed\0\
suposedly\0supposedly\0\
suposes\0supposes\0\
suposing\0supposing\0\
supplamented\0supplemented\0\
suppliementing\0supplementing\0\
suppoed\0supposed\0\
supposingly\0supposedly\0\
suppy\0supply\0\
supress\0suppress\0\
supressed\0suppressed\0\
supresses\0suppresses\0\
supressing\0suppressing\0\
suprise\0surprise\0\
suprised\0surprised\0\
suprising\0surprising\0\
suprisingly\0surprisingly\0\
suprize\0surprise\0\
suprized\0surprised\0\
suprizing\0surprising\0\
suprizingly\0surprisingly\0\
surfce\0surface\0\
surley\0surly, surely\0\
suround\0surround\0\
surounded\0surrounded\0\
surounding\0surrounding\0\
suroundings\0surroundings\0\
surounds\0surrounds\0\
surplanted\0supplanted\0\
surpress\0suppress\0\
surpressed\0suppressed\0\
surprize\0surprise\0\
surprized\0surprised\0\
surprizing\0surprising\0\
surprizingly\0surprisingly\0\
surrended\0surrounded, surrendered\0\
surrepetitious\0surreptitious\0\
surrepetitiously\0surreptitiously\0\
surreptious\0surreptitious\0\
surreptiously\0surreptitiously\0\
surronded\0surrounded\0\
surrouded\0surrounded\0\
surrouding\0surrounding\0\
surrundering\0surrendering\0\
surveilence\0surveillance\0\
surveill\0surveil\0\
surveyer\0surveyor\0\
surviver\0survivor\0\
survivers\0survivors\0\
survivied\0survived\0\
suseptable\0susceptible\0\
suseptible\0susceptible\0\
suspention\0suspension\0\
swaer\0swear\0\
swaers\0swears\0\
swepth\0swept\0\
swiming\0swimming\0\
syas\0says\0\
symetrical\0symmetrical\0\
symetrically\0symmetrically\0\
symetry\0symmetry\0\
symettric\0symmetric\0\
symmetral\0symmetric\0\
symmetricaly\0symmetrically\0\
synagouge\0synagogue\0\
syncronization\0synchronization\0\
synonomous\0synonymous\0\
synonymns\0synonyms\0\
synphony\0symphony\0\
syphyllis\0syphilis\0\
sypmtoms\0symptoms\0\
syrap\0syrup\0\
sysmatically\0systematically\0\
sytem\0system\0\
sytle\0style\0\
tabacco\0tobacco\0\
tahn\0than\0\
taht\0that\0\
talekd\0talked\0\
targetted\0targeted\0\
targetting\0targeting\0\
tast\0taste\0\
tath\0that\0\
tattooes\0tattoos\0\
taxanomic\0taxonomic\0\
taxanomy\0taxonomy\0\
teached\0taught\0\
techician\0technician\0\
techicians\0technicians\0\
techiniques\0techniques\0\
technitian\0technician\0\
technnology\0technology\0\
technolgy\0technology\0\
teh\0the\0\
tehy\0they\0\
telelevision\0television\0\
televsion\0television\0\
telphony\0telephony\0\
temerature\0temperature\0\
tempalte\0template\0\
tempaltes\0templates\0\
temparate\0temperate\0\
temperarily\0temporarily\0\
temperment\0temperament\0\
tempertaure\0temperature\0\
temperture\0temperature\0\
temprary\0temporary\0\
tenacle\0tentacle\0\
tenacles\0tentacles\0\
tendacy\0tendency\0\
tendancies\0tendencies\0\
tendancy\0tendency\0\
tennisplayer\0tennis player\0\
tepmorarily\0temporarily\0\
terrestial\0terrestrial\0\
terriories\0territories\0\
terriory\0territory\0\
territorist\0terrorist\0\
territoy\0territory\0\
terroist\0terrorist\0\
testiclular\0testicular\0\
tghe\0the\0\
thast\0that, that's\0\
theather\0theater\0\
theese\0these\0\
theif\0thief\0\
theives\0thieves\0\
themselfs\0themselves\0\
themslves\0themselves\0\
ther\0there, their, the\0\
therafter\0thereafter\0\
therby\0thereby\0\
theri\0their\0\
theyre\0they're\0\
thgat\0that\0\
thge\0the\0\
thier\0their\0\
thign\0thing\0\
thigns\0things\0\
thigsn\0things\0\
thikn\0think\0\
thikning\0thinking, thickening\0\
thikns\0thinks\0\
thiunk\0think\0\
thn\0then\0\
thna\0than\0\
thne\0then\0\
thnig\0thing\0\
thnigs\0things\0\
thoughout\0throughout\0\
threatend\0threatened\0\
threatning\0threatening\0\
threee\0three\0\
threshhold\0threshold\0\
thrid\0third\0\
throrough\0thorough\0\
throughly\0thoroughly\0\
throught\0thought, through, throughout\0\
througout\0throughout\0\
thru\0through\0\
thsi\0this\0\
thsoe\0those\0\
thta\0that\0\
thyat\0that\0\
tiem\0time, Tim\0\
tihkn\0think\0\
tihs\0this\0\
timne\0time\0\
tiome\0time, tome\0\
tje\0the\0\
tjhe\0the\0\
tjpanishad\0upanishad\0\
tkae\0take\0\
tkaes\0takes\0\
tkaing\0taking\0\
tlaking\0talking\0\
tobbaco\0tobacco\0\
todays\0today's\0\
todya\0today\0\
toghether\0together\0\
toke\0took\0\
tolerence\0tolerance\0\
Tolkein\0Tolkien\0\
tomatos\0tomatoes\0\
tommorow\0tomorrow\0\
tommorrow\0tomorrow\0\
tongiht\0tonight\0\
toriodal\0toroidal\0\
tormenters\0tormentors\0\
tornadoe\0tornado\0\
torpeados\0torpedoes\0\
torpedos\0torpedoes\0\
tothe\0to the\0\
toubles\0troubles\0\
tounge\0tongue\0\
tourch\0torch, touch\0\
towords\0towards\0\
towrad\0toward\0\
tradionally\0traditionally\0\
traditionaly\0traditionally\0\
traditionnal\0traditional\0\
traditition\0tradition\0\
tradtionally\0traditionally\0\
trafficed\0trafficked\0\
trafficing\0trafficking\0\
trafic\0traffic\0\
trancendent\0transcendent\0\
trancending\0transcending\0\
tranform\0transform\0\
tranformed\0transformed\0\
transcendance\0transcendence\0\
transcendant\0transcendent\0\
transcendentational\0transcendental\0\
transcripting\0transcribing, transcription\0\
transending\0transcending\0\
transesxuals\0transsexuals\0\
transfered\0transferred\0\
transfering\0transferring\0\
transformaton\0transformation\0\
transistion\0transition\0\
translater\0translator\0\
translaters\0translators\0\
transmissable\0transmissible\0\
transporation\0transportation\0\
tremelo\0tremolo\0\
tremelos\0tremolos\0\
triguered\0triggered\0\
triology\0trilogy\0\
troling\0trolling\0\
troup\0troupe\0\
troups\0troupes, troops\0\
truely\0truly\0\
trustworthyness\0trustworthiness\0\
turnk\0turnkey, trunk\0\
Tuscon\0Tucson\0\
tust\0trust\0\
twelth\0twelfth\0\
twon\0town\0\
twpo\0two\0\
tyhat\0that\0\
tyhe\0they\0\
typcial\0typical\0\
typicaly\0typically\0\
tyranies\0tyrannies\0\
tyrany\0tyranny\0\
tyrranies\0tyrannies\0\
tyrrany\0tyranny\0\
ubiquitious\0ubiquitous\0\
ublisher\0publisher\0\
uise\0use\0\
Ukranian\0Ukrainian\0\
ultimely\0ultimately\0\
unacompanied\0unaccompanied\0\
unahppy\0unhappy\0\
unanymous\0unanimous\0\
unathorised\0unauthorised\0\
unavailible\0unavailable\0\
unballance\0unbalance\0\
unbeknowst\0unbeknownst\0\
unbeleivable\0unbelievable\0\
uncertainity\0uncertainty\0\
unchallengable\0unchallengeable\0\
unchangable\0unchangeable\0\
uncompetive\0uncompetitive\0\
unconcious\0unconscious\0\
unconciousness\0unconsciousness\0\
unconfortability\0discomfort\0\
uncontitutional\0unconstitutional\0\
unconvential\0unconventional\0\
undecideable\0undecidable\0\
understoon\0understood\0\
undesireable\0undesirable\0\
undetecable\0undetectable\0\
undoubtely\0undoubtedly\0\
undreground\0underground\0\
uneccesary\0unnecessary\0\
unecessary\0unnecessary\0\
unequalities\0inequalities\0\
unforetunately\0unfortunately\0\
unforgetable\0unforgettable\0\
unforgiveable\0unforgivable\0\
unfortunatley\0unfortunately\0\
unfortunatly\0unfortunately\0\
unfourtunately\0unfortunately\0\
unihabited\0uninhabited\0\
unilateraly\0unilaterally\0\
unilatreal\0unilateral\0\
unilatreally\0unilaterally\0\
uninterruped\0uninterrupted\0\
uninterupted\0uninterrupted\0\
UnitesStates\0UnitedStates\0\
univeral\0universal\0\
univeristies\0universities\0\
univeristy\0university\0\
univerity\0university\0\
universtiy\0university\0\
univesities\0universities\0\
univesity\0university\0\
unkown\0unknown\0\
unlikey\0unlikely\0\
unmanouverable\0unmaneuverable, unmanoeuvrable\0\
unmistakeably\0unmistakably\0\
unneccesarily\0unnecessarily\0\
unneccesary\0unnecessary\0\
unneccessarily\0unnecessarily\0\
unneccessary\0unnecessary\0\
unnecesarily\0unnecessarily\0\
unnecesary\0unnecessary\0\
unoffical\0unofficial\0\
unoperational\0nonoperational\0\
unoticeable\0unnoticeable\0\
unplease\0displease\0\
unplesant\0unpleasant\0\
unprecendented\0unprecedented\0\
unprecidented\0unprecedented\0\
unrepentent\0unrepentant\0\
unrepetant\0unrepentant\0\
unrepetent\0unrepentant\0\
unsed\0used, unused, unsaid\0\
unsubstanciated\0unsubstantiated\0\
unsuccesful\0unsuccessful\0\
unsuccesfully\0unsuccessfully\0\
unsuccessfull\0unsuccessful\0\
unsucesful\0unsuccessful\0\
unsucesfuly\0unsuccessfully\0\
unsucessful\0unsuccessful\0\
unsucessfull\0unsuccessful\0\
unsucessfully\0unsuccessfully\0\
unsuprised\0unsurprised\0\
unsuprising\0unsurprising\0\
unsuprisingly\0unsurprisingly\0\
unsuprized\0unsurprised\0\
unsuprizing\0unsurprising\0\
unsuprizingly\0unsurprisingly\0\
unsurprized\0unsurprised\0\
unsurprizing\0unsurprising\0\
unsurprizingly\0unsurprisingly\0\
untill\0until\0\
untranslateable\0untranslatable\0\
unuseable\0unusable\0\
unusuable\0unusable\0\
unviersity\0university\0\
unwarrented\0unwarranted\0\
unweildly\0unwieldy\0\
unwieldly\0unwieldy\0\
upcomming\0upcoming\0\
upgradded\0upgraded\0\
upto\0up to\0\
usally\0usually\0\
useage\0usage\0\
usefull\0useful\0\
usefuly\0usefully\0\
useing\0using\0\
usualy\0usually\0\
ususally\0usually\0\
vaccum\0vacuum\0\
vaccume\0vacuum\0\
vacinity\0vicinity\0\
vaguaries\0vagaries\0\
vaieties\0varieties\0\
vailidty\0validity\0\
valetta\0valletta\0\
valuble\0valuable\0\
valueable\0valuable\0\
varations\0variations\0\
varient\0variant\0\
variey\0variety\0\
varing\0varying\0\
varities\0varieties\0\
varity\0variety\0\
vasall\0vassal\0\
vasalls\0vassals\0\
vegatarian\0vegetarian\0\
vegitable\0vegetable\0\
vegitables\0vegetables\0\
vegtable\0vegetable\0\
vehicule\0vehicle\0\
vell\0well\0\
venemous\0venomous\0\
vengance\0vengeance\0\
vengence\0vengeance\0\
verfication\0verification\0\
verison\0version\0\
verisons\0versions\0\
vermillion\0vermilion\0\
versitilaty\0versatility\0\
versitlity\0versatility\0\
vetween\0between\0\
veyr\0very\0\
vigeur\0vigueur, vigour, vigor\0\
vigilence\0vigilance\0\
vigourous\0vigorous\0\
villian\0villain\0\
villification\0vilification\0\
villify\0vilify\0\
villin\0villi, villain, villein\0\
vincinity\0vicinity\0\
violentce\0violence\0\
virtualy\0virtually\0\
virutal\0virtual\0\
virutally\0virtually\0\
visable\0visible\0\
visably\0visibly\0\
visting\0visiting\0\
vistors\0visitors\0\
vitories\0victories\0\
volcanoe\0volcano\0\
voleyball\0volleyball\0\
volontary\0voluntary\0\
volonteer\0volunteer\0\
volonteered\0volunteered\0\
volonteering\0volunteering\0\
volonteers\0volunteers\0\
volounteer\0volunteer\0\
volounteered\0volunteered\0\
volounteering\0volunteering\0\
volounteers\0volunteers\0\
volumne\0volume\0\
vreity\0variety\0\
vrey\0very\0\
vriety\0variety\0\
vulnerablility\0vulnerability\0\
vyer\0very\0\
vyre\0very\0\
waht\0what\0\
wanna\0want to\0\
warantee\0warranty\0\
wardobe\0wardrobe\0\
warrent\0warrant\0\
warrriors\0warriors\0\
wasnt\0wasn't\0\
wass\0was\0\
watn\0want\0\
wayword\0wayward\0\
weaponary\0weaponry\0\
weas\0was\0\
wehn\0when\0\
weild\0wield, wild\0\
weilded\0wielded\0\
wendsay\0Wednesday\0\
wensday\0Wednesday\0\
wereabouts\0whereabouts\0\
whant\0want\0\
whants\0wants\0\
whcih\0which\0\
wheras\0whereas\0\
wherease\0whereas\0\
whereever\0wherever\0\
whic\0which\0\
whihc\0which\0\
whith\0with\0\
whlch\0which\0\
whn\0when\0\
wholey\0wholly\0\
wholy\0wholly, holy\0\
whta\0what\0\
whther\0whether\0\
wich\0which, witch\0\
widesread\0widespread\0\
wief\0wife\0\
wierd\0weird\0\
wiew\0view\0\
wih\0with\0\
wiht\0with\0\
wille\0will\0\
willingless\0willingness\0\
willk\0will\0\
wirting\0writing\0\
withdrawl\0withdrawal, withdraw\0\
witheld\0withheld\0\
withh\0with\0\
withing\0within\0\
withold\0withhold\0\
witht\0with\0\
witn\0with\0\
wiull\0will\0\
wnat\0want\0\
wnated\0wanted\0\
wnats\0wants\0\
wohle\0whole\0\
wokr\0work\0\
wokring\0working\0\
wonderfull\0wonderful\0\
wordlwide\0worldwide\0\
workststion\0workstation\0\
worls\0world\0\
worstened\0worsened\0\
woudl\0would\0\
wresters\0wrestlers\0\
wriet\0write\0\
writen\0written\0\
wroet\0wrote\0\
wrok\0work\0\
wroking\0working\0\
wtih\0with\0\
wupport\0support\0\
xenophoby\0xenophobia\0\
yaching\0yachting\0\
yaer\0year\0\
yaerly\0yearly\0\
yaers\0years\0\
yatch\0yacht\0\
yearm\0year\0\
yeasr\0years\0\
yeild\0yield\0\
yeilding\0yielding\0\
yera\0year\0\
yeras\0years\0\
yersa\0years\0\
yotube\0youtube\0\
youseff\0yousef\0\
youself\0yourself\0\
yrea\0year\0\
ytou\0you\0\
yuo\0you\0\
zeebra\0zebra\0\
";

/// lint's `typos-es.txt`, in the order lint's own sort leaves it: 392 entries.
static ES: &str = "\
órden\0orden\0\
absorver\0absorber\0\
absorviendo\0absorbiendo\0\
aca\0acá\0\
academica\0académica\0\
academicamente\0académicamente\0\
academico\0académico\0\
accion\0acción\0\
aceptacion\0aceptación\0\
acetado\0aceptado\0\
ademas\0además\0\
administracion\0administración\0\
aerea\0aérea\0\
aereo\0aéreo\0\
aficción\0afición\0\
aficcion\0afición\0\
aficion\0afición\0\
ahi\0ahí\0\
al Cairo\0a El Cairo\0\
al rededor\0alrededor\0\
album\0álbum\0\
alevin\0alevín\0\
algun\0algún\0\
alla\0allá\0\
alli\0allí\0\
andriod\0android\0\
aprobechar\0aprovechar\0\
aqui\0aquí\0\
arabe\0árabe\0\
arbol\0árbol\0\
area\0área\0\
articulacion\0articulación\0\
asi\0así\0\
atencion\0atención\0\
atlantico\0atlántico\0\
automovil\0automóvil\0\
avion\0avión\0\
azucar\0azúcar\0\
bién\0bien\0\
bibliografia\0bibliografía\0\
Bogota\0Bogotá\0\
Brasilera\0brasileña\0\
Brasilero\0brasileño\0\
buho\0búho\0\
cadaver\0cadáver\0\
cafe\0café\0\
cafeteria\0cafetería\0\
camaleon\0camaleón\0\
camara\0cámara\0\
cancion\0canción\0\
candadear\0candear\0\
caracter\0carácter\0\
caracteristica\0característica\0\
carroceria\0carrocería\0\
catastrofe\0catástrofe\0\
catastrofica\0catastrófica\0\
catastrofico\0catastrófico\0\
categoria\0categoría\0\
CD's\0CD\0\
CDs\0CD\0\
cién\0cien\0\
cogeran\0cogerán\0\
cogia\0cogía\0\
cogian\0cogían\0\
cojía\0cogía\0\
cojían\0cogían\0\
cojen\0cogen\0\
cojerán\0cogerán\0\
cojer\0coger\0\
cojió\0cogió\0\
cojia\0cogía\0\
compañia\0compañía\0\
companía\0compañía\0\
compasion\0compasión\0\
comun\0común\0\
comunmente\0comúnmente\0\
conección\0conexión\0\
cono urbano\0conurbano\0\
consideracion\0consideración\0\
constituída\0constituida\0\
constituído\0constituido\0\
construído\0construido\0\
construír\0construir\0\
contínuo\0continuo\0\
continuan\0continúan\0\
convirtio\0convirtió\0\
cortesmente\0cortésmente\0\
cronologica\0cronológica\0\
cronologicamente\0cronológicamente\0\
cronologico\0cronológico\0\
dá\0da\0\
da a lugar a\0da lugar a\0\
daría a lugar a\0daría lugar a\0\
dar a lugar a\0dar lugar a\0\
definio\0definió\0\
del Cairo\0de El Cairo\0\
del interfaz\0de la interfaz\0\
delfin\0delfín\0\
desconto\0descontó\0\
deshechando\0desechando\0\
deshechar\0desechar\0\
desovediente\0desobediente\0\
despues\0después\0\
diéz\0diez\0\
dió\0dio\0\
dia\0día\0\
dias\0días\0\
dieciseis\0dieciséis\0\
dificil\0difícil\0\
dificilmente\0difícilmente\0\
dio a lugar a\0dio lugar a\0\
discusion\0discusión\0\
disolucion\0disolución\0\
distorción\0distorsión\0\
distorcionado\0distorsionado\0\
distribuído\0distribuido\0\
duodecimo\0duodécimo\0\
e hielo\0y hielo\0\
e hierro\0y hierro\0\
e iones\0y iones\0\
ebano\0ébano\0\
eclesiastico\0eclesiástico\0\
eclesiasticos\0eclesiásticos\0\
el fue\0él fue\0\
el interfaz\0la interfaz\0\
el Osasuna\0Osasuna\0\
embarcacion\0embarcación\0\
empezo\0empezó\0\
enbarcación\0embarcación\0\
enbarcacion\0embarcación\0\
enlaze\0enlace\0\
eolico\0eólico\0\
equalización\0ecualización\0\
equalizador\0ecualizador\0\
equalizar\0ecualizar\0\
espia\0espía\0\
espiritu\0espíritu\0\
espreción\0expresión\0\
esprecion\0expresión\0\
espresión\0expresión\0\
espresion\0expresión\0\
estándard\0estándar\0\
estan\0están\0\
estandard\0estándar\0\
estrangero\0extranjero\0\
estranjero\0extranjero\0\
etc...\0etc.\0\
etimologia\0etimología\0\
exámen\0examen\0\
examenes\0exámenes\0\
exemplo\0ejemplo\0\
exitar\0excitar\0\
exito\0éxito\0\
explendor\0esplendor\0\
expresion\0expresión\0\
extrangero\0extranjero\0\
extricta\0estricta\0\
extrictamente\0estrictamente\0\
extricto\0estricto\0\
fé\0fe\0\
facil\0fácil\0\
facilmente\0fácilmente\0\
fanatica\0fanática\0\
fanaticamente\0fanáticamente\0\
fanatico\0fanático\0\
ficcion\0ficción\0\
fisica\0física\0\
fluído\0fluido\0\
friccion\0fricción\0\
frición\0fricción\0\
fricion\0fricción\0\
fué\0fue\0\
fuí\0fui\0\
fución\0fusión\0\
fucion\0fusión\0\
funcion\0función\0\
fusion\0fusión\0\
futbol\0fútbol\0\
futil\0fútil\0\
garage\0garaje\0\
guión\0guion\0\
Guipuzcoa\0Guipúzcoa\0\
gustaria\0gustaría\0\
Gutierrez\0Gutiérrez\0\
habia\0había\0\
habian\0habían\0\
haiga\0haya\0\
hechado\0echado\0\
hechar\0echar\0\
heróica\0heroica\0\
heróico\0heroico\0\
herbivoro\0herbívoro\0\
hermita\0ermita\0\
heroe\0héroe\0\
hervíboro\0herbívoro\0\
hervívoro\0herbívoro\0\
herviboro\0herbívoro\0\
hervivoro\0herbívoro\0\
hibridización\0hibridación\0\
hinduísmo\0hinduismo\0\
hinduísta\0hinduista\0\
homogenea\0homogénea\0\
homogeneo\0homogéneo\0\
hormigon\0hormigón\0\
ideologia\0ideología\0\
ideologica\0ideológica\0\
ideologicamente\0ideológicamente\0\
ideologico\0ideológico\0\
imágen\0imagen\0\
imagenes\0imágenes\0\
IMDB\0IMDb\0\
incluído\0incluido\0\
incluír\0incluir\0\
indice\0índice\0\
interface\0interfaz\0\
interperie\0intemperie\0\
inutil\0inútil\0\
invasion\0invasión\0\
israeli\0israelí\0\
israelies\0israelíes\0\
jóven\0joven\0\
jardin\0jardín\0\
jente\0gente\0\
judia\0judía\0\
judias\0judías\0\
judio\0judío\0\
judios\0judíos\0\
Km\0km\0\
km2\0km²\0\
lampara\0lámpara\0\
le hecha\0le echa\0\
leido\0leído\0\
leon\0león\0\
lider\0líder\0\
linea\0línea\0\
lineas\0líneas\0\
linia\0línea\0\
llendo\0yendo\0\
llevó acabo\0llevó a cabo\0\
llevada acabo\0llevada a cabo\0\
llevado acabo\0llevado a cabo\0\
llevaron acabo\0llevaron a cabo\0\
lo hecha\0lo echa\0\
logica\0lógica\0\
logicamente\0lógicamente\0\
logico\0lógico\0\
lonjeva\0longeva\0\
lonjevo\0longevo\0\
míl\0mil\0\
magica\0mágica\0\
magico\0mágico\0\
martir\0mártir\0\
maxima\0máxima\0\
maximo\0máximo\0\
mayoria\0mayoría\0\
mayuscula\0mayúscula\0\
mayusculo\0mayúsculo\0\
mecanica\0mecánica\0\
mecanicamente\0mecánicamente\0\
mecanico\0mecánico\0\
metodologia\0metodología\0\
Mexico\0México\0\
minima\0mínima\0\
minimo\0mínimo\0\
minoria\0minoría\0\
minuscula\0minúscula\0\
minusculo\0minúsculo\0\
mitologia\0mitología\0\
mitologica\0mitológica\0\
mitologico\0mitológico\0\
mitomana\0mitómana\0\
mitomania\0mitomanía\0\
mitomano\0mitómano\0\
monton\0montón\0\
movil\0móvil\0\
murciégalo\0murciélago\0\
murciegalo\0murciélago\0\
murio\0murió\0\
musica\0música\0\
nacio\0nació\0\
nadien\0nadie\0\
ningun\0ningún\0\
oceano\0océano\0\
oceano pacifico\0océano pacífico\0\
olimpica\0olímpica\0\
olimpicamente\0olímpicamente\0\
olimpico\0olímpico\0\
ONG's\0ONG\0\
ONGs\0ONG\0\
operacion\0operación\0\
orígen\0origen\0\
oraculo\0oráculo\0\
organica\0orgánica\0\
organico\0orgánico\0\
organo\0órgano\0\
origenes\0orígenes\0\
osea\0o sea\0\
OVNI's\0OVNI\0\
OVNIs\0OVNI\0\
pagina\0página\0\
pais\0país\0\
paparazzis\0paparazzi\0\
participacion\0participación\0\
pasion\0pasión\0\
pelicula\0película\0\
peloton\0pelotón\0\
perfíl\0perfil\0\
persuación\0persuasión\0\
politica\0política\0\
politicamente\0políticamente\0\
politico\0político\0\
por contra\0por el contrario\0\
practicamente\0prácticamente\0\
pre-requisito\0prerrequisito\0\
prerequisito\0prerrequisito\0\
preveer\0prever\0\
prevencion\0prevención\0\
programacion\0programación\0\
promocion\0promoción\0\
protejer\0proteger\0\
publicamente\0públicamente\0\
quiza\0quizá\0\
quizas\0quizás\0\
rapida\0rápida\0\
rapido\0rápido\0\
regilla\0rejilla\0\
remplazar\0reemplazar\0\
republica\0república\0\
resolucion\0resolución\0\
restaurant\0restaurante\0\
revizado\0revisado\0\
revizar\0revisar\0\
revolucion\0revolución\0\
rocin\0rocín\0\
ruído\0ruido\0\
séis\0seis\0\
sóla\0sola\0\
sólamente\0solamente\0\
sacerdotiza\0sacerdotisa\0\
sazon\0sazón\0\
se a\0se ha\0\
segun\0según\0\
sera\0será\0\
serpentin\0serpentín\0\
sinembargo\0sin embargo\0\
sinfin\0sinfín\0\
slogan\0eslogan\0\
solucion\0solución\0\
stándard\0estándar\0\
subrraya\0subraya\0\
subrrayado\0subrayado\0\
subrrayar\0subrayar\0\
supérflua\0superflua\0\
superfície\0superficie\0\
tí\0ti\0\
tagea\0tajea\0\
talvez\0tal vez\0\
tambien\0también\0\
tanbién\0también\0\
tanbien\0también\0\
tecnica\0técnica\0\
tecnicamente\0técnicamente\0\
tecnico\0técnico\0\
tia\0tía\0\
tio\0tío\0\
tipica\0típica\0\
tipicamente\0típicamente\0\
tipico\0típico\0\
traduccion\0traducción\0\
tradució\0tradujo,traducción\0\
tradución\0traducción\0\
traducion\0traducción\0\
traf\0tráf\0\
tunel\0túnel\0\
ubicacion\0ubicación\0\
ultimamente\0últimamente\0\
ultimo\0último\0\
ultimos\0últimos\0\
un interfaz\0una interfaz\0\
undecimo\0undécimo\0\
unica\0única\0\
unicamente\0únicamente\0\
unico\0único\0\
util\0útil\0\
vease\0véase\0\
veintidos\0veintidós\0\
veintiseis\0veintiséis\0\
veintitres\0veintitrés\0\
vió\0vio\0\
via\0vía\0\
vision\0visión\0\
watios\0vatios\0\
";

/// lint's `typos-hu.txt`, in the order lint's own sort leaves it: 54 entries.
static HU: &str = "\
árú\0áru\0\
önnálló\0önálló\0\
únió\0unió\0\
abszolut\0abszolút\0\
ambíciózus\0ambiciózus\0\
andriod\0android\0\
asszimetrikus\0aszimmetrikus\0\
azomban\0azonban\0\
bejjebb\0beljebb\0\
bisztos\0biztos\0\
brilliáns\0briliáns\0\
cimke\0címke\0\
dícséret\0dicséret\0\
eggyütt\0együtt\0\
egyértelmüsítő\0egyértelműsítő\0\
egyenlőre\0egyelőre\0\
elipszis\0ellipszis\0\
follyon\0folyjon\0\
hektóliter\0hektoliter\0\
hellénista\0hellenista\0\
hellénisztikus\0hellenisztikus\0\
hellénizmus\0hellenizmus\0\
Horatiussal\0Horatiusszal\0\
igéret\0ígéret\0\
irígy\0irigy\0\
kálcium\0kalcium\0\
könnyeb\0könnyebb\0\
könyebb\0könnyebb\0\
külömböző\0különböző\0\
külömbség\0különbség\0\
kellet\0kellett\0\
keveseb\0kevesebb\0\
kilóméter\0kilométer\0\
kisseb\0kisebb\0\
kissebb\0kisebb\0\
konkurrencia\0konkurencia\0\
konkurrens\0konkurens\0\
kultúrális\0kulturális\0\
kultura\0kultúra\0\
legjob\0legjobb\0\
legkeveseb\0legkevesebb\0\
legnagyob\0legnagyobb\0\
lessz\0lesz\0\
mellet\0mellett\0\
mindíg\0mindig\0\
muszály\0muszáj\0\
new yorki\0New York-i\0\
orzság\0ország\0\
raffinált\0rafinált\0\
szinvonal\0színvonal\0\
Szovjetúnió\0Szovjetunió\0\
Torino-i\0torinói\0\
vákum\0vákuum\0\
Vietnám\0Vietnam\0\
";

/// lint's `typos-it.txt`, in the order lint's own sort leaves it: 324 entries.
static IT: &str = "\
É\0È\0\
accellerare\0accelerare\0\
accellerata\0accelerata\0\
accellerato\0accelerato\0\
accellerazione\0accelerazione\0\
acellerare\0accelerare\0\
aereonautica\0aeronautica\0\
aereoporti\0aeroporti\0\
aereoporto\0aeroporto\0\
aereosilurante\0aerosilurante\0\
aereosiluranti\0aerosiluranti\0\
affianco\0a fianco\0\
affilliate\0affiliate\0\
aggiottaggio\0aggiotaggio\0\
aggresive\0aggressive\0\
agravate\0aggravate\0\
alse\0else\0\
andriod\0android\0\
appropiata\0appropriata\0\
appropiate\0appropriate\0\
appropiati\0appropriati\0\
appropiato\0appropriato\0\
approposito\0a proposito\0\
appropraite\0appropriate\0\
appropropiate\0appropriate\0\
approvigionamento\0approvvigionamento\0\
apropriate\0appropriate\0\
areazione\0aerazione\0\
areoporti\0aeroporti\0\
areoporto\0aeroporto\0\
assisnate\0assassinate\0\
assit\0assist\0\
asume\0assume\0\
audeince\0audience\0\
austrailia\0Australia\0\
automibile\0automobile\0\
avvallo\0avallo\0\
backgorund\0background\0\
backrounds\0backgrounds\0\
benchè\0benché\0\
Bernouilli\0Bernoulli\0\
biricchino\0birichino\0\
bizzare\0bizzarre\0\
Buddah\0Buddha\0\
buisness\0business\0\
busness\0business\0\
bussiness\0business\0\
caffé\0caffè\0\
Caltanisetta\0Caltanissetta\0\
Cambrige\0Cambridge\0\
candadate\0candidate\0\
candiate\0candidate\0\
candidiate\0candidate\0\
casette\0cassette\0\
Celcius\0Celsius\0\
Champange\0Champagne\0\
cioé\0cioè\0\
ciriculum\0curriculum\0\
cmoputer\0computer\0\
coctail\0cocktail\0\
coefficente\0coefficiente\0\
coefficenti\0coefficienti\0\
collaberative\0collaborative\0\
collutazione\0colluttazione\0\
commemerative\0commemorative\0\
commemmorate\0commemorate\0\
comparitive\0comparative\0\
competative\0competitive\0\
competive\0competitive\0\
comprimise\0compromise\0\
compropietari\0comproprietari\0\
compropietaria\0comproprietaria\0\
compropietarie\0comproprietarie\0\
compropietario\0comproprietario\0\
Conneticut\0Connecticut\0\
conosciente\0conoscente\0\
conoscienti\0conoscenti\0\
conoscienza\0conoscenza\0\
consectutive\0consecutive\0\
consentrate\0concentrate\0\
conservitive\0conservative\0\
consolodate\0consolidate\0\
contaiminate\0contaminate\0\
contendor\0contender\0\
coputer\0computer\0\
copywrite\0copyright\0\
corelate\0correlate\0\
correzzione\0correzione\0\
coscente\0cosciente\0\
coscenti\0coscienti\0\
coscenza\0coscienza\0\
cosi\0così\0\
cosidetto\0cosiddetto\0\
cumulatative\0cumulative\0\
curch\0church\0\
curriculem\0curriculum\0\
dasse\0desse\0\
decomposit\0decompose\0\
deficente\0deficiente\0\
deficenti\0deficienti\0\
deficenza\0deficienza\0\
definate\0definite\0\
derivitive\0derivative\0\
deside\0decide\0\
desktiop\0desktop\0\
deteriate\0deteriorate\0\
devide\0divide\0\
diminuitive\0diminutive\0\
dispence\0dispense\0\
doesnt\0doesn't\0\
dosen't\0doesn't\0\
drnik\0drink\0\
dupicate\0duplicate\0\
E'\0È\0\
eccezzionale\0eccezionale\0\
eccezzionali\0eccezionali\0\
eccezzione\0eccezione\0\
ect\0etc\0\
eminate\0emanate\0\
enduce\0induce\0\
esle\0else\0\
esterefatto\0esterrefatto\0\
etc.\0ecc.\0\
faciliate\0facilitate\0\
facillitate\0facilitate\0\
Farenheit\0Fahrenheit\0\
fianite\0finite\0\
foootball\0football\0\
foucs\0focus\0\
Gameboy\0Game Boy\0\
ganerate\0generate\0\
Ghandi\0Gandhi\0\
gia\0già\0\
gia'\0già\0\
giacchè\0giacché\0\
giaccue\0giacque\0\
grafitti\0graffiti\0\
Guilia\0Giulia\0\
Guilio\0Giulio\0\
Guiness\0Guinness\0\
Guiseppe\0Giuseppe\0\
halp\0help\0\
hapening\0happening\0\
hertzs\0hertz\0\
imcomplete\0incomplete\0\
imense\0immense\0\
immitate\0imitate\0\
inappropiate\0inappropriate\0\
includ\0include\0\
incoscente\0incosciente\0\
incoscenti\0incoscienti\0\
incoscenza\0incoscienza\0\
inctroduce\0introduce\0\
indulgue\0indulge\0\
infilitrate\0infiltrate\0\
infinit\0infinite\0\
ingegniere\0ingegnere\0\
innoquo\0innocuo\0\
inpolite\0impolite\0\
inquanto\0in quanto\0\
insufficente\0insufficiente\0\
insufficenti\0insufficienti\0\
insufficenza\0insufficienza\0\
interm\0interim\0\
interrim\0interim\0\
intutive\0intuitive\0\
investingate\0investigate\0\
iunior\0junior\0\
knwo\0know\0\
konw\0know\0\
kwno\0know\0\
levetate\0levitate\0\
loev\0love\0\
lveo\0love\0\
lvoe\0love\0\
Macchiavelli\0Machiavelli\0\
maggiorparte\0maggior parte\0\
magolia\0magnolia\0\
managment\0management\0\
marketting\0marketing\0\
Massachussets\0Massachusetts\0\
Massachussetts\0Massachusetts\0\
medacine\0medicine\0\
mercentile\0mercantile\0\
messanger\0messenger\0\
metereologia\0meteorologia\0\
metereologico\0meteorologico\0\
Michagan\0Michigan\0\
minature\0miniature\0\
misile\0missile\0\
Misouri\0Missouri\0\
Missisipi\0Mississippi\0\
Missisippi\0Mississippi\0\
missle\0missile\0\
moderm\0modem\0\
modle\0model\0\
Monserrat\0Montserrat\0\
mroe\0more\0\
muscial\0musical\0\
mussulmano\0musulmano\0\
naturual\0natural\0\
Nazereth\0Nazareth\0\
necessiate\0necessitate\0\
nkow\0know\0\
nkwo\0know\0\
noveau\0nouveau\0\
ocuntry\0country\0\
omlette\0omelette\0\
omre\0more\0\
onniscente\0onnisciente\0\
onniscenti\0onniscienti\0\
onoreficenze\0onorificenze\0\
onyl\0only\0\
ovverossia\0ovverosia\0\
pò\0po'\0\
pallete\0palette\0\
pantomine\0pantomime\0\
pary\0party\0\
penatly\0penalty\0\
perchè\0perché\0\
perche'\0perché\0\
percui\0per cui\0\
performence\0performance\0\
pero'\0però\0\
perogative\0prerogative\0\
peronospera\0peronospora\0\
piu\0più\0\
piu'\0più\0\
plateu\0plateau\0\
poichè\0poiché\0\
poiche'\0poiché\0\
preceed\0precede\0\
pressocché\0pressoché\0\
pressocche'\0pressoché\0\
preverse\0perverse\0\
primative\0primitive\0\
privte\0private\0\
proceedure\0procedure\0\
processer\0processor\0\
profesor\0professor\0\
professer\0professor\0\
proffesed\0professed\0\
proffesor\0professor\0\
profiquo\0proficuo\0\
proove\0prove\0\
propietà\0proprietà\0\
propietari\0proprietari\0\
propietaria\0proprietaria\0\
propietarie\0proprietarie\0\
propietario\0proprietario\0\
propio\0proprio\0\
propoganda\0propaganda\0\
propogate\0propagate\0\
prospicente\0prospiciente\0\
prospicenti\0prospicienti\0\
provacative\0provocative\0\
psuedo\0pseudo\0\
Pucini\0Puccini\0\
pursuade\0persuade\0\
pwoer\0power\0\
recrod\0record\0\
redarre\0redigere\0\
refedendum\0referendum\0\
rela\0real\0\
riconosciente\0riconoscente\0\
riconoscienti\0riconoscenti\0\
riconoscienza\0riconoscenza\0\
rocord\0record\0\
rubgy\0rugby\0\
sè\0sé\0\
sandwhich\0sandwich\0\
satelite\0satellite\0\
sattelite\0satellite\0\
scandanavia\0Scandinavia\0\
scenza\0scienza\0\
scenze\0scienze\0\
scirpt\0script\0\
se'\0sé\0\
sensa\0senza\0\
senstive\0sensitive\0\
sensure\0censure\0\
senzo\0senso\0\
smoe\0some\0\
soem\0some\0\
sofware\0software\0\
sohw\0show\0\
sopratutto\0soprattutto\0\
soudn\0sound\0\
speci\0specie\0\
spoace\0space\0\
sponser\0sponsor\0\
staion\0station\0\
stasse\0stesse\0\
stong\0strong\0\
stpo\0stop\0\
strazzio\0strazio\0\
su'\0sù\0\
succesiva\0successiva\0\
succesive\0successive\0\
succesivi\0successivi\0\
succesivo\0successivo\0\
sucessiva\0successiva\0\
sucessive\0successive\0\
sucessivi\0successivi\0\
sucessivo\0successivo\0\
sufficente\0sufficiente\0\
sufficenti\0sufficienti\0\
sufficenza\0sufficienza\0\
sytem\0system\0\
té\0tè\0\
tast\0taste\0\
tghe\0the\0\
timne\0time\0\
tje\0the\0\
tjhe\0the\0\
transare\0transigere\0\
tremelo\0tremolo\0\
troup\0troupe\0\
tust\0trust\0\
vadino\0vadano\0\
valetta\0valletta\0\
ventitrè\0ventitré\0\
vicere\0viceré\0\
zeebra\0zebra\0\
";

/// lint's `typos-nb.txt`, in the order lint's own sort leaves it: 107 entries.
static NB: &str = "\
abbonement\0abonnement\0\
addresse\0adresse\0\
aggresiv\0aggressiv\0\
agresiv\0aggressiv\0\
agressiv\0aggressiv\0\
aldrig\0aldri\0\
allè\0allé\0\
alldri\0aldri\0\
allminnelig\0alminnelig\0\
alminnlig\0alminnelig\0\
altid\0alltid\0\
andriod\0android\0\
annerkjenne\0anerkjenne\0\
apelere\0appellere\0\
apellere\0appellere\0\
apetitt\0appetitt\0\
appelere\0appellere\0\
appetit\0appetitt\0\
artikel\0artikkel\0\
artikkler\0artikler\0\
avlegs\0avleggs\0\
biblotek\0bibliotek\0\
bilett\0billett\0\
blandt\0blant\0\
brylupp\0bryllup\0\
colloseum\0colosseum\0\
desverre\0dessverre\0\
editere\0redigere\0\
ein\0en\0\
eit\0et\0\
fasinerende\0fascinerende\0\
foresten\0forresten\0\
genetiv\0genitiv\0\
gjordt\0gjort\0\
grafitti\0graffiti\0\
hovedsaklig\0hovedsakelig\0\
iakta\0iaktta\0\
ikkje\0ikke\0\
innteligent\0intelligent\0\
insjiativ\0initiativ\0\
inteligent\0intelligent\0\
Internet\0Internett\0\
internett\0Internett\0\
interresant\0interessant\0\
interrese\0interesse\0\
interressant\0interessant\0\
interresse\0interesse\0\
intiativ\0initiativ\0\
intligent\0intelligent\0\
inttiativ\0initiativ\0\
kakkerlakk\0kakerlakk\0\
kammerat\0kamerat\0\
kammere\0kamre\0\
kanate\0kantate\0\
kansje\0kanskje\0\
kariere\0karrière\0\
karriære\0karrière\0\
kasett\0kassett\0\
km2\0km²\0\
komune\0kommune\0\
konkuranse\0konkurranse\0\
konkurere\0konkurrere\0\
konstantere\0konstatere\0\
kontigent\0kontingent\0\
m.o.h.\0moh\0\
Majorstua\0Majorstuen\0\
media\0medier\0\
medlemsskap\0medlemskap\0\
mennsker\0mennesker\0\
metrolog\0meteorolog\0\
metrologi\0meteorologi\0\
Midt-Østen\0Midtøsten\0\
Midt-østen\0Midtøsten\0\
millenium\0millennium\0\
missvisende\0misvisende\0\
morro\0moro\0\
musikker\0musiker\0\
nysjerrig\0nysgjerrig\0\
nyskjerrig\0nysgjerrig\0\
oksyd\0oksid\0\
oksydere\0oksidere\0\
orginal\0original\0\
paralell\0parallell\0\
parallel\0parallell\0\
parantes\0parentes\0\
prevansjon\0prevensjon\0\
risici\0risikoer\0\
risiki\0risikoer\0\
satelitt\0satellitt\0\
simpelten\0simpelthen\0\
sinnsyk\0sinnssyk\0\
skjelden\0sjelden\0\
skriftelig\0skriftlig\0\
slalom\0slalåm\0\
terasse\0terrasse\0\
triologi\0trilogi\0\
tunell\0tunnel\0\
tunnell\0tunnel\0\
tydlig\0tydelig\0\
underholdene\0underholdende\0\
untatt\0unntatt\0\
usakelig\0usaklig\0\
utdybende\0utdypende\0\
værre\0verre\0\
værste\0verste\0\
vakum\0vakuum\0\
viderekommende\0viderekomne\0\
";

/// lint's `typos-pt.txt`, in the order lint's own sort leaves it: 1306 entries.
static PT: &str = "\
ºC\0°C\0\
ºF\0°F\0\
à cavalo\0a cavalo\0\
à muito tempo\0há muito tempo\0\
à pé\0a pé\0\
àcerca\0acerca\0\
ñ\0não\0\
úmidade\0umidade, humidade\0\
açoes\0acções\0\
açoreana\0açoriana\0\
açoreanas\0açorianas\0\
açoreano\0açoriano\0\
açoreanos\0açorianos\0\
açucar\0açúcar\0\
a a\0a\0\
a muito tempo\0há muito tempo\0\
a nível de\0em nível de, ao nível de\0\
aandeija\0bandeja\0\
abitual\0habitual\0\
acêrca\0acerca\0\
acessiveis\0acessíveis\0\
acessivel\0acessível\0\
acessor\0assessor\0\
acessora\0assessora\0\
acessoras\0assessoras\0\
acessores\0assessores\0\
acessoria\0assessoria\0\
acessorio\0acessório\0\
acessorios\0acessórios\0\
acesssada\0acessada\0\
acesssadas\0acessadas\0\
acesssado\0acessado\0\
acesssados\0acessados\0\
aconselhaveis\0aconselháveis\0\
aconselhavel\0aconselhável\0\
actris\0atriz\0\
acustica\0acústica\0\
acusticas\0acústicas\0\
acustico\0acústico\0\
acusticos\0acústicos\0\
adimite\0admite\0\
adimitir\0admitir\0\
adimitiram\0admitiram\0\
adimitiu\0admitiu\0\
admnistração\0administração\0\
admnistrar\0administrar\0\
adolescencia\0adolescência\0\
afim\0a fim\0\
Africa\0África\0\
agencia\0agência\0\
agradaveis\0agradáveis\0\
agradavel\0agradável\0\
agricola\0agrícola\0\
agricolas\0agrícolas\0\
agua\0água\0\
aguas\0águas\0\
aki\0aqui\0\
albùm\0álbum\0\
albùns\0álbuns\0\
albúm\0álbum\0\
albúns\0álbuns\0\
album\0álbum\0\
albums\0álbuns\0\
albun\0álbum\0\
albuns\0álbuns\0\
alcólico\0alcoólico\0\
alcólicos\0alcoólicos\0\
alcóolica\0alcoólica\0\
alcóolico\0alcoólico\0\
alcolémia\0alcoolemia\0\
alcolico\0alcoólico\0\
alcolicos\0alcoólicos\0\
alcoolémia\0alcoolemia\0\
alcoolico\0alcoólico\0\
alcoolicos\0alcoólicos\0\
aleatorios\0aleatórios\0\
algeriano\0argelino\0\
algorítmo\0algoritmo\0\
algorítmos\0algoritmos\0\
alguem\0alguém\0\
altoridade\0autoridade\0\
altoridades\0autoridades\0\
amanha\0amanhã\0\
amargúra\0amargura\0\
amargúria\0amargura\0\
ambulancia\0ambulância\0\
ambulancias\0ambulâncias\0\
anciosa\0ansiosa\0\
anciosamente\0ansiosamente\0\
anciosas\0ansiosas\0\
ancioso\0ansioso\0\
anciosos\0ansiosos\0\
andriod\0android\0\
anemona\0anémona,anêmona\0\
anglófonas\0anglófonas\0\
anglofona\0anglófona\0\
anglofono\0anglófono\0\
anglofonos\0anglófonos\0\
angulo\0ângulo\0\
angulos\0ângulos\0\
anonimo\0anónimo, anônimo\0\
antepôr\0antepor\0\
anti aéreo\0antiaéreo\0\
anti depressivo\0antidepressivo\0\
anti-vírus\0antivírus\0\
anuncio\0anúncio\0\
ao meu ver\0a meu ver\0\
aparencia\0aparência, aparecia\0\
aparencias\0aparências\0\
aplicaçao\0aplicação\0\
Aracajú\0Aracaju\0\
arcoíris\0arco-íris\0\
arco-iris\0arco-íris\0\
arcoiris\0arco-íris\0\
areas\0áreas\0\
argerino\0argelino\0\
aristocratica\0aristocrática\0\
aristocraticas\0aristocráticas\0\
aristocratico\0aristocrático\0\
aristocraticos\0aristocráticos\0\
armonia\0harmonia\0\
arquipelago\0arquipélago\0\
arquipelagos\0arquipélagos\0\
arquipelogo\0arquipélago\0\
artistica\0artística\0\
artisticas\0artísticas\0\
artistico\0artístico\0\
artisticos\0artísticos\0\
ascenção\0ascensão\0\
ascençao\0ascensão\0\
ascensao\0ascensão\0\
Asia\0Ásia\0\
asiatica\0asiática\0\
asim\0assim\0\
assasinato\0assassinato\0\
assistencia\0assistência\0\
associção\0associação\0\
aste\0haste\0\
ateismo\0ateísmo\0\
aterisagem\0aterrissagem\0\
aterissagem\0aterrissagem\0\
aterrisagem\0aterrissagem\0\
aterrizagem\0aterrissagem\0\
atráz\0atrás\0\
atras\0atrás\0\
atravéz\0através\0\
atraves\0através\0\
atravez\0através\0\
atraz\0atrás\0\
atribuida\0atribuída\0\
atribuidas\0atribuídas\0\
atribuido\0atribuído\0\
atribuidos\0atribuídos\0\
atris\0atriz, actriz, atris\0\
audiencia\0audiência\0\
audiencias\0audiências\0\
ausencia\0ausência\0\
ausencias\0ausências\0\
autentica\0autêntica\0\
autenticas\0autênticas\0\
autentico\0autêntico\0\
autenticos\0autênticos\0\
automoveis\0automóveis\0\
automovel\0automóvel\0\
autonoma\0autónoma, autônoma\0\
autonomas\0autónomas, autônomas\0\
autonomo\0autónomo, autônomo\0\
autonomos\0autónomos, autônomos\0\
autopsia\0autópsia\0\
aver\0haver\0\
aviacão\0aviação\0\
aviacao\0aviação\0\
aviasão\0aviação\0\
avogrado\0Avogadro\0\
avulsso\0avulso\0\
azaléia\0azaléa\0\
azas\0asas\0\
bébé\0bebé\0\
bébés\0bebés\0\
bébe\0bebé\0\
bébes\0bebés\0\
baínha\0bainha\0\
baínhas\0bainhas\0\
bahiana\0baiana\0\
bahiano\0baiano\0\
banca-rota\0bancarrota\0\
banca-rrota\0bancarrota\0\
bancarota\0bancarrota\0\
barbarie\0barbárie\0\
barbaries\0barbáries\0\
beige\0bege\0\
beiges\0beges\0\
beije\0bege\0\
beijes\0beges\0\
bem vindo\0bem-vindo\0\
benção\0bênção\0\
bençãos\0bênçãos\0\
beneficencia\0beneficência\0\
beneficio\0benefício\0\
beneficios\0benefícios\0\
benvindo\0bem-vindo\0\
Bertold Brecht\0Bertolt Brecht\0\
bevocar\0invocar\0\
biópsia\0biopsia\0\
biópsias\0biopsias\0\
bi-campeão\0bicampeão\0\
bibliografica\0bibliográfica\0\
bibliograficas\0bibliográficas\0\
bibliografico\0bibliográfico\0\
bibliograficos\0bibliográficos\0\
biografico\0biográfico\0\
biograficos\0biográficos\0\
biograifa\0biografia\0\
biograifas\0biografias\0\
boas vindas\0Boas-vindas\0\
boeiro\0bueiro\0\
borburinho\0burburinho\0\
brasao\0brasão\0\
brazão\0brasão\0\
Brazil\0Brasil\0\
britanico\0britânico\0\
burborinho\0burburinho\0\
bussula\0bússola\0\
côco\0coco\0\
côr\0cor\0\
côres\0cores\0\
cadaço\0cadarço\0\
caiem\0caem\0\
calsado\0calçado\0\
calvíce\0calvície\0\
calvice\0calvície\0\
camara\0câmara\0\
camera\0câmera\0\
caminhoes\0caminhões, camiões\0\
camioes\0camiões, caminhões\0\
campeao\0campeão\0\
campeoes\0campeões\0\
campião\0campeão\0\
campiões\0campeões\0\
campiao\0campeão\0\
campioes\0campeões\0\
campionato\0campeonato\0\
campionatos\0campeonatos\0\
cançao\0canção\0\
cansão\0canção\0\
capitão mor\0capitão-mor\0\
capitulo\0capítulo\0\
capitulos\0capítulos\0\
caracteristica\0característica\0\
caracteristicas\0características\0\
caracteristico\0característico\0\
caracteristicos\0característicos\0\
carissimo\0caríssimo\0\
cassar\0caçar, casar, cassar\0\
catalizador\0catalisador\0\
catalogo\0catálogo\0\
catalogos\0catálogos\0\
catequisador\0catequizador\0\
catequisar\0catequizar\0\
cazamento\0casamento\0\
cazar\0casar\0\
cazara\0casara\0\
cazaram\0casaram\0\
cazou\0casou\0\
Ceara\0Ceará\0\
celebro\0cérebro\0\
cemiterio\0cemitério\0\
cemiterios\0cemitérios\0\
cenario\0cenário\0\
cenarios\0cenários\0\
cerebro\0cérebro\0\
cerebros\0cérebros\0\
chopp\0chope\0\
ciclano\0sicrano\0\
cidadães\0cidadãos\0\
cidadões\0cidadãos\0\
ciencia\0ciência\0\
ciencias\0ciências\0\
cientifica\0científica\0\
cientificas\0científicas\0\
cientifico\0científico\0\
cientificos\0científicos\0\
circulo\0círculo\0\
circulos\0círculos\0\
classica\0clássica\0\
classicas\0clássicas\0\
classico\0clássico\0\
classicos\0clássicos\0\
clinica\0clínica\0\
cms\0cm\0\
co-habitação\0coabitação\0\
coalisão\0coalizão\0\
coerencia\0coerência\0\
coerencias\0coerências\0\
cohabitação\0coabitação\0\
comcerteza\0com certeza\0\
comecou\0começou\0\
comedia\0comédia\0\
comercio\0comércio\0\
comercios\0comércios\0\
comisão\0comissão\0\
comisões\0comissões\0\
comisoes\0comissões\0\
comissao\0comissão\0\
comnosco\0connosco\0\
compôr\0compor\0\
compreenção\0compreensão\0\
compreenções\0compreensões\0\
compreenssão\0compreensão\0\
compreenssões\0compreensões\0\
concerteza\0com certeza\0\
conciderada\0considerada\0\
concideradas\0consideradas\0\
conciderado\0considerado\0\
conciderados\0considerados\0\
concluíndo\0concluindo\0\
concretisar\0concretizar\0\
condiçao\0condição\0\
condissão\0condição\0\
condissao\0condição\0\
conseguírem\0conseguirem\0\
constituia\0constituía\0\
constituiam\0constituíam\0\
constituiram\0constituíram\0\
constroi\0constrói\0\
construia\0construía\0\
construida\0construída\0\
construidas\0construídas\0\
construido\0construído\0\
construidos\0construído\0\
contemporaneo\0contemporâneo\0\
contemporaneos\0contemporâneos\0\
contribue\0contribui\0\
contrução\0construção\0\
contruído\0construído\0\
contruir\0construir\0\
converção\0conversão\0\
converçao\0conversão\0\
conversao\0conversão\0\
converssão\0conversão\0\
corçario\0corsário\0\
cornea\0córnea\0\
corneas\0córneas\0\
corografico\0corográfico\0\
corograficos\0corográficos\0\
correiro eletronico\0correio electrónico, correio eletrônico\0\
corrijiam\0corrigiam\0\
corrijir\0corrigir\0\
corrijiram\0corrigiram\0\
crâneo\0crânio\0\
crâneos\0crânios\0\
criaça\0criança\0\
criaçao\0criação\0\
criaças\0crianças\0\
criacao\0criação\0\
crianca\0criança\0\
criancas\0crianças\0\
cristianizacão\0cristianização\0\
cristianizacões\0cristianizações\0\
cristianizacao\0cristianização\0\
cristianizacoes\0cristianizações\0\
critícas\0críticas\0\
critícos\0críticos\0\
criticas\0críticas\0\
criticos\0críticos\0\
crueis\0cruéis\0\
culinaria\0culinária\0\
custuma\0costuma\0\
custumava\0costumava\0\
custumavam\0costumavam\0\
custume\0costume\0\
custumes\0costumes\0\
díficeis\0difíceis\0\
díficil\0difícil\0\
decada\0década\0\
decadas\0décadas\0\
decadencia\0decadência\0\
decadencias\0decadências\0\
decer\0descer\0\
deceram\0desceram\0\
declinio\0declínio\0\
declinios\0declínios\0\
defenição\0definição\0\
defenições\0definições\0\
defeniçao\0definição\0\
defenido\0definido\0\
defenir\0definir\0\
definitamente\0definitivamente\0\
deiche\0deixe\0\
deisponiveis\0disponíveis\0\
deisponivel\0disponível\0\
democratica\0democrática\0\
demonio\0demónio, demônio\0\
demonios\0demónios, demônios\0\
depedente\0dependente\0\
depedentes\0dependentes\0\
deposito\0depósito\0\
depositos\0depósitos\0\
desagradaveis\0desagradáveis\0\
desagradavel\0desagradável\0\
descubrimento\0descobrimento\0\
descubrimentos\0descobrimentos\0\
descubrir\0descobrir\0\
descubriram\0descobriram\0\
descubrire\0descobrire\0\
deseçeis\0dezesseis\0\
desembro\0Dezembro\0\
desesseis\0dezesseis\0\
desnecessario\0desnecessário\0\
despensáveis\0dispensáveis\0\
despensável\0dispensável\0\
despensaveis\0dispensáveis\0\
despensavel\0dispensável\0\
desprotejida\0desprotegida\0\
desprotejidas\0desprotegidas\0\
desprotejido\0desprotegido\0\
desprotejidos\0desprotegidos\0\
destruida\0destruída\0\
devoçao\0devoção\0\
devocão\0devoção\0\
devocao\0devoção\0\
diáriamente\0diariamente\0\
diagnostico\0diagnóstico\0\
diagnosticos\0diagnósticos\0\
diaria\0diária\0\
diario\0diário\0\
dibre\0drible\0\
diferencas\0diferenças\0\
dificil\0difícil\0\
dificulidade\0dificuldade\0\
difusao\0difusão\0\
dignatária\0dignitária\0\
dignatárias\0dignitárias\0\
dignatário\0dignitário\0\
dignatários\0dignitários\0\
dijita\0digita\0\
dijitar\0digitar\0\
dijitara\0digitara\0\
dijitaram\0digitaram\0\
dijitou\0digitou\0\
diminue\0diminui\0\
dinamico\0dinâmico\0\
discuções\0discussões\0\
discursso\0discurso\0\
dispender\0despender\0\
dispenderam\0despenderam\0\
dispendio\0dispêndio\0\
dispendios\0dispêndios\0\
dispensaveis\0dispensáveis\0\
dispensavel\0dispensável\0\
disponiveis\0disponíveis\0\
disponivel\0disponível\0\
distribuida\0distribuída\0\
distribuidas\0distribuídas\0\
distribuido\0distribuído\0\
distribuidos\0distribuídos\0\
disturbio\0distúrbio\0\
disturbios\0distúrbios\0\
diverssas\0diversas\0\
diverssos\0diversos\0\
documentario\0documentário\0\
documentarios\0documentários\0\
dragao\0dragão\0\
druída\0druida\0\
druídas\0druidas\0\
dsenho\0desenho\0\
duvidas\0dúvidas\0\
ecessão\0exceção\0\
ecessões\0exceções\0\
eciclopédia\0enciclopédia\0\
eciclopedia\0enciclopédia\0\
economica\0económica, econômica\0\
ect\0etc\0\
egipcios\0egípcios\0\
egipsio\0egípcio\0\
elacção\0elação\0\
electrônica\0electrónica, eletrônica\0\
electrônicas\0electrónicas, eletrônicas\0\
electrônico\0electrónico, eletrônico\0\
electrônicos\0electrónicos, eletrônicos\0\
eletrónica\0electrónica, eletrônica\0\
eletrónicas\0electrónicas, eletrônicas\0\
eletrónico\0electrónico, eletrônico\0\
eletrónicos\0electrónicos, eletrônicos\0\
eletroimã\0eletroímã\0\
eletroima\0eletroímã\0\
eletronica\0electrónica, eletrônica\0\
eletronicas\0electrónicas, eletrônicas\0\
eletronico\0electrónico, eletrônico\0\
eletronicos\0electrónicos, eletrônicos\0\
elice\0hélice\0\
emaili\0e-mail, email, correio electrónico, correio eletrônico\0\
eminencia\0eminência\0\
eminencias\0eminências\0\
empresario\0empresário\0\
empresarios\0empresários\0\
enciclopedia\0enciclopédia\0\
enciclopedias\0enciclopédias\0\
enfase\0ênfase\0\
enfases\0ênfases\0\
entao\0então\0\
entertido\0entretido\0\
entitular\0intitular\0\
entretando\0entretanto\0\
entreteram\0entretiveram\0\
entreterimento\0entretenimento\0\
entreteu\0entreteve\0\
epecial\0especial\0\
epica\0épica\0\
epicas\0épicas\0\
epico\0épico\0\
epicos\0épicos\0\
eplepsia\0epilepsia\0\
epoca\0época\0\
epocas\0épocas\0\
equilibrio\0equilíbrio\0\
erói\0herói\0\
ernegia\0energia\0\
errupção\0erupção\0\
escerda\0esquerda\0\
escerdas\0esquerdas\0\
esitaram\0hesitaram\0\
esitou\0hesitou\0\
especialisada\0especializada\0\
especialisadas\0especializadas\0\
especialisado\0especializado\0\
especialisados\0especializados\0\
espectativa\0expectativa\0\
espectativas\0expectativas\0\
esperanca\0esperança\0\
esperancas\0esperanças\0\
espetativa\0expectativa\0\
espetativas\0expectativas\0\
espirita\0espírita\0\
espiritas\0espíritas\0\
espirito\0espírito\0\
espiritos\0espíritos\0\
espulsou\0expulsou\0\
esquesita\0esquisita\0\
esquesitas\0esquisitas\0\
esquesito\0esquisito\0\
esquesitos\0esquisitos\0\
estaçãoos\0estações\0\
estabelecimente\0estabelecimento\0\
estabelecimentes\0estabelecimentos\0\
estadio\0estádio\0\
estadios\0estádios\0\
estao\0estão\0\
esteje\0esteja\0\
estinto\0extinto\0\
estintos\0extintos\0\
estorquir\0extorquir\0\
estorquiram\0extorquiram\0\
estorquiu\0extorquiu\0\
estudio\0estúdio\0\
estudios\0estúdios\0\
esturquir\0extorquir\0\
esturquiram\0extorquiram\0\
esturquiu\0extorquiu\0\
ethanol\0etanol\0\
etica\0ética\0\
eticas\0éticas\0\
excavação\0escavação\0\
excavar\0escavar\0\
excessão\0exceção\0\
exdrúxula\0esdrúxula\0\
exdrúxulas\0esdrúxulas\0\
exdrúxulo\0esdrúxulo\0\
exdrúxulos\0esdrúxulos\0\
exepto\0excepto, exceto\0\
exercicio\0exercício\0\
exercicios\0exercícios\0\
exeto\0exceto, excepto\0\
exijência\0exigência\0\
exijências\0exigências\0\
exitar\0hesitar\0\
exitaram\0hesitaram\0\
exitou\0hesitou\0\
expectador\0espectador\0\
expontânea\0espontânea\0\
expontâneas\0espontâneas\0\
expontâneo\0espontâneo\0\
expontâneos\0espontâneos\0\
extende-se\0estende-se\0\
extender\0estender\0\
extenderam\0estenderam\0\
fémea\0fêmea\0\
facil\0fácil\0\
familia\0família\0\
familias\0famílias\0\
farmaceutica\0farmacêutica\0\
farmaceuticas\0farmacêuticas\0\
farmaceutico\0farmacêutico\0\
farmaceuticos\0farmacêuticos\0\
faser\0fazer\0\
fecula\0fécula\0\
femeninismo\0femininismo\0\
femeninismos\0femininismos\0\
femenino\0feminino\0\
femeninos\0femininos\0\
ferverosos\0fervorosos\0\
fimeninismo\0femininismo\0\
fimeninismos\0femininismos\0\
fimenino\0feminino\0\
fimeninos\0femininos\0\
Finlandia\0finlândia\0\
fisica\0física\0\
fizestes\0fizeste\0\
flôr\0flor\0\
flôres\0flores\0\
flôrs\0flores\0\
fluído\0fluido\0\
fluídos\0fluidos\0\
forão\0foram\0\
fortuíto\0fortuito\0\
fortuítos\0fortuitos\0\
fotografica\0fotográfica\0\
frageis\0frágeis\0\
fragil\0frágil\0\
Frankstein\0Frankenstein\0\
funeraria\0funerária\0\
funerarias\0funerárias\0\
funerario\0funerário\0\
funerarios\0funerários\0\
furá\0furar\0\
furacao\0furacão\0\
furacoes\0furacões\0\
gáz\0gás\0\
galaxia\0galáxia\0\
gas\0gás\0\
gaz\0gás\0\
geito\0jeito\0\
geneceu\0gineceu\0\
generico\0genérico\0\
genericos\0genéricos\0\
genero\0género\0\
generos\0géneros\0\
genio\0génio, gênio\0\
geometrica\0geométrico\0\
geometricas\0geométricos\0\
geometrico\0geométrico\0\
geometricos\0geométricos\0\
gipe\0jipe\0\
gipes\0jipes\0\
giria\0gíria\0\
girias\0gírias\0\
giroscopico\0giroscópio\0\
giroscopio\0giroscópio\0\
gorgeta\0gorjeta\0\
gorgetas\0gorjetas\0\
Grã Bretanha\0Grã-Bretanha\0\
graca\0graça\0\
gracas\0graças\0\
grafico\0gráfico\0\
graficos\0gráficos\0\
grangear\0granjear\0\
gratuíto\0gratuito\0\
gratuítos\0gratuitos\0\
grau centígrado\0grau Celsius\0\
grau centígrados\0grau Celsius\0\
grau centigrado\0grau Celsius\0\
grau kelvin\0kelvin\0\
guizar\0guisar\0\
hà\0há\0\
hambiente\0ambiente\0\
hambientes\0ambientes\0\
haviam muitos\0havia muitos\0\
haviam poucos\0havia poucos\0\
hectar\0hectare\0\
heróico\0heroico\0\
heraldica\0heráldica\0\
heraldico\0heráldico\0\
heranca\0herança\0\
Herodoto\0Heródoto\0\
hexa-campeão\0hexacampeão\0\
hilariedade\0hilaridade\0\
historia\0história\0\
historica\0histórica\0\
historicas\0históricas\0\
historico\0histórico\0\
historicos\0históricos\0\
homosexual\0homossexual\0\
homosexualidade\0homossexualidade\0\
horario\0horário\0\
horarios\0horários\0\
hoxigênio\0oxigênio\0\
hoxigenio\0oxigênio\0\
humoristica\0humorística\0\
humoristico\0humorístico\0\
ideología\0ideologia\0\
idolo\0ídolo\0\
idolos\0ídolos\0\
igiene\0higiene\0\
igienico\0higiênico\0\
iguasu\0Iguaçu\0\
ilacção\0ilação\0\
imenência\0iminência\0\
imenente\0iminente\0\
imoveis\0imóveis\0\
imovel\0imóvel\0\
imperio\0império\0\
imperios\0impérios\0\
importancia\0importância\0\
importancias\0importâncias\0\
impresa\0empresa\0\
imuno-deficiência\0imunodeficiência\0\
imuno-deficiências\0imunodeficiências\0\
inícia\0inicia\0\
incluiam\0incluíam\0\
inclusivé\0inclusive\0\
indefenição\0indefinição\0\
indefenições\0indefinições\0\
indefenir\0indefinir\0\
indentidade\0identidade\0\
indentidades\0identidades\0\
India\0Índia\0\
indice\0índice\0\
indigena\0indígena\0\
indiguinação\0indignação\0\
indiguinado\0indignado\0\
indiguinar\0indignar\0\
indioma\0idioma\0\
indiomas\0idiomas\0\
individada\0endividada\0\
individadas\0endividadas\0\
individado\0endividado\0\
individados\0endividados\0\
individuo\0indivíduo\0\
individuos\0indivíduos\0\
inedita\0inédita\0\
ineditas\0inéditas\0\
inedito\0inédito\0\
ineditos\0inéditos\0\
infancia\0infância\0\
infelismente\0infelizmente\0\
inflacção\0inflação\0\
infra vermelho\0infravermelho\0\
infra vermelhos\0infravermelhos\0\
infra-vermelho\0infravermelho\0\
infra-vermelhos\0infravermelhos\0\
ingenuo\0ingénuo\0\
inglêsa\0inglesa\0\
inglêsas\0inglesas\0\
inglêses\0ingleses\0\
ingles\0inglês\0\
ingreja\0igreja\0\
inicio\0início\0\
inicios\0inícios\0\
inteligencia\0inteligência\0\
inteligencias\0inteligências\0\
intensão\0intenção\0\
intertido\0entretido\0\
intervemos\0intervimos\0\
intervi\0intervim\0\
intervido\0intervindo\0\
interviram\0intervieram\0\
interviste\0intervieste\0\
interviu\0interveio\0\
intigração\0integração\0\
intrumental\0instrumental\0\
intrumento\0instrumento\0\
inumeras\0inúmeras\0\
inumeros\0inúmeros\0\
invéz\0invés\0\
invensível\0invencível\0\
invensivel\0invencível\0\
invenssível\0invencível\0\
inves\0invés\0\
invez\0invés\0\
iorgute\0iogurte\0\
iper\0hiper\0\
ipopótamo\0hipopótamo\0\
ipslon\0ípslon\0\
irisar\0irizar\0\
irmao\0irmão\0\
irmaos\0irmãos\0\
irupção\0irrupção\0\
ispirar\0inspirar\0\
ispirou\0inspirou\0\
issu\0isso\0\
júniores\0juniores\0\
jamelão\0jamelada,rabada\0\
japones\0japonês\0\
jeropiga\0geropiga\0\
Joana d´Arc\0Joana d'Arc\0\
juíz\0juiz\0\
judiciaria\0judiciária\0\
judiciarias\0judiciárias\0\
juiza\0juíza\0\
juizas\0juízas\0\
juizes\0juízes\0\
junior\0júnior\0\
juridição\0jurisdição\0\
juridica\0jurídica\0\
juridicas\0jurídicas\0\
juridico\0jurídico\0\
juridicos\0jurídicos\0\
juz\0jus\0\
kilómetro\0quilómetro, quilômetro\0\
kilómetros\0quilómetros, quilômetros\0\
kilômetro\0quilômetro\0\
kilo\0quilograma\0\
kilometro\0quilómetro, quilômetro\0\
kilometros\0quilómetros, quilômetros\0\
km2\0km²\0\
lêm\0lêem\0\
línguísta\0linguista\0\
línguístas\0linguistas\0\
lógicamente\0logicamente\0\
lójica\0lógica\0\
largartixa\0lagartixa\0\
largarto\0lagarto\0\
leêm\0lêem\0\
leem\0lêem\0\
lendaria\0lendária\0\
lendarias\0lendárias\0\
lendario\0lendário\0\
lendarios\0lendários\0\
leucémia\0leucemia\0\
licenca\0licença\0\
licencas\0licenças\0\
licensa\0licença\0\
lider\0líder\0\
lideres\0líderes\0\
linguísta\0linguista\0\
linguístas\0linguistas\0\
lingua\0língua\0\
linguas\0línguas\0\
lisongea\0lisonjeia\0\
lisongear\0lisonjear\0\
lisongeara\0lisonjeara\0\
lisongearam\0lisonjearam\0\
lisongearou\0lisonjearou\0\
lisonjea\0lisonjeia\0\
logica\0lógica\0\
logista\0lojista\0\
logistas\0lojistas\0\
lojica\0lógica\0\
lusofona\0lusófona\0\
lusofonas\0lusófonas\0\
lusofono\0lusófono\0\
lusofonos\0lusófonos\0\
médico cirurgião\0médico-cirurgião\0\
mêses\0meses\0\
míceis\0mísseis\0\
mícil\0míssil\0\
magestade\0majestade\0\
magestades\0majestades\0\
magica\0mágica\0\
magico\0mágico\0\
mangerico\0manjerico\0\
mangericos\0manjericos\0\
manteram\0mantiveram\0\
manteu\0manteve\0\
maritima\0marítima\0\
maritimas\0marítimas\0\
maritimo\0marítimo\0\
maritimos\0marítimos\0\
massiça\0maciça\0\
massiças\0maciças\0\
massiço\0maciço\0\
massiços\0maciços\0\
meche\0mexe\0\
mecher\0mexer\0\
mecheram\0mexeram\0\
mecheu\0mexeu\0\
memoria\0memória\0\
memorias\0memórias\0\
menas\0menos\0\
mercenaria\0mercenária\0\
mercenarias\0mercenárias\0\
mercenario\0mercenário\0\
mercenarios\0mercenários\0\
metereologia\0meteorologia\0\
metodo\0método\0\
metodos\0métodos\0\
miceis\0mísseis\0\
micil\0míssil\0\
minerio\0minério\0\
minimo\0mínimo\0\
missao\0missão\0\
mistica\0mística\0\
misticas\0místicas\0\
mistico\0místico\0\
misticos\0místicos\0\
miticas\0míticas\0\
molar\0mol/L\0\
molaridade\0concentração em quantidade de matéria\0\
muinto\0muito\0\
muintos\0muitos\0\
multi-uso\0multiúso\0\
multimedia\0multimedia, multimídia\0\
multimedias\0multimédias, multimídias\0\
multimidia\0multimídia, multimédia\0\
multimidias\0multimídias, multimédias\0\
multiuso\0multiúso\0\
munícípio\0município\0\
munícípios\0municípios\0\
munícipio\0município\0\
munícipios\0municípios\0\
municipio\0município\0\
municipios\0municípios\0\
munto\0muito\0\
muntos\0muitos\0\
musica\0música\0\
musicas\0músicas\0\
musico\0músico\0\
musicos\0músicos\0\
númerais\0numerais\0\
númeral\0numeral\0\
número de Avogadro\0constante de Avogadro\0\
número de moles\0quantidade de matéria\0\
número de mols\0quantidade de matéria\0\
núvem\0nuvem\0\
núvens\0nuvens\0\
nanômetro\0nanometro\0\
nao\0não\0\
naum\0não\0\
negocios\0negócios\0\
nenum\0nenhum\0\
neo darwinismo\0neodarwinismo\0\
neo liberais\0neoliberais\0\
neo liberal\0neoliberal\0\
neo liberalismo\0neoliberalismo\0\
neo zelandês\0neozelandês\0\
neo zelandesa\0neozelandesa\0\
neo-darwinismo\0neodarwinismo\0\
neo-liberais\0neoliberais\0\
neo-liberal\0neoliberal\0\
neo-liberalismo\0neoliberalismo\0\
neo-zelandês\0neozelandês\0\
neo-zelandesa\0neozelandesa\0\
nescessário\0necessário\0\
ninguem\0ninguém\0\
nivel\0nível\0\
nonagéssima\0nonagésima\0\
nonagéssimo\0nonagésimo\0\
nonagesima\0nonagésima\0\
nonagesimo\0nonagésimo\0\
nonagessima\0nonagésima\0\
nonagessimo\0nonagésimo\0\
nostalgico\0nostálgico\0\
nostalgicos\0nostálgicos\0\
notávelmente\0notavelmente\0\
numero\0número\0\
numeros\0números\0\
numismatica\0numismática\0\
numismatico\0numismático\0\
obrigatoria\0obrigatória\0\
obrigatorias\0obrigatórias\0\
obrigatorio\0obrigatório\0\
obrigatorios\0obrigatórios\0\
obtem\0obtém, obtêm\0\
obteram\0obtiveram\0\
obteu\0obteve\0\
odio\0ódio\0\
oje\0hoje\0\
olimpico\0olímpico\0\
olimpicos\0olímpicos\0\
omem\0homem\0\
optima\0óptima, ótima\0\
optimo\0óptimo, ótimo\0\
orta\0horta\0\
otima\0ótima, óptima\0\
otimisadas\0otimizadas, optimizadas\0\
otimo\0ótimo, óptimo\0\
oxido-redução\0oxirredução\0\
pagaos\0pagãos\0\
pagina\0página\0\
paises\0países\0\
paleolitica\0paleolítica\0\
paleolitico\0paleolítico\0\
papeis\0papéis\0\
paraízo\0paraíso\0\
paraízos\0paraísos\0\
para mim fazer\0para eu fazer\0\
paraiso\0paraíso\0\
paraisos\0paraísos\0\
paraizo\0paraíso\0\
paraizos\0paraísos\0\
paralização\0paralisação\0\
paralizado\0paralisado\0\
paralizar\0paralisar\0\
paroco\0pároco\0\
parocos\0párocos\0\
pascais\0pascals\0\
patria\0pátria\0\
Paulinia\0Paulínia\0\
pedigri\0pedigree\0\
penta-campeão\0pentacampeão\0\
períudo\0período\0\
períudos\0períodos\0\
percursora\0precursora\0\
percursoras\0precursoras\0\
periodo\0período\0\
periodos\0períodos\0\
periudo\0período\0\
periudos\0períodos\0\
permenor\0pormenor\0\
permenores\0pormenores\0\
perola\0pérola\0\
perolas\0pérolas\0\
personalisação\0personalização\0\
personalisar\0personalizar\0\
personalisou\0personalizou\0\
pertubar\0perturbar\0\
peso atômico\0massa atômica\0\
peso molecular\0massa molecular\0\
pesquiza\0pesquisa\0\
picômetro\0picometro\0\
plásticamente\0plasticamente\0\
plasticas\0plásticas\0\
plastico\0plástico\0\
plasticos\0plásticos\0\
poblema\0problema\0\
pobrema\0problema\0\
politica\0política\0\
politicas\0políticas\0\
politico\0político\0\
politicos\0políticos\0\
poluicao\0poluição\0\
Portugual\0Portugal\0\
posivel\0possível\0\
possiveis\0possíveis\0\
possivel\0possível\0\
possue\0possui\0\
pq\0porque,porquê,por que,por quê\0\
príncipalmente\0principalmente\0\
própia\0própria\0\
própio\0próprio\0\
praca\0praça\0\
prefêrencias\0preferências\0\
prescisa\0precisa\0\
prestaçãões\0prestações\0\
pretenção\0pretensão\0\
pretenssão\0pretensão\0\
previlégio\0privilégio\0\
previlégios\0privilégios\0\
previlegio\0privilégio\0\
previlegios\0privilégios\0\
primaria\0primária\0\
primarias\0primárias\0\
primario\0primário\0\
primarios\0primários\0\
primeiro ministro\0primeiro-ministro\0\
princípalmente\0principalmente\0\
principios\0princípios\0\
prisao\0prisão\0\
prisoes\0prisões\0\
privatizaçao\0privatização\0\
privilegio\0privilégio\0\
privilegios\0privilégios\0\
proíbido\0proibido\0\
proceço\0processo\0\
proceços\0processos\0\
proceso\0processo\0\
procesos\0processos\0\
producao\0produção\0\
progama\0programa\0\
progamas\0programas\0\
proibe\0proíbe\0\
propia\0própria\0\
propias\0próprias\0\
propiedade\0propriedade\0\
propio\0próprio\0\
propios\0próprios\0\
proposito\0propósito\0\
prosceço\0processo\0\
prosceços\0processos\0\
prosceso\0processo\0\
proscesos\0processos\0\
proseço\0processo\0\
proseços\0processos\0\
prosseço\0processo\0\
prosseços\0processos\0\
protejida\0protegida\0\
protejidas\0protegidas\0\
protejido\0protegido\0\
protejidos\0protegidos\0\
prototipo\0protótipo\0\
prototipos\0protótipos\0\
provincia\0província\0\
provincias\0províncias\0\
proxima\0próxima\0\
proximas\0próximas\0\
proximo\0próximo\0\
proximos\0próximos\0\
pseudo-ciência\0pseudociência\0\
publico\0público\0\
publicos\0públicos\0\
qeu\0que\0\
questao\0questão\0\
quilómetro\0quilômetro\0\
quilometro\0quilómetro, quilômetro\0\
quilometros\0quilómetros, quilômetros\0\
quimica\0química\0\
quimicas\0químicas\0\
quimico\0químico\0\
quimicos\0químicos\0\
quizer\0quiser\0\
quizesse\0quisesse\0\
quizessem\0quisessem\0\
récorde\0recorde\0\
rúbrica\0rubrica\0\
rúbricas\0rubricas\0\
raíz\0raiz\0\
radiaçao\0radiação\0\
radio\0rádio\0\
raizes\0raízes\0\
rarissimo\0raríssimo\0\
rarissimos\0raríssimos\0\
razao\0razão\0\
razoes\0razões\0\
referencia\0referência\0\
referencias\0referências\0\
reibi\0râguebi\0\
reinterar\0reiterar\0\
reinvidicação\0reivindicação\0\
reinvidicar\0reivindicar\0\
renovaveis\0renováveis\0\
repertorio\0repertório\0\
repertorios\0repertórios\0\
reportorio\0reportório\0\
reportorios\0reportórios\0\
requesito\0requisito\0\
responsaveis\0responsáveis\0\
responsavel\0responsável\0\
retem\0retém, retêm\0\
reteram\0retiveram\0\
reteu\0reteve\0\
reune\0reúne\0\
reunem\0reúnem\0\
reuniao\0reunião\0\
reunioes\0reuniões\0\
reuso\0reúso\0\
riquissimo\0riquíssimo\0\
riquissimos\0riquíssimos\0\
ritualistico\0ritualístico\0\
síntaze\0síntaxe\0\
sacerdocio\0sacerdócio\0\
sacrificio\0sacrifício\0\
saira\0saíra, sairá\0\
santuario\0santuário\0\
sao\0são\0\
saude\0saúde\0\
secudaria\0secudária\0\
secudarias\0secudárias\0\
secudario\0secudário\0\
secudarios\0secudários\0\
seculo\0século\0\
seculos\0séculos\0\
seissentos\0seiscentos\0\
seje\0seja\0\
semaforo\0semáforo\0\
semaforos\0semáforos\0\
semi círculo\0semicírculo\0\
semi círculos\0semicírculos\0\
semi finais\0semifinais\0\
semi final\0semifinal\0\
semi precioso\0semiprecioso\0\
semi preciosos\0semipreciosos\0\
semi presidencialismos\0semipresidencialismos\0\
semi presidencialistas\0semipresidencialistas\0\
semi-círculo\0semicírculo\0\
semi-círculos\0semicírculos\0\
semi-finais\0semifinais\0\
semi-final\0semifinal\0\
semi-precioso\0semiprecioso\0\
semi-preciosos\0semipreciosos\0\
semi-presidencialismos\0semipresidencialismos\0\
semi-presidencialistas\0semipresidencialistas\0\
sensiveis\0sensíveis\0\
sensivel\0sensível\0\
separaçoes\0separações\0\
serie\0série\0\
serio\0sério, série, seriado\0\
setessentos\0setecentos\0\
siclano\0sicrano\0\
simbolo\0símbolo\0\
simbolos\0símbolos\0\
simplemente\0simplesmente\0\
sindrome\0síndrome\0\
sinonimo\0sinónimo, sinônimo\0\
sistemico\0sistémico\0\
sobrevivencia\0sobrevivência\0\
sombrancelha\0sobrancelha\0\
suçeso\0sucesso\0\
suçesos\0sucessos\0\
suçesso\0sucesso\0\
suçessos\0sucessos\0\
subdivisáo\0subdivisão\0\
substituida\0substituída\0\
substituidas\0substituídas\0\
substituido\0substituído\0\
substituidos\0substituídos\0\
Suiça\0Suíça\0\
suiço\0suíço\0\
suino\0suíno\0\
suseço\0sucesso\0\
suseços\0sucessos\0\
susseço\0sucesso\0\
susseços\0sucessos\0\
sussesso\0sucesso\0\
sussessos\0sucessos\0\
támbém\0também\0\
támbem\0também\0\
têmporo-mandibular\0temporomandibular\0\
tambem\0também\0\
tao\0tão\0\
tb\0também\0\
tbm\0também\0\
tecnica\0técnica\0\
tecnico\0técnico\0\
tendencia\0tendência\0\
tendencias\0tendências\0\
tetra-hidrofurano\0tetraidrofurano\0\
tipica\0típica\0\
tipicas\0típicas\0\
tipico\0típico\0\
tipicos\0típicos\0\
titulos\0títulos\0\
tracao\0tracção, tração\0\
tranformar\0transformar\0\
transmissiveis\0transmissíveis\0\
transmissivel\0transmissível\0\
traser\0trazer\0\
trasnporta\0transporta\0\
trasnporte\0transporte\0\
trasnportes\0transportes\0\
tratrahidrofurano\0tetraidrofurano\0\
tres\0três\0\
treslagoense\0três-lagoense\0\
tri-campeão\0tricampeão\0\
trovao\0trovão\0\
Tupí-guarani\0Tupi-guarani\0\
turistico\0turístico\0\
turisticos\0turísticos\0\
u.m.a\0u\0\
ultima\0última\0\
ultimo\0último\0\
ultimos\0últimos\0\
um um\0um\0\
unica\0única\0\
unicas\0únicas\0\
unico\0único\0\
unicos\0únicos\0\
univercidade\0universidade\0\
univercidades\0universidades\0\
universitaria\0universitária\0\
universitarias\0universitárias\0\
universitario\0universitário\0\
universitarios\0universitários\0\
uqe\0que\0\
usuario\0usuário, utilizador\0\
util\0útil\0\
utilisador\0utilizador, usuário\0\
uzada\0usada\0\
uzadas\0usadas\0\
uzado\0usado\0\
uzados\0usados\0\
uzar\0usar\0\
uzo\0uso\0\
uzou\0usou\0\
váriados\0variados\0\
vírús\0vírus\0\
víros\0vírus\0\
varias\0várias\0\
varios\0vários\0\
vc\0você\0\
veiculo\0veículo\0\
veiculos\0veículos\0\
verção\0versão\0\
verções\0versões\0\
verçao\0versão\0\
verçoes\0versões\0\
ves\0vez, vês\0\
veses\0vezes\0\
vestigio\0vestígio\0\
vestigios\0vestígios\0\
vezis\0vezes\0\
viajem\0viagem\0\
vice governador\0vice-governador\0\
vice governadores\0vice-governadores\0\
vice prefeito\0vice-prefeito\0\
vice prefeitos\0vice-prefeitos\0\
vice presidente\0vice-presidente\0\
vice presidentes\0vice-presidentes\0\
video\0vídeo\0\
video game\0videogame\0\
videoclip\0videoclipe\0\
vigilancia\0vigilância\0\
violencia\0violência\0\
virús\0vírus\0\
viros\0vírus\0\
virus\0vírus\0\
vitoria\0vitória\0\
vitorias\0vitórias\0\
viuva\0viúva\0\
voçê\0você\0\
voçe\0você\0\
Wikimapa\0WikiMapia\0\
Wikimapia\0WikiMapia\0\
xafariz\0chafariz\0\
xuxu\0chuchu\0\
yôga\0ioga\0\
yoga\0ioga\0\
";

/// lint's `typos-tr.txt`, in the order lint's own sort leaves it: 261 entries.
static TR: &str = "\
çünki\0çünkü\0\
çiflik\0çiftlik\0\
çoçuk\0çocuk\0\
çoşku\0coşku\0\
ötenazi\0ötanazi\0\
üçken\0üçgen\0\
ükela\0ukala\0\
ünvan\0unvan\0\
ıstanbul\0istanbul\0\
şöför\0şoför\0\
şöfer\0şoför\0\
şaltel\0şalter\0\
şartel\0şalter\0\
şarz\0şarj\0\
şindi\0şimdi\0\
ağostos\0ağustos\0\
aşşağı\0aşağı\0\
aşortman\0eşofman\0\
acizane\0âcizane\0\
aferim\0aferin\0\
agrasif\0agresif\0\
ahçı\0aşçı\0\
ahret\0ahiret\0\
alamanya\0almanya\0\
alarım\0alarm\0\
alemiyon\0alüminyum\0\
amarika\0amerika\0\
andriod\0android\0\
anfi\0amfi\0\
aparetif\0aperitif\0\
arabeks\0arabesk\0\
artiz\0artist\0\
atmış\0altmış\0\
avusturalya\0avustralya\0\
avut\0aut\0\
ayakıbı\0ayakkabı\0\
ayle\0aile\0\
azarbeycan\0azerbaycan\0\
azerbeycan\0azerbaycan\0\
bangledeş\0bangladeş\0\
bilmukavele\0bilmukabele\0\
birşey\0bir şey\0\
bir çok\0birçok\0\
bir kaç\0birkaç\0\
cıplak\0çıplak\0\
canbaz\0cambaz\0\
capon\0Japon\0\
celatin\0jelatin\0\
ceton\0jeton\0\
döküman\0doküman\0\
döndermek\0döndürmek\0\
dükkan\0dükkân\0\
debrem\0deprem\0\
dekarasyon\0dekorasyon\0\
dinayet\0diyanet\0\
dinazor\0dinozor\0\
diplamat\0diplomat\0\
distibütör\0distribütör\0\
dohtor\0doktor\0\
doktör\0doktor\0\
doktur\0doktor\0\
domat\0domates\0\
domatis\0domates\0\
domatiz\0domates\0\
domtiz\0domates\0\
eşki\0ekşi\0\
eşortman\0eşofman\0\
egsos\0egzoz\0\
egsoz\0egzoz\0\
egsozt\0egzoz\0\
egzos\0egzoz\0\
egzost\0egzoz\0\
eksos\0egzoz\0\
eksoz\0egzoz\0\
eksozt\0egzoz\0\
ekzos\0egzoz\0\
ekzost\0egzoz\0\
elektirik\0elektrik\0\
elenktirik\0elektrik\0\
elenktrik\0elektrik\0\
entellektüel\0entelektüel\0\
eylence\0eğlence\0\
felan\0falan\0\
filim\0film\0\
fites\0vites\0\
formil\0formül\0\
gürcüstan\0gürcistan\0\
güzelgah\0güzergâh\0\
güzergah\0güzergâh\0\
gahfe\0kahve\0\
gangren\0kangren\0\
gardırop\0gardrop\0\
gardolap\0gardrop\0\
gaste\0gazete\0\
gayfe\0kahve\0\
gine\0yine\0\
gipür\0kupür\0\
girişgen\0girişken\0\
goometri\0geometri\0\
greyfirut\0greyfurt\0\
greyfrut\0greyfurt\0\
hükümet\0hükûmet\0\
hakkari\0hakkâri\0\
haparlör\0hoparlör\0\
harfiyat\0hafriyat\0\
hastene\0hastane\0\
havunç\0havuç\0\
herşey\0her şey,her şey\0\
heralda\0herhalde\0\
herhangibir\0herhangi bir\0\
herkez\0herkes\0\
hiç birşey\0hiçbir şey\0\
holanda\0hollanda\0\
hopollo\0hoparlör\0\
hoporlör\0hoparlör\0\
imkan\0imkân\0\
imlâ\0imla\0\
inkilap\0inkılap\0\
insiyatif\0inisiyatif\0\
iskan\0iskân\0\
istakoz\0ıstakoz\0\
istambul\0istanbul\0\
istinâden\0istinaden\0\
itibariyle\0itibarıyla\0\
jöton\0jeton\0\
küpür\0kupür\0\
kırahatane\0kıraathane\0\
kağıt\0kâğıt\0\
kağat\0kâğıt\0\
kaave\0kahve\0\
kankıran\0kangren\0\
karekter\0karakter\0\
kareografi\0koreografi\0\
kave\0kahve\0\
kayfaltı\0kahvaltı\0\
kayfe\0kahve\0\
kaysı\0kayısı\0\
keşki\0keşke\0\
kebelek\0kelebek\0\
kipri\0kirpi\0\
kiprik\0kirpik,kirpik\0\
kirbit\0kibrit\0\
kokreç\0kokoreç\0\
komonis\0komünist\0\
komonist\0komünist\0\
komonizm\0komünizm\0\
kontür\0kontör\0\
kopye\0kopya\0\
lüx\0lüks\0\
lahap\0lakap\0\
laylon\0naylon\0\
leplepi\0leblebi\0\
leyen\0leğen\0\
liğen\0leğen\0\
liyen\0leğen\0\
müdehale\0müdahale\0\
münübüs\0minibüs\0\
müracat\0müracaat\0\
mütahit\0müteahhit\0\
mütevazi\0mütevazı\0\
maaşallah\0maşallah\0\
makadonya\0makedonya\0\
makina\0makine\0\
matamatik\0matematik\0\
menapoz\0menopoz\0\
menejer\0menajer\0\
mentalite\0mantalite\0\
meraba\0merhaba\0\
meyva\0meyve\0\
mihendis\0mühendis\0\
moğalistan\0moğolistan\0\
nülüfer\0nilüfer\0\
nacizane\0naçizane\0\
nalet\0lanet\0\
netekim\0nitekim\0\
nufüs\0nüfus\0\
oce\0oje\0\
okşizen\0oksijen\0\
operlo\0hoparlör\0\
operlor\0hoparlör\0\
orjinal\0orijinal\0\
otibis\0otobüs\0\
püsküüt\0bisküvi\0\
pıçak\0bıçak\0\
pırofösör\0profesör\0\
palyanço\0palyaço\0\
panaroma\0panorama\0\
pantalon\0pantolon\0\
pattes\0patates\0\
pattis\0patates\0\
peçeta\0peçete\0\
pelisilin\0penilisin\0\
penbe\0pembe\0\
pisiklet\0bisiklet\0\
poğçe\0poğaça\0\
poaça\0poğaça\0\
pohaça\0poğaça\0\
prefesör\0profesör\0\
proğram\0program\0\
profösör\0profesör\0\
profütür\0profiterol\0\
promasyon\0promosyon\0\
radyosyon\0radyasyon\0\
romenya\0romanya\0\
ruc\0ruj\0\
südyen\0sütyen\0\
süpriz\0sürpriz\0\
sıkandal\0skandal\0\
sandöviç\0sandviç\0\
sandaviç\0sandviç\0\
sandeviç\0sandviç\0\
sandoviç\0sandviç\0\
santraç\0satranç\0\
santranç\0satranç\0\
sarmısak\0sarımsak\0\
sarumsak\0sarımsak\0\
satlık\0satılık\0\
satraç\0satranç\0\
seramoni\0seremoni\0\
seromoni\0seremoni\0\
sikorta\0sigorta\0\
sinama\0sinema\0\
siteteskop\0stetoskop\0\
sitretoskop\0stetoskop\0\
siyasî\0siyasi\0\
skayner\0scanner\0\
sosyel\0sosyal\0\
sovan\0soğan\0\
törörist\0terörist\0\
tükrük\0tükürük\0\
tüprük\0tükürük\0\
türkiya\0türkiye\0\
teşebüs\0teşebbüs\0\
teşeppüs\0teşebbüs\0\
telafuz\0telaffuz\0\
tellik\0terlik\0\
temis\0temiz\0\
tenefüs\0teneffüs\0\
tetbir\0tedbir\0\
tiken\0diken\0\
tiskinmek\0tiksinmek\0\
tos\0tost\0\
traş\0tıraş\0\
tranvay\0tramvay\0\
tukkan\0dükkân\0\
ukele\0ukala\0\
ukranya\0ukrayna\0\
ukrayin\0ukrayna\0\
vürüs\0virüs\0\
valeybol\0voleybol\0\
veleybol\0voleybol\0\
vucüt\0vücut\0\
vucud\0vücut\0\
yada\0ya da\0\
yalnış\0yanlış\0\
yanlız\0yalnız\0\
yannış\0yanlış\0\
yeni zellanda\0yeni zelanda\0\
yimek\0yemek\0\
zebze\0sebze\0\
zerafet\0zarafet\0\
";
