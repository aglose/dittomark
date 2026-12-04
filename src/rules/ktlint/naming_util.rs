//! What ktlint's naming rules share: the name of a declaration as its `IDENTIFIER` leaf (backticks
//! kept), the keywords a backticked name may be, the imports that mark a test file, and the
//! regular expressions (`regExIgnoringDiacriticsAndStrokesOnLetters`: `A-Z` is `\p{Lu}`, `a-z` is
//! `\p{Ll}`).

use crate::kotlin::{KtFile, K, T};
use crate::regex::Regex;

/// The `IDENTIFIER` leaf of a declaration (its `Name` child): offset and text, backticks kept.
pub fn identifier<'a>(f: &KtFile<'a>, decl: u32) -> Option<(u32, &'a str)> {
    let n = f.tree.child(decl, K::Name)?;
    let (s, _) = f.span(n);
    Some((s, f.text_str(n)))
}

/// Hard and soft keywords, as `KtTokens.KEYWORDS` and `SOFT_KEYWORDS` name them (those whose debug
/// name has no upper-case letter: not `AS_SAFE`, `NOT_IN`, `NOT_IS`).
const KEYWORDS: &[&str] = &[
    "package", "as", "typealias", "class", "this", "super", "val", "var", "fun", "for", "null", "true", "false", "is", "in",
    "throw", "return", "break", "continue", "object", "if", "try", "else", "while", "do", "when", "interface", "typeof",
    "all", "file", "field", "property", "receiver", "param", "setparam", "delegate", "import", "where", "by", "get", "set",
    "constructor", "init", "context", "abstract", "enum", "contract", "open", "inner", "override", "private", "public",
    "internal", "protected", "catch", "out", "vararg", "reified", "dynamic", "companion", "sealed", "finally", "final",
    "lateinit", "data", "value", "inline", "noinline", "tailrec", "external", "annotation", "crossinline", "operator",
    "infix", "const", "suspend", "expect", "actual",
];

/// `isTokenKeywordBetweenBackticks`: the name without surrounding backticks is a keyword.
pub fn is_keyword_between_backticks(name: &str) -> bool {
    let inner = if name.len() >= 2 && name.starts_with('`') && name.ends_with('`') { &name[1..name.len() - 1] } else { name };
    KEYWORDS.contains(&inner)
}

/// `regExIgnoringDiacriticsAndStrokesOnLetters`.
pub fn ktlint_regex(pattern: &str) -> Regex {
    Regex::new(&pattern.replace("A-Z", "\\p{Lu}").replace("a-z", "\\p{Ll}")).expect("ktlint naming pattern")
}

/// The import directives of a file, each as its path: the names joined by `.` without backticks,
/// `.*` for an import of everything (`ImportPath.pathStr`), and the source text of the qualified
/// expression it names, if it has one (a single name has none).
pub fn import_paths<'a>(f: &KtFile<'a>, mut each: impl FnMut(&str, Option<&'a str>) -> bool) -> bool {
    let tree = f.tree;
    let Some(list) = tree.children(0).find(|&c| tree.k(c) == K::ImportList) else { return false };
    for d in tree.children(list) {
        if tree.k(d) != K::ImportDirective {
            continue;
        }
        let r = f.tok_range(d);
        let mut path = String::new();
        let mut names = 0;
        let (mut first, mut last) = (u32::MAX, 0u32);
        for t in r.start + 1..r.end {
            let tok = f.tok(t);
            let text = std::str::from_utf8(tok.text(f.src)).unwrap_or("");
            match tok.kind {
                T::Dot => path.push('.'),
                T::Mul => {
                    path.push('*');
                    break;
                }
                T::As | T::Semi => break,
                _ => {
                    names += 1;
                    path.push_str(text.trim_matches('`'));
                    if first == u32::MAX {
                        first = tok.start;
                    }
                    last = tok.end;
                }
            }
        }
        let dqe = (names >= 2).then(|| std::str::from_utf8(&f.src[first as usize..last as usize]).unwrap_or(""));
        if each(&path, dqe) {
            return true;
        }
    }
    false
}
