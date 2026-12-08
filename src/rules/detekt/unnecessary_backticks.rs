//! detekt `UnnecessaryBackticks` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnnecessaryBackticks.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryBackticks",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Backticks are unnecessary.";

/// Whether the name between the backticks could be written without them: detekt's
/// `unquoted.isIdentifier() && !unquoted.isKeyword()`.
fn is_plain_identifier(name: &[u8]) -> bool {
    if name.is_empty() {
        return false;
    }
    // `isIdentifier`: not a hard keyword, and made of `_`, letters and (not first) digits.
    if crate::kotlin::token::hard_keyword(name) != T::Ident {
        return false;
    }
    if name.is_ascii() {
        if name[0].is_ascii_digit() || !name.iter().all(|&b| b == b'_' || b.is_ascii_alphanumeric()) {
            return false;
        }
    } else {
        let Ok(text) = std::str::from_utf8(name) else { return false };
        for (i, c) in text.char_indices() {
            if !(c == '_' || java::is_letter(c) || (i > 0 && java::is_digit(c))) {
                return false;
            }
        }
    }
    // `isKeyword`: detekt compares with the *debug names* of the keyword tokens, which for the
    // hard keywords are the keywords themselves but for `!in`, `!is` and `as?` are `NOT_IN`,
    // `NOT_IS` and `AS_SAFE`: names in backticks spelled so are left alone. So is a name made
    // of underscores only.
    if matches!(name, b"NOT_IN" | b"NOT_IS" | b"AS_SAFE") || name.iter().all(|&b| b == b'_') {
        return false;
    }
    true
}

/// `canPlaceAfterSimpleNameEntry(nextSibling)` for the `$`name`` template entry whose name is
/// token `t`:
/// false when what follows in the string would run into the name without its backticks.
///
/// The Kotlin function matches the next entry's whole text against
/// `([a-zA-Z0-9_]|[^\p{ASCII}]).*`. The next entry is one lexer token: literal text up to a
/// line break, a `\` or a `$`; and `.` does not match a line terminator, so a literal with a
/// Unicode line separator in it (U+0085, U+2028, U+2029) does not match, and the backticks
/// are reported. (A carriage return never gets that far: line ends are `\n` by then, in detekt
/// and in the engine alike.)
fn can_place_after_simple_name_entry(f: &KtFile, t: u32) -> bool {
    let next = f.tok(t + 1);
    if next.kind != T::StrPart {
        return true;
    }
    let text = next.text(f.src);
    let Some(&first) = text.first() else { return true };
    if !(first == b'_' || first.is_ascii_alphanumeric() || first >= 0x80) {
        return true;
    }
    // The rest of the literal, after its first character, up to where the Kotlin lexer ends it.
    let rest = &text[char_len(first).min(text.len())..];
    let end = rest.iter().position(|&b| b == b'\n' || b == b'\\').unwrap_or(rest.len());
    let rest = &rest[..end];
    rest.windows(2).any(|w| w == [0xC2, 0x85]) || rest.windows(3).any(|w| w == [0xE2, 0x80, 0xA8] || w == [0xE2, 0x80, 0xA9])
}

/// The length of the UTF-8 sequence a lead byte starts.
fn char_len(b: u8) -> usize {
    match b {
        0xF0..=0xFF => 4,
        0xE0..=0xEF => 3,
        0xC0..=0xDF => 2,
        _ => 1,
    }
}

/// The innermost node that contains a token: its `KtElement` parent in PSI, where detekt looks
/// for `@Suppress`.
fn node_of_token(f: &KtFile, t: u32) -> u32 {
    let tree = f.tree;
    // Nodes are in pre-order, so their first tokens never decrease: the last node that starts
    // at or before the token is inside the innermost node that contains it.
    let mut n = (tree.tok_start.partition_point(|&s| s <= t) as u32).saturating_sub(1);
    while tree.tok_end[n as usize] <= t {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => break,
        }
    }
    n
}

/// The node a doc comment (an index into `f.lexed.comments`) is a child of in PSI, where detekt
/// starts looking for `@Suppress`: the declaration it is bound to, or else the node around it
/// (the parent of the outermost node that starts right after it).
fn node_of_comment(f: &KtFile, c: usize) -> u32 {
    if let Some(owner) = kdoc_owner(f, c) {
        return owner;
    }
    let tree = f.tree;
    let toks = f.toks();
    let t = toks.partition_point(|tok| tok.start < f.lexed.comments[c].end) as u32;
    if t as usize >= toks.len() {
        return 0;
    }
    let mut n = node_of_token(f, t);
    if tree.tok_start[n as usize] != t {
        return n;
    }
    while let Some(p) = tree.parent_of(n) {
        if tree.tok_start[p as usize] != t {
            break;
        }
        n = p;
    }
    tree.parent_of(n).unwrap_or(n)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    /// detekt looks at every identifier leaf that is a child of a `KtElement`: every identifier
    /// token of the file, and the names in the links of doc comments (`[`name`]`), which are
    /// PSI elements too. A string's `$`name`` is a `$` token and an identifier, as in PSI.
    fn file(&self, f: &KtFile, out: &mut Sink) {
        if !f.src.contains(&b'`') {
            return;
        }
        let src = f.src;
        for (t, tok) in f.toks().iter().enumerate() {
            let t = t as u32;
            match tok.kind {
                T::Ident => {
                    let text = tok.text(src);
                    if text.len() >= 2 && text[0] == b'`' && text[text.len() - 1] == b'`' && is_plain_identifier(&text[1..text.len() - 1]) {
                        // The name of a string's `$`name`` entry (the lexer makes the `$` a token
                        // of its own) only if the text after it would not run into the name.
                        let in_template = t > 0 && f.tok(t - 1).kind == T::ShortTemplate;
                        if !in_template || can_place_after_simple_name_entry(f, t) {
                            // detekt looks at the identifier children of `KtElement`s only: an
                            // identifier directly inside an error (a `PsiErrorElement`, such as
                            // a stray name in a class body) is not seen.
                            let node = node_of_token(f, t);
                            if f.tree.k(node) != K::Error {
                                out.at(node, tok.start, MESSAGE);
                                out.sig_span(tok.start, tok.end);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        for (ci, comment) in f.lexed.comments.iter().enumerate().filter(|(_, c)| c.kind == CommentKind::KDoc) {
            let text = &src[comment.start as usize..comment.end as usize];
            if !text.contains(&b'`') {
                continue;
            }
            let mut node = None;
            // Every `KDocLink` (`[name]`, and a tag's subject such as `@param name`) holds a
            // `KDocName`, whose names are identifiers: each pair of backticks in it is one.
            crate::kotlin::kdoc::tokens(src, comment.start, comment.end, |toks| {
                for t in toks.iter().filter(|t| t.kind == crate::kotlin::kdoc::KT::Link) {
                    let (start, end) = (t.start as usize, t.end as usize);
                    let mut i = start;
                    while let Some(open) = src[i..end].iter().position(|&b| b == b'`').map(|p| i + p) {
                        let Some(close) = src[open + 1..end].iter().position(|&b| b == b'`').map(|p| open + 1 + p) else { break };
                        if is_plain_identifier(&src[open + 1..close]) {
                            let node = *node.get_or_insert_with(|| node_of_comment(f, ci));
                            out.at(node, open as u32, MESSAGE);
                            out.sig_span(open as u32, close as u32 + 1);
                        }
                        i = close + 1;
                    }
                }
            });
        }
    }
}
