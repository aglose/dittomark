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

/// Java's `Character.toUpperCase` / `toLowerCase` on one char: a mapping that is not one-to-one
/// leaves the char as it is.
fn upper(c: char) -> char {
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

fn lower(c: char) -> char {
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
    use super::unnecessary_backticks::{java_is_digit, java_is_letter};
    if name.is_empty() || crate::kotlin::token::hard_keyword(name.as_bytes()) != T::Ident {
        return true;
    }
    if name.chars().any(|c| c != '_' && !((c as u32) <= 0xFFFF && (java_is_letter(c) || java_is_digit(c)))) {
        return true;
    }
    // `Character.isJavaIdentifierStart`: of the characters that got this far, not a digit.
    name.chars().next().map_or(true, java_is_digit)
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
        // `ImportPath.pathStr`: the names without their backticks joined by dots, then `.*`.
        let mut path = String::new();
        let mut all_under = false;
        let mut seen_import = false;
        for t in toks {
            let tok = f.tok(t);
            match tok.kind {
                T::As => break,
                T::Mul => all_under = true,
                T::Ident => {
                    // The `import` keyword itself is a soft keyword: an identifier token.
                    if !seen_import && tok.soft() == Soft::Import {
                        seen_import = true;
                        continue;
                    }
                    let text = f.tok_text(t);
                    let name = if text.len() >= 2 && text[0] == b'`' { &text[1..text.len() - 1] } else { text };
                    let name = std::str::from_utf8(name).unwrap_or("");
                    if !path.is_empty() {
                        path.push('.');
                    }
                    // `Name.render()` puts back the backticks a name cannot do without.
                    if should_be_escaped(name) {
                        path.push('`');
                        path.push_str(name);
                        path.push('`');
                    } else {
                        path.push_str(name);
                    }
                }
                _ => {}
            }
        }
        if path.is_empty() {
            return;
        }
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
