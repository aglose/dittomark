//! detekt `StringShouldBeRawString` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/StringShouldBeRawString.kt
//! Default options: {"maxEscapedCharacterCount": 2, "ignoredCharacters": []}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "StringShouldBeRawString",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max_escaped_character_count: i64,
    /// Which of `\t`, `\"`, `\\`, `\n` are in `ignoredCharacters` (nothing else can match).
    ignore_t: bool,
    ignore_quote: bool,
    ignore_backslash: bool,
    ignore_n: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { max_escaped_character_count: 2, ignore_t: false, ignore_quote: false, ignore_backslash: false, ignore_n: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// The matches of detekt's `\\[t"\\n]` in a string's source text that are not ignored. It is
    /// the *text* that is searched, from the opening quote to the closing one, so what is inside
    /// a `${…}` counts too (a nested string's escapes, for instance), and `\\n` is one match
    /// (`\\`), not two.
    fn escapes(&self, text: &[u8]) -> i64 {
        let mut count = 0;
        let mut i = 0;
        while i + 1 < text.len() {
            if text[i] != b'\\' {
                i += 1;
                continue;
            }
            let counted = match text[i + 1] {
                b't' => !self.ignore_t,
                b'"' => !self.ignore_quote,
                b'\\' => !self.ignore_backslash,
                b'n' => !self.ignore_n,
                _ => {
                    i += 1;
                    continue;
                }
            };
            count += counted as i64;
            i += 2;
        }
        count
    }
}

/// `"(?:\\")*"`: a string of nothing but escaped quotes (`""`, `"\""`, `"\"\""`, …).
fn only_quotes(text: &[u8]) -> bool {
    let n = text.len();
    n >= 2 && n % 2 == 0 && text[0] == b'"' && text[n - 1] == b'"' && text[1..n - 1].chunks(2).all(|c| c == b"\\\"")
}

#[inline]
fn is_raw(f: &KtFile, string: u32) -> bool {
    f.first_tok(string).is_raw_string()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max_escaped_character_count = cfg.int("maxEscapedCharacterCount", 2);
        let ignored = cfg.list("ignoredCharacters", &[]);
        let has = |s: &str| ignored.iter().any(|i| i == s);
        self.ignore_t = has("\\t");
        self.ignore_quote = has("\\\"");
        self.ignore_backslash = has("\\\\");
        self.ignore_n = has("\\n");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn node(&self, f: &KtFile, s: u32, out: &mut Sink) {
        let tree = f.tree;
        // `getRootExpression`: the top of the chain of binary and parenthesized expressions the
        // string sits in (any binary operator: `+`, `==`, `to`, `=`, `?:`, …), without the
        // parentheses around it.
        let mut top = s;
        while let Some(p) = tree.parent_of(top).filter(|&p| matches!(tree.k(p), K::Binary | K::Parenthesized)) {
            top = p;
        }
        let root = deparenthesize(f, top);

        let count = if root == s {
            if is_raw(f, s) {
                return;
            }
            self.escapes(f.text(s))
        } else {
            // The root is a binary expression (a string merely in parentheses is its own root).
            // A string in a binary expression is looked at only if it is the tree's "pivot": the
            // leftmost operand if that is a string, else the rightmost operand (and if that is
            // not this string, nothing is). The tree is then judged, and reported, as a whole.
            if pivot(f, root) != s {
                return;
            }
            // `getStringSequenceExcludingRawString`: the tree's operands that are strings (seen
            // through parentheses, labels and annotations), raw ones aside. Strings deeper inside
            // other operands (call arguments, receivers) are trees of their own.
            let mut count = 0;
            let end = tree.end[root as usize];
            let mut n = root;
            while n < end {
                match tree.k(n) {
                    K::Binary | K::Parenthesized | K::Labeled | K::Annotated => n += 1,
                    K::StringTemplate => {
                        if !is_raw(f, n) {
                            count += self.escapes(f.text(n));
                        }
                        n = tree.end[n as usize];
                    }
                    _ => n = tree.end[n as usize],
                }
            }
            count
        };
        if count <= self.max_escaped_character_count {
            return;
        }

        // Not when this string is nothing but quotes, and not inside a call of `replaceIndent` or
        // `prependIndent` (the nearest enclosing call, however far up).
        if only_quotes(f.text(s)) {
            return;
        }
        if let Some(call) = tree.ancestor(s, &[K::Call]) {
            if tree.first_child(call).map_or(false, |callee| matches!(f.text(callee), b"replaceIndent" | b"prependIndent")) {
                return;
            }
        }
        out.node(f, root, "String with escape characters should be converted to raw string");
    }
}

/// detekt's `isPivotElementInTheTree`: follow left operands down from the root; if that ends at a
/// string, it is the pivot, otherwise whatever following right operands ends at is.
fn pivot(f: &KtFile, root: u32) -> u32 {
    let tree = f.tree;
    let mut n = root;
    while tree.k(n) == K::Binary {
        match tree.first_child(n) {
            Some(left) => n = deparenthesize(f, left),
            None => break,
        }
    }
    if tree.k(n) == K::StringTemplate {
        return n;
    }
    n = root;
    while tree.k(n) == K::Binary {
        // A binary expression whose right operand is missing is its own rightmost element.
        match tree.last_child(n).filter(|&right| !matches!(tree.k(right), K::OperationRef | K::Error)) {
            Some(right) => n = deparenthesize(f, right),
            None => break,
        }
    }
    n
}
