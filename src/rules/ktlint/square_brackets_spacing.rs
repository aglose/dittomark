//! `standard:square-brackets-spacing` (`SpacingAroundSquareBracketsRule`): no white space on the
//! same line before `[` or `]` (in a collection literal, only before `]`), nor after `[`.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn ws_no_newline(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_some_and(|l| l.is_ws() && !l.is_ws_with_newline(f))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:square-brackets-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::LBracket, T::RBracket]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let tk = f.tok(t);
        let left = tk.kind == T::LBracket;
        let prev = prev_leaf_of_tok(f, t);
        let next = next_leaf_of_tok(f, t);
        let before = if owner_kind(f, t) == K::CollectionLiteral {
            !left && ws_no_newline(f, prev)
        } else {
            ws_no_newline(f, prev)
        };
        let after = left && ws_no_newline(f, next);
        let c = if left { '[' } else { ']' };
        if before && after {
            out.ktlint(tk.start, &format!("Unexpected spacing around '{c}'"));
        } else if before {
            out.ktlint(prev.unwrap().start(f), &format!("Unexpected spacing before '{c}'"));
        } else if after {
            out.ktlint(tk.start + 1, &format!("Unexpected spacing after '{c}'"));
        }
    }
}
