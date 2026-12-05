//! `standard:no-line-break-after-else` (`NoLineBreakAfterElseRule`): a line break between `else`
//! and the `if` or `{` that follows it.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-line-break-after-else")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Else]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let Some(ws @ Leaf::Ws(s, _)) = next_leaf_of_tok(f, t) else { return };
        if !ws.is_ws_with_newline(f) {
            return;
        }
        if matches!(next_leaf(f, ws), Some(Leaf::Tok(n)) if matches!(f.tok(n).kind, T::If | T::LBrace)) {
            out.ktlint(s + 1, "Unexpected line break after \"else\"");
        }
    }
}
