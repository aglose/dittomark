//! What ktlint's rules keep asking of the AST (`ASTNodeExtension.kt`), over greenlight's tokens,
//! nodes and leaves. Code leaves are tokens: white space and comments are never tokens here.

pub use crate::kotlin::leaves::{self, next_leaf, next_leaf_of_tok, owner, owner_kind, prev_leaf, prev_leaf_of_tok, tok_count, ws_after, ws_before, Leaf};
use crate::kotlin::{KtFile, K, T};

/// The rule's meta, from the generated inventory.
#[doc(hidden)] // internal (the built-in ktlint rules), not semver-stable
#[macro_export]
macro_rules! ktlint_meta {
    ($id:expr) => {{
        static M: std::sync::OnceLock<&'static $crate::rules::RuleMeta> = std::sync::OnceLock::new();
        *M.get_or_init(|| $crate::rules::ktlint::meta($id))
    }};
}

/// The token before `t` (ktlint's `prevCodeLeaf`).
#[inline]
pub fn prev_code(t: u32) -> Option<u32> {
    t.checked_sub(1)
}

/// The token after `t` (ktlint's `nextCodeLeaf`), `None` at the end.
#[inline]
pub fn next_code(f: &KtFile, t: u32) -> Option<u32> {
    let n = t + 1;
    if n < tok_count(f) {
        Some(n)
    } else {
        None
    }
}

/// Whether a token lies inside a node of one of these kinds (`isPartOf`).
pub fn inside(f: &KtFile, t: u32, kinds: &[K]) -> bool {
    let o = owner(f, t);
    kinds.contains(&f.tree.k(o)) || f.tree.ancestor(o, kinds).is_some()
}

/// The text of a byte range.
#[inline]
pub fn text<'a>(f: &KtFile<'a>, s: u32, e: u32) -> &'a [u8] {
    &f.src[s as usize..e as usize]
}

/// Whether the white space before token `t` holds a line break.
#[inline]
pub fn newline_before(f: &KtFile, t: u32) -> bool {
    ws_before(f, t).is_some_and(|(s, e)| text(f, s, e).contains(&b'\n'))
}

/// Whether the white space after token `t` holds a line break.
#[inline]
pub fn newline_after(f: &KtFile, t: u32) -> bool {
    ws_after(f, t).is_some_and(|(s, e)| text(f, s, e).contains(&b'\n'))
}

/// Whether a node is empty (holds no token): PSI's element with no children.
#[inline]
pub fn is_empty(f: &KtFile, n: u32) -> bool {
    f.tree.tok_end[n as usize] <= f.tree.tok_start[n as usize]
}

/// The first token of a node, if it has any.
#[inline]
pub fn first_tok(f: &KtFile, n: u32) -> Option<u32> {
    (!is_empty(f, n)).then(|| f.tree.tok_start[n as usize])
}

/// The last token of a node, if it has any.
#[inline]
pub fn last_tok(f: &KtFile, n: u32) -> Option<u32> {
    (!is_empty(f, n)).then(|| f.tree.tok_end[n as usize] - 1)
}

/// Whether token `t` is the node's own (not inside one of its children).
pub fn is_own(f: &KtFile, n: u32, t: u32) -> bool {
    owner(f, t) == n
}

/// The 1-based column of a byte offset as ktlint counts it (UTF-16 units from the line start).
pub fn column(f: &KtFile, off: u32) -> u32 {
    f.lexed.line_col(f.src, off).1
}

/// Whether a token is one of the hard or soft keywords.
#[inline]
pub fn tok_is(f: &KtFile, t: u32, kind: T) -> bool {
    f.tok(t).kind == kind
}

/// The leaves of the bytes `from..to` between two tokens, in order: white space and comments.
pub fn each_gap_leaf(f: &KtFile, from: u32, to: u32, mut cb: impl FnMut(Leaf)) {
    let mut at = from;
    for c in leaves::comments_in(f, from, to) {
        let cm = f.lexed.comments[c as usize];
        if cm.start > at {
            cb(Leaf::Ws(at, cm.start));
        }
        cb(Leaf::Comment(c));
        at = cm.end;
    }
    if to > at {
        cb(Leaf::Ws(at, to));
    }
}

/// Kotlin's `Char.isWhitespace` (Java's white space or a Unicode space separator).
pub fn kt_whitespace(c: char) -> bool {
    c.is_whitespace() && c != '\u{85}' || c == '\u{1c}' || c == '\u{1d}' || c == '\u{1e}' || c == '\u{1f}'
}

/// The length in bytes of `s` without its trailing white space (Kotlin's `trimEnd()`).
pub fn trim_end_len(s: &str) -> usize {
    s.trim_end_matches(kt_whitespace).len()
}
