//! detekt `WildcardImport` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/WildcardImport.kt
//! Default options: {"excludeImports": ["java.util.*"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "WildcardImport",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    /// `excludeImports`, each with one leading and one trailing `*` removed, as detekt stores them.
    exclude_imports: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { exclude_imports: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The code points whose case mappings Unicode 16 added: Rust maps them, the JDK the oracles run
/// on (21, Unicode 15) does not. Checked against `Character.toUpperCase` / `toLowerCase` of
/// JDK 21 for every char of the Basic Multilingual Plane.
fn newer_case_pair(u: u32) -> bool {
    matches!(u, 0x19B | 0x264 | 0x1C89 | 0x1C8A | 0xA7CB..=0xA7CF | 0xA7D2..=0xA7D5 | 0xA7DA..=0xA7DC)
}

/// Java's `Character.toUpperCase(char)`: Unicode's simple case mapping, on one UTF-16 unit (so
/// nothing beyond the Basic Multilingual Plane changes). Rust's `to_uppercase` is the full
/// mapping; where that is one char it is the simple one too, and where it is several the simple
/// one is the char itself, except for the Greek letters with a iota subscript, whose simple
/// upper case is their title-case form (`ᾳ` → `ᾼ`).
fn upper(c: char) -> char {
    let u = c as u32;
    if u > 0xFFFF || newer_case_pair(u) {
        return c;
    }
    let simple = match u {
        0x1F80..=0x1F87 | 0x1F90..=0x1F97 | 0x1FA0..=0x1FA7 => u + 8,
        0x1FB3 | 0x1FC3 | 0x1FF3 => u + 9,
        _ => {
            let mut it = c.to_uppercase();
            return match (it.next(), it.next()) {
                (Some(x), None) => x,
                _ => c,
            };
        }
    };
    char::from_u32(simple).unwrap_or(c)
}

/// Java's `Character.toLowerCase(char)`, likewise: the only char whose full lower case is
/// several chars is `İ`, whose simple lower case is `i`.
fn lower(c: char) -> char {
    if c as u32 > 0xFFFF || newer_case_pair(c as u32) {
        return c;
    }
    if c == '\u{130}' {
        return 'i';
    }
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l,
        _ => c,
    }
}

/// Kotlin's `String.contains(other, ignoreCase = true)`: at some position every char of `needle`
/// equals the one in `hay`, or their upper cases do, or the lower cases of those do.
fn contains_ignore_case(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    if hay.is_ascii() && needle.is_ascii() {
        let (h, n) = (hay.as_bytes(), needle.as_bytes());
        return h.len() >= n.len() && h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n));
    }
    let same = |a: char, b: char| {
        a == b || {
            let (ua, ub) = (upper(a), upper(b));
            ua == ub || lower(ua) == lower(ub)
        }
    };
    let mut start = hay.chars();
    loop {
        let mut h = start.clone();
        if needle.chars().all(|n| h.next().map_or(false, |c| same(c, n))) {
            return true;
        }
        if start.next().is_none() {
            return false;
        }
    }
}

/// `NameRenderingUtils.shouldBeEscaped`: a hard keyword, or a name with a character that is
/// neither `_` nor a letter or digit (Java's `Character.isLetterOrDigit` on each UTF-16 unit,
/// so no character beyond the BMP is one), or a name that does not start as a Java identifier.
fn should_be_escaped(name: &str) -> bool {
    if name.is_empty() || crate::kotlin::token::hard_keyword(name.as_bytes()) != T::Ident {
        return true;
    }
    if name.chars().any(|c| c != '_' && !((c as u32) <= 0xFFFF && (java::is_letter_or_digit(c)))) {
        return true;
    }
    // `Character.isJavaIdentifierStart`: of the characters that got this far, not a digit.
    name.chars().next().map_or(true, java::is_digit)
}

/// `NameRenderingUtils.renderFqName(FqNameUnsafe(fq).pathSegments())`: the segments are found
/// from the end, each at the last dot that is not between backticks nor right before a
/// backslash (`indexOfLastDotWithBackticksSupport`), and each is rendered by `Name.render`.
fn render_fq_name(fq: &str, out: &mut String) {
    let b = fq.as_bytes();
    let mut i = b.len() as isize - 1;
    let mut in_backticks = false;
    let mut last_dot = None;
    while i >= 0 {
        match b[i as usize] {
            b'.' if !in_backticks => {
                last_dot = Some(i as usize);
                break;
            }
            b'`' => in_backticks = !in_backticks,
            b'\\' => i -= 1,
            _ => {}
        }
        i -= 1;
    }
    let short = match last_dot {
        // An empty parent is the root, which has no segments.
        Some(d) => {
            if d > 0 {
                render_fq_name(&fq[..d], out);
                out.push('.');
            }
            &fq[d + 1..]
        }
        None => fq,
    };
    if should_be_escaped(short) {
        out.push('`');
        out.push_str(short);
        out.push('`');
    } else {
        out.push_str(short);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.exclude_imports = cfg
            .list("excludeImports", &["java.util.*"])
            .iter()
            .map(|s| {
                let s = s.strip_prefix('*').unwrap_or(s);
                s.strip_suffix('*').unwrap_or(s).to_string()
            })
            .collect();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // The imported path is the directive's own tokens up to `as`: names, dots and the `*`.
        // detekt tests `importPath.pathStr.contains("*")`, which a name in backticks can also
        // satisfy (`import a.`b*c``), so look inside names too.
        let toks = f.tok_range(n);
        let mut star = false;
        for t in toks.clone() {
            let tok = f.tok(t);
            match tok.kind {
                T::As => break,
                T::Mul => star = true,
                T::Ident if f.tok_text(t).contains(&b'*') => star = true,
                _ => {}
            }
        }
        if !star {
            return;
        }
        // `ImportPath.pathStr`: the imported `FqName` rendered, then `.*`. The `FqName` is the
        // names without their backticks joined by dots, and rendering splits that string again
        // at its dots (`FqNameUnsafe.compute`), so a name in backticks with a dot in it becomes
        // several segments (`a.`b.c`` is rendered `a.b.c`); each segment then gets backticks
        // back if it needs them (`Name.render`).
        let mut joined = String::new();
        let mut all_under = false;
        let mut seen_import = false;
        let mut any = false;
        for t in toks {
            let tok = f.tok(t);
            match tok.kind {
                T::As => break,
                // Nothing after the `*` is part of the path.
                T::Mul => {
                    all_under = true;
                    break;
                }
                T::Ident => {
                    // The `import` keyword itself is a soft keyword: an identifier token.
                    if !seen_import && tok.soft() == Soft::Import {
                        seen_import = true;
                        continue;
                    }
                    let text = f.tok_text(t);
                    let name = if text.len() >= 2 && text[0] == b'`' { &text[1..text.len() - 1] } else { text };
                    if any {
                        joined.push('.');
                    }
                    any = true;
                    joined.push_str(std::str::from_utf8(name).unwrap_or(""));
                }
                _ => {}
            }
        }
        if !any {
            return;
        }
        let mut path = String::new();
        render_fq_name(&joined, &mut path);
        if all_under {
            path.push_str(".*");
        }
        if self.exclude_imports.iter().any(|e| contains_ignore_case(&path, e)) {
            return;
        }
        path.push_str(" is a wildcard import. Replace it with fully qualified imports.");
        out.node(f, n, path);
    }
}
