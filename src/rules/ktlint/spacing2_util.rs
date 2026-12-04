//! Helpers shared by the spacing rules of `function-*-spacing`, `*-list-spacing` and kin.

use super::util::*;
use crate::kotlin::KtFile;
use crate::rules::psi::{comment_binder, psi_start, trailing_end, Binds};

/// The length of a text in UTF-16 units, as ktlint's AST counts it.
pub fn u16_len(text: &[u8]) -> u32 {
    text.iter().map(|&b| ((b & 0xC0) != 0x80) as u32 + (b >= 0xF0) as u32).sum()
}

/// The length of the leaves from `l` (not included) towards the start (`forward` false) or the
/// end of the file, up to the first white space holding a line break (`ASTNode.leaves(forward)
/// .takeWhile { !it.isWhiteSpaceWithNewline }`).
///
/// A doc comment is one leaf here and several in ktlint's AST, where its line breaks are white
/// space of their own: this length is then longer than ktlint's, never shorter.
pub fn length_until_newline(f: &KtFile, l: Leaf, forward: bool) -> u32 {
    let mut n = 0;
    let mut at = l;
    loop {
        let next = if forward { next_leaf(f, at) } else { prev_leaf(f, at) };
        let Some(x) = next else { return n };
        if x.is_ws_with_newline(f) {
            return n;
        }
        n += u16_len(x.text(f));
        at = x;
    }
}

/// The line length other rules keep to (`EditorConfig.maxLineLength()`): `max_line_length`, or no
/// limit when `standard:max-line-length` is turned off.
pub fn max_line_length(out: &crate::rules::Sink) -> i32 {
    let ec = super::props(out);
    if ec.get("ktlint_standard_max-line-length").is_some_and(|v| v.eq_ignore_ascii_case("disabled")) {
        return i32::MAX;
    }
    ec.max_line_length()
}

/// Where a node starts and ends in the compiler's tree: with the comments its parser binds to it
/// (a doc comment before a declaration, the comments after it on its line).
pub fn psi_range(f: &KtFile, c: u32) -> (u32, u32) {
    let tree = f.tree;
    let start = psi_start(f, c);
    let mut end = f.span(c).1;
    if comment_binder(f, c) != Binds::Nothing {
        let next = tree.tok_end[c as usize].min(f.lexed.toks.len() as u32 - 1);
        end = trailing_end(f, end, f.tok(next).start);
    }
    (start, end)
}

/// The extents of a node's children that the parser binds comments to.
pub fn bound_children(f: &KtFile, n: u32) -> Vec<(u32, u32)> {
    f.tree.children(n).filter(|&c| comment_binder(f, c) != Binds::Nothing).map(|c| psi_range(f, c)).collect()
}

/// Whether a leaf lies inside one of these extents.
pub fn inside_any(f: &KtFile, l: Leaf, ranges: &[(u32, u32)]) -> bool {
    ranges.iter().any(|&(s, e)| l.start(f) >= s && l.end(f) <= e)
}
