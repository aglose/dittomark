//! Helpers shared by the spacing rules of `function-*-spacing`, `*-list-spacing` and kin.

use super::util::*;
use crate::kotlin::KtFile;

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
