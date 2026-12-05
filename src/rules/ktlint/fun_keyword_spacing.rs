//! `standard:fun-keyword-spacing` (`FunKeywordSpacingRule`): one space after `fun`.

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
        crate::ktlint_meta!("standard:fun-keyword-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Fun]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        match next_leaf_of_tok(f, t) {
            Some(l @ Leaf::Ws(s, _)) if l.text(f) != b" " => out.ktlint(s, "Single space expected after the fun keyword"),
            Some(Leaf::Tok(n)) if f.tok(n).kind == T::Ident => {
                out.ktlint(f.tok(n).start, "Space expected between the fun keyword and backtick")
            }
            _ => {}
        }
    }
}
