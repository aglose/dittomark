//! `standard:dot-spacing` (`SpacingAroundDotRule`): no white space before a `.` on the same line,
//! none after it at all.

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
        crate::ktlint_meta!("standard:dot-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Dot]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        if let Some(l @ Leaf::Ws(s, _)) = prev_leaf_of_tok(f, t) {
            if !l.is_ws_with_newline(f) {
                out.ktlint(s, "Unexpected spacing before \".\"");
            }
        }
        if let Some(Leaf::Ws(s, _)) = next_leaf_of_tok(f, t) {
            out.ktlint(s, "Unexpected spacing after \".\"");
        }
    }
}
