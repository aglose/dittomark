//! detekt `ForbiddenImport` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenImport.kt
//! Default options: {"forbiddenImports": [], "allowedImports": []}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenImport",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    forbidden_imports: Vec<(Glob, Option<String>)>,
    allowed_imports: Vec<Glob>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { forbidden_imports: Vec::new(), allowed_imports: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `pathGlobToRegex`: `.` is a literal dot, `*` is `.*`, `?` is `.`, and whatever else the
/// pattern holds goes to the regex engine as it is. A pattern of nothing but literals and those
/// two wildcards is matched here without building anything; any other is compiled as detekt
/// compiles it.
pub(crate) enum Glob {
    Simple(String),
    Regex(Regex),
}

impl Glob {
    pub(crate) fn new(pattern: &str) -> Option<Glob> {
        if !pattern.contains(|c| matches!(c, '\\' | '^' | '$' | '|' | '+' | '(' | ')' | '[' | ']' | '{' | '}')) {
            return Some(Glob::Simple(pattern.to_string()));
        }
        // `None`: a pattern `java.util.regex` does not compile.
        Regex::new(&pattern.replace('.', "\\.").replace('*', ".*").replace('?', ".")).ok().map(Glob::Regex)
    }

    pub(crate) fn matches(&self, text: &str) -> bool {
        match self {
            Glob::Simple(p) => wildcard(p.as_bytes(), text.as_bytes()),
            Glob::Regex(r) => r.matches(text),
        }
    }
}

/// `*` any run of characters, `?` any one character, everything else itself; the whole text.
fn wildcard(p: &[u8], s: &[u8]) -> bool {
    let (mut pi, mut si) = (0usize, 0usize);
    let mut star: Option<(usize, usize)> = None;
    loop {
        if pi < p.len() && p[pi] == b'*' {
            star = Some((pi + 1, si));
            pi += 1;
        } else if si < s.len() && pi < p.len() && (p[pi] == s[si] || (p[pi] == b'?' && (s[si] & 0xC0) != 0x80)) {
            // `?` is one character: step over the rest of its bytes.
            if p[pi] == b'?' {
                si += 1;
                while si < s.len() && (s[si] & 0xC0) == 0x80 {
                    si += 1;
                }
            } else {
                si += 1;
            }
            pi += 1;
        } else if si == s.len() && pi == p.len() {
            return true;
        } else if let Some((sp, ss)) = star {
            if ss >= s.len() {
                return false;
            }
            // Let the last `*` take one more character.
            let mut ns = ss + 1;
            while ns < s.len() && (s[ns] & 0xC0) == 0x80 {
                ns += 1;
            }
            star = Some((sp, ns));
            pi = sp;
            si = ns;
        } else {
            return false;
        }
    }
}

const KEYWORDS: &[&str] = &[
    "package", "as", "typealias", "class", "this", "super", "val", "var", "fun", "for", "null", "true", "false", "is", "in", "throw", "return", "break",
    "continue", "object", "if", "try", "else", "while", "do", "when", "interface", "typeof",
];

/// The compiler's `shouldBeEscaped` (`NameRenderingUtils`): a keyword, a name with a UTF-16 unit
/// that `Character.isLetterOrDigit(char)` rejects other than `_` (so every character outside the
/// Basic Multilingual Plane, whose two surrogates are neither), an empty name, or one whose first
/// code point `Character.isJavaIdentifierStart` rejects.
fn should_be_escaped(name: &str) -> bool {
    KEYWORDS.contains(&name)
        || name.chars().any(|c| c != '_' && (c as u32 > 0xFFFF || !java::is_letter_or_digit(c)))
        || name.chars().next().map_or(true, |c| !java::is_java_identifier_start(c))
}

impl Rule {
    /// `importPath.pathStr`: the imported name as the compiler renders it, each segment without
    /// its backticks unless it needs them, joined by single dots, `.*` after a star import, the
    /// alias left out. Borrowed from the source when it is written exactly so.
    fn import_path<'a>(f: &KtFile<'a>, n: u32) -> Option<std::borrow::Cow<'a, str>> {
        let toks = f.tok_range(n);
        let first = toks.start + 1;
        let mut end = first;
        let mut plain = true;
        let mut star = false;
        let mut names = 0u32;
        while end < toks.end {
            let tok = f.tok(end);
            match tok.kind {
                T::Ident => {
                    names += 1;
                    // A name the renderer leaves alone is ASCII without backticks (written
                    // without them it is no keyword, and does not start with a digit).
                    plain &= f.tok_text(end).is_ascii() && f.src[tok.start as usize] != b'`';
                }
                T::Dot => {}
                T::Mul => star = true,
                _ => break,
            }
            plain &= end == first || f.tok(end - 1).end == tok.start;
            end += 1;
        }
        if names == 0 {
            return None;
        }
        if plain {
            let text = &f.src[f.tok(first).start as usize..f.tok(end - 1).end as usize];
            return std::str::from_utf8(text).ok().map(std::borrow::Cow::Borrowed);
        }
        let mut path = String::new();
        for t in first..end {
            if f.tok(t).kind != T::Ident {
                continue;
            }
            if !path.is_empty() {
                path.push('.');
            }
            // Each segment is a `Name` (the identifier without its backticks), rendered again.
            let text = std::str::from_utf8(f.tok_text(t)).unwrap_or("");
            let bare = text.strip_prefix('`').and_then(|s| s.strip_suffix('`')).unwrap_or(text);
            if should_be_escaped(bare) {
                path.push('`');
                path.push_str(bare);
                path.push('`');
            } else {
                path.push_str(bare);
            }
        }
        if star {
            path.push_str(".*");
        }
        Some(std::borrow::Cow::Owned(path))
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        // A pattern that does not compile after glob translation fails detekt's run.
        let glob = |key: &str, p: &str| {
            let g = Glob::new(p);
            if g.is_none() {
                cfg.invalid(key, format!("`{p}` is not a valid pattern"));
            }
            g
        };
        self.forbidden_imports = cfg
            .values_with_reason("forbiddenImports", &[])
            .into_iter()
            .filter_map(|(value, reason)| glob("forbiddenImports", &value).map(|g| (g, reason)))
            .collect();
        self.allowed_imports = cfg.list("allowedImports", &[]).iter().filter_map(|p| glob("allowedImports", p)).collect();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if self.forbidden_imports.is_empty() {
            return;
        }
        let Some(import) = Rule::import_path(f, n) else { return };
        // The first pattern that matches decides the reason; any allowed pattern lets it through.
        let Some((_, reason)) = self.forbidden_imports.iter().find(|(g, _)| g.matches(&import)) else { return };
        if self.allowed_imports.iter().any(|g| g.matches(&import)) {
            return;
        }
        let msg = match reason {
            Some(reason) => format!("The import `{import}` has been forbidden: {reason}"),
            None => format!("The import `{import}` has been forbidden in the detekt config."),
        };
        out.node(f, n, msg);
    }
}
