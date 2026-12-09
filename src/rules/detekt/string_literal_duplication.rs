//! detekt `StringLiteralDuplication` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/StringLiteralDuplication.kt
//! Default options: {"allowedDuplications": 2, "ignoreAnnotation": true, "allowedWithLengthLessThan": 5, "ignoreStringsRegex": "$^"}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "StringLiteralDuplication",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

const MESSAGE: &str = "Multiple occurrences of the same string literal within a single file detected. \
                       Prefer extracting the string literal into a property or constant.";

pub struct Rule {
    allowed_duplications: i64,
    ignore_annotation: bool,
    allowed_with_length_less_than: i64,
    /// `ignoreStringsRegex`. `None` when it is detekt's default, `$^`, which matches the empty
    /// string and nothing else; `Some(Err)` when it is a pattern greenlight's matcher cannot read.
    ignore_strings: Option<Result<Regex, ()>>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_duplications: 2, ignore_annotation: true, allowed_with_length_less_than: 5, ignore_strings: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// One string literal that counts: its content, hashed, and where it is.
struct Literal {
    hash: u64,
    node: u32,
    start: u32,
    end: u32,
}

/// The content of a literal as the compiler has it. The compiler reads a file with every line
/// break turned into `\n`, so in a file with CRLF line endings a line break inside a raw string
/// is one character, not two: for the length, for the pattern, and for whether two strings are
/// the same. Borrowed unless there is a `\r` to take out.
fn content(text: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    if !text.contains(&b'\r') {
        return std::borrow::Cow::Borrowed(text);
    }
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'\r' {
            // `\r\n` and a `\r` alone are both one `\n`.
            out.push(b'\n');
            if text.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
        } else {
            out.push(text[i]);
        }
        i += 1;
    }
    std::borrow::Cow::Owned(out)
}

/// `String.length`: UTF-16 code units.
fn utf16_len(s: &[u8]) -> i64 {
    if s.is_ascii() {
        return s.len() as i64;
    }
    String::from_utf8_lossy(s).chars().map(|c| c.len_utf16() as i64).sum()
}

fn fnv(s: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in s {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

impl Rule {
    /// `plainContent` of a string template: its source text between the quotes, templates and
    /// escapes as written. An interpolation prefix (`$$"…"`) is not part of it.
    fn plain_content(f: &KtFile, s: u32) -> (u32, u32) {
        let toks = f.tok_range(s);
        let (start, end) = f.span(s);
        if toks.is_empty() {
            return (start, end);
        }
        let from = f.tok(toks.start).end;
        let last = f.tok(toks.end - 1);
        // An unterminated string has no closing quote to take off.
        let to = if toks.len() > 1 && last.kind == T::CloseQuote { last.start } else { end };
        (from.min(to), to)
    }

    fn ignored_by_regex(&self, text: &[u8]) -> bool {
        match &self.ignore_strings {
            None => text.is_empty(),
            Some(Ok(re)) => std::str::from_utf8(text).map_or(false, |t| re.matches(t)),
            Some(Err(())) => false,
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_duplications = cfg.int("allowedDuplications", 2);
        self.ignore_annotation = cfg.bool("ignoreAnnotation", true);
        self.allowed_with_length_less_than = cfg.int("allowedWithLengthLessThan", 5);
        let pattern = cfg.str("ignoreStringsRegex", "$^");
        self.ignore_strings = if pattern == "$^" { None } else { Some(Regex::new(&pattern).map_err(|_| ())) };
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        let n = tree.len();
        let mut literals: Vec<Literal> = Vec::new();
        let mut i = 0;
        while i < n {
            match tree.k(i) {
                // `ignoreAnnotation`: a string anywhere inside an annotation entry.
                K::AnnotationEntry if self.ignore_annotation => i = tree.end[i as usize],
                K::StringTemplate => {
                    let (start, end) = Self::plain_content(f, i);
                    let text = content(&f.src[start as usize..end as usize]);
                    // `text.length < allowedWithLengthLessThan` comes first: at the defaults no
                    // short string reaches the pattern.
                    if utf16_len(&text) >= self.allowed_with_length_less_than && !self.ignored_by_regex(&text) {
                        literals.push(Literal { hash: fnv(&text), node: i, start, end });
                    }
                    // The visitor does not go on into a string it has seen: a string inside
                    // a template (`"a ${f("b")}"`) is not looked at.
                    i = tree.end[i as usize];
                }
                _ => i += 1,
            }
        }
        if (literals.len() as i64) <= self.allowed_duplications {
            return;
        }
        // Equal contents next to each other, each run in source order.
        let text = |l: &Literal| content(&f.src[l.start as usize..l.end as usize]);
        literals.sort_unstable_by(|a, b| a.hash.cmp(&b.hash).then_with(|| text(a).cmp(&text(b))).then(a.node.cmp(&b.node)));
        let mut i = 0;
        while i < literals.len() {
            let mut j = i + 1;
            while j < literals.len() && literals[j].hash == literals[i].hash && text(&literals[j]) == text(&literals[i]) {
                j += 1;
            }
            if (j - i) as i64 > self.allowed_duplications {
                // At the first occurrence; the others are the finding's references.
                out.node(f, literals[i].node, MESSAGE);
            }
            i = j;
        }
    }
}
