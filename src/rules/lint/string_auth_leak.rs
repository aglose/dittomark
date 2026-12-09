//! lint's `StringAuthLeakDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StringAuthLeakDetector.java`.
//! Issues:
//! - AuthLeak: Code might contain an auth leak (kotlin-syntactic)
//!
//! lint looks at every string `ULiteralExpression` of 512 characters or fewer for the first match
//! of `([\w+.-]+)://L:L@L` (`L` = `[\w_.!~*'()%;&=+$,-]+`, RFC 2396's legal characters), skips it
//! when the password (the second `L`) is a whole format specifier ending in `s` (`%s`, `%1$s`,
//! `StringFormatDetector.FORMAT`), and reports the range from one character after the match's
//! start (the `+ 1` steps over a Java literal's opening quote).
//!
//! Ported for Kotlin (greenlight does not parse Java). What lint sees there:
//! - each `ULiteralExpression` is one *token* of a string template: the lexer cuts the literal
//!   text at every line break, `"` and `\` of a raw string and at every lone `$`; escapes and
//!   templates end a token. So a match never spans a template, an escape or a line.
//! - a token's own start has no quote before it, so the `+ 1` lands one character into the match
//!   (the second character of the scheme).
//! - which literals UAST visits, and how many times, as `BidiSpoofing` measured it: not those in
//!   a type's annotations or a value class's `init`, annotation arguments on a member or
//!   top-level property only with a field or accessor use site, and twice where UAST visits code
//!   twice ([`uast_visits`]).

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static AUTH_LEAK: RuleMeta = RuleMeta {
    id: "AuthLeak",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&AUTH_LEAK];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let (s, e) = f.span(n);
        // Every match has `://`, `:` and `@` in one token.
        if !contains(&f.src[s as usize..e as usize], b"://") {
            return;
        }
        // The lexer's literal tokens, as in `BidiSpoofing`.
        let mut hits: Vec<u32> = Vec::new();
        let mut run: Option<usize> = None;
        let check = |run: &mut Option<usize>, end: usize, hits: &mut Vec<u32>| {
            if let Some(start) = run.take() {
                if let Some(at) = find_leak(&f.src[start..end]) {
                    // The match starts with an ASCII character: `+ 1` is one byte.
                    hits.push((start + at + 1) as u32);
                }
            }
        };
        for c in f.tree.children(n) {
            let (cs, ce) = f.span(c);
            let (cs, ce) = (cs as usize, ce as usize);
            match f.tree.k(c) {
                K::LiteralStringEntry => {
                    for i in cs..ce {
                        if matches!(f.src[i], b'\n' | b'\r' | b'"' | b'\\' | b'$') {
                            check(&mut run, i, &mut hits);
                        } else if run.is_none() {
                            run = Some(i);
                        }
                    }
                }
                K::ShortTemplateEntry => {
                    check(&mut run, cs, &mut hits);
                    let rest = kotlin_template_name_end(&f.src[cs..ce]);
                    if cs + rest < ce {
                        run = Some(cs + rest);
                    }
                }
                _ => check(&mut run, cs, &mut hits),
            }
        }
        let last_end = f.tree.last_child(n).map_or(0, |c| f.span(c).1 as usize);
        check(&mut run, last_end, &mut hits);
        if hits.is_empty() || !visited(f, n) {
            return;
        }
        let times = uast_visits(f, n);
        for off in hits {
            for _ in 0..times {
                out.report(&AUTH_LEAK, n, off, "Possible credential leak");
            }
        }
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// `[\w+.-]`, with Java's ASCII `\w`.
fn is_scheme(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'+' | b'.' | b'-')
}

/// `[\w_.!~*'()%;&=+$,-]`.
fn is_legal(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')' | b'%' | b';' | b'&' | b'=' | b'+' | b'$' | b',' | b'-')
}

/// The byte offset of the first match of `AUTH_REGEXP` in one literal token whose password is
/// not a format specifier, if any.
///
/// Every part of the pattern is a maximal run of its class, closed by a character outside it
/// (`:`, `@`), so the match from a start is unique, and the leftmost start for a `://` is the
/// start of the scheme run before it.
fn find_leak(t: &[u8]) -> Option<usize> {
    // `str.length() > 512`, in UTF-16 units.
    let len16: usize = std::str::from_utf8(t).ok()?.chars().map(char::len_utf16).sum();
    if len16 > 512 {
        return None;
    }
    let mut i = 0;
    while i + 3 <= t.len() {
        let Some(k) = t[i..].windows(3).position(|w| w == b"://") else { break };
        let sep = i + k;
        let mut start = sep;
        while start > 0 && is_scheme(t[start - 1]) {
            start -= 1;
        }
        i = sep + 1;
        if start == sep {
            continue;
        }
        let run = |from: usize| {
            let mut j = from;
            while j < t.len() && is_legal(t[j]) {
                j += 1;
            }
            j
        };
        let user_end = run(sep + 3);
        if user_end == sep + 3 || t.get(user_end) != Some(&b':') {
            continue;
        }
        let pass_end = run(user_end + 1);
        if pass_end == user_end + 1 || t.get(pass_end) != Some(&b'@') {
            continue;
        }
        let host_end = run(pass_end + 1);
        if host_end == pass_end + 1 {
            continue;
        }
        // `find()` stops at the first match: a format-string password ends the search.
        let password = &t[user_end + 1..pass_end];
        if password.starts_with(b"%") && password.ends_with(b"s") && is_format(password) {
            return None;
        }
        return Some(start);
    }
    None
}

/// `StringFormatDetector.FORMAT` matching all of `s`:
/// `%(\d+\$)?([-+#, 0(<]*)?(\d+)?(\.\d+)?([tT])?([a-zA-Z%])`.
fn is_format(s: &[u8]) -> bool {
    let mut i = 1;
    let digits = |from: usize| {
        let mut j = from;
        while j < s.len() && s[j].is_ascii_digit() {
            j += 1;
        }
        j
    };
    // Argument index: digits are only taken with their `$` (nothing later accepts a `$`).
    let d = digits(i);
    if d > i && s.get(d) == Some(&b'$') {
        i = d + 1;
    }
    // Flags, greedily: a `0` taken here could only otherwise be (optional) width.
    while i < s.len() && matches!(s[i], b'-' | b'+' | b'#' | b' ' | b',' | b'0' | b'(' | b'<') {
        i += 1;
    }
    i = digits(i);
    if s.get(i) == Some(&b'.') {
        let d = digits(i + 1);
        if d == i + 1 {
            return false;
        }
        i = d;
    }
    // `([tT])?([a-zA-Z%])` to the end: one conversion character, or `t`/`T` and one.
    match &s[i.min(s.len())..] {
        [c] => c.is_ascii_alphabetic() || *c == b'%',
        [t, c] => matches!(t, b't' | b'T') && (c.is_ascii_alphabetic() || *c == b'%'),
        _ => false,
    }
}

// --- what UAST visits, as measured for `BidiSpoofing` (src/rules/lint/bidirectional_text.rs) --

/// The length of `$name` as the Kotlin lexer reads it in a template entry (`$` and a name of
/// letters, digits and `_` starting with a letter or `_`), or 1 for a lone `$`.
fn kotlin_template_name_end(text: &[u8]) -> usize {
    let Ok(s) = std::str::from_utf8(text) else { return text.len() };
    let mut chars = s.char_indices().skip(1);
    match chars.next() {
        Some((_, '`')) => return text.len(),
        Some((_, c)) if c == '_' || java::is_letter(c) => {}
        _ => return 1,
    }
    for (i, c) in chars {
        if !(c == '_' || java::is_letter(c) || java::is_digit(c)) {
            return i;
        }
    }
    text.len()
}

/// Whether UAST visits the string literals under `n` at all. Strings in a type's annotations and
/// in a value class's `init` blocks are not in the UAST tree; arguments of an annotation on a
/// member or top-level property are visited only when the annotation lands on the field or an
/// accessor (with no use site, that depends on the annotation class's `@Target`: not decided,
/// not reported).
fn visited(f: &KtFile, n: u32) -> bool {
    let mut ann = None;
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::AnnotationEntry | K::Annotation => ann = Some(a),
            K::TypeReference if ann.is_some() => return false,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    let Some(ann) = ann else {
        let init = f.tree.ancestor(n, &[K::ClassInitializer]);
        let class = init.and_then(|i| f.tree.parent_of(i)).and_then(|b| f.tree.parent_of(b));
        return !class.is_some_and(|c| f.tree.k(c) == K::Class && f.has_modifier(c, Soft::Value));
    };
    let Some(list) = f.tree.parent_of(ann) else { return true };
    if f.tree.k(list) != K::ModifierList {
        return true;
    }
    let Some(decl) = f.tree.parent_of(list) else { return true };
    let target = use_site(f, ann);
    match f.tree.k(decl) {
        K::TypeAlias | K::TypeParameter => false,
        K::Property if !is_local(f, decl) => matches!(target, Some(Soft::Field | Soft::Get | Soft::Set | Soft::Setparam | Soft::Delegate)),
        K::ValueParameter => target != Some(Soft::Property),
        _ => true,
    }
}

/// The use-site target of an annotation entry or `@[…]` group: `field` of `@field:Ann`.
fn use_site(f: &KtFile, ann: u32) -> Option<Soft> {
    let r = f.tok_range(ann);
    if r.end - r.start < 3 || f.tok(r.start).kind != T::At {
        return None;
    }
    let name = f.tok(r.start + 1);
    if f.tok(r.start + 2).kind != T::Colon {
        return None;
    }
    match name.soft() {
        s @ (Soft::Field | Soft::Get | Soft::Set | Soft::Setparam | Soft::Delegate | Soft::Property | Soft::Param | Soft::File | Soft::Receiver) => Some(s),
        _ => None,
    }
}
