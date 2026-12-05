//! `standard:range-spacing` (`SpacingAroundRangeOperatorRule`): no white space around `..` and
//! `..<`.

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
        crate::ktlint_meta!("standard:range-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Range, T::RangeUntil]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let tk = f.tok(t);
        let op = if tk.kind == T::Range { ".." } else { "..<" };
        let prev = prev_leaf_of_tok(f, t).filter(|l| l.is_ws());
        let next = next_leaf_of_tok(f, t).filter(|l| l.is_ws());
        match (prev, next) {
            (Some(_), Some(_)) => out.ktlint(tk.start, format!("Unexpected spacing around \"{op}\"")),
            (Some(p), None) => out.ktlint(p.start(f), format!("Unexpected spacing before \"{op}\"")),
            (None, Some(n)) => out.ktlint(n.start(f), format!("Unexpected spacing after \"{op}\"")),
            (None, None) => {}
        }
    }
}
