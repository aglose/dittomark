//! What `TrailingCommaOnCallSiteRule` and `TrailingCommaOnDeclarationSiteRule` share: the state
//! of the comma before a closing token, and the findings for it.

use super::util::*;
use crate::kotlin::{KtFile, T};
use crate::rules::Sink;

/// The tokens that are node `n`'s own (not inside one of its children), in order.
pub fn own_toks<'a>(f: &'a KtFile, n: u32) -> impl Iterator<Item = u32> + 'a {
    let tree = f.tree;
    let (start, end) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
    let mut kids = tree.children(n).peekable();
    let mut t = start;
    std::iter::from_fn(move || {
        while t < end {
            if let Some(&c) = kids.peek() {
                if tree.tok_start[c as usize] <= t {
                    kids.next();
                    t = t.max(tree.tok_end[c as usize]);
                    continue;
                }
            }
            let r = t;
            t += 1;
            return Some(r);
        }
        None
    })
}

/// The first of node `n`'s own tokens of a kind.
pub fn first_own(f: &KtFile, n: u32, kind: T) -> Option<u32> {
    own_toks(f, n).find(|&t| f.tok(t).kind == kind)
}

/// The last of node `n`'s own tokens of a kind.
pub fn last_own(f: &KtFile, n: u32, kind: T) -> Option<u32> {
    own_toks(f, n).filter(|&t| f.tok(t).kind == kind).last()
}

/// Whether the bytes `s..e` hold a line break.
pub fn has_newline(f: &KtFile, s: u32, e: u32) -> bool {
    s < e && text(f, s, e).contains(&b'\n')
}

/// Whether a node's text holds a line break (`textContains('\n')`).
pub fn node_multiline(f: &KtFile, n: u32) -> bool {
    let (s, e) = f.span(n);
    has_newline(f, s, e)
}

/// `hasNewLineInClosedRange(from, to)` for two tokens: a line break anywhere from the start of the
/// first to the end of the second.
pub fn newline_between(f: &KtFile, from: u32, to: u32) -> bool {
    has_newline(f, f.tok(from).start, f.tok(to).end)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Exists,
    Missing,
    Redundant,
    NotExists,
}

/// The comma right before the closing token `close` (`findPreviousTrailingCommaNodeOrNull` of
/// its previous leaf: the code leaf before it, if a comma).
pub fn trailing_comma(f: &KtFile, close: u32) -> Option<u32> {
    let p = close.checked_sub(1)?;
    (f.tok(p).kind == T::Comma).then_some(p)
}

pub fn state(multiline: bool, comma: Option<u32>) -> State {
    match (multiline, comma.is_some()) {
        (true, true) => State::Exists,
        (true, false) => State::Missing,
        (false, true) => State::Redundant,
        (false, false) => State::NotExists,
    }
}

/// The text of the closing token, for the message.
pub fn close_text(f: &KtFile, close: u32) -> String {
    String::from_utf8_lossy(f.tok_text(close)).into_owned()
}

pub fn unnecessary(f: &KtFile, comma: u32, close: u32, out: &mut Sink) {
    out.ktlint(f.tok(comma).start, format!("Unnecessary trailing comma before \"{}\"", close_text(f, close)));
}

/// Where a missing comma goes: the end of the code leaf before the closing token.
pub fn missing_at(f: &KtFile, close: u32) -> Option<u32> {
    close.checked_sub(1).map(|p| f.tok(p).end)
}
