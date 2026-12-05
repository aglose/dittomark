//! `standard:then-spacing` (`ThenSpacingRule`): the `then` branch of an `if` has white space before
//! it, and white space after it when anything follows it in the `if` (an `else`, a semicolon).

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
        crate::ktlint_meta!("standard:then-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Then]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let (Some(first), Some(last)) = (first_tok(f, n), last_tok(f, n)) else { return };
        // The sibling before it must be white space.
        if !matches!(prev_leaf_of_tok(f, first), Some(Leaf::Ws(..))) {
            out.ktlint(f.tok(first).start, "Expected a whitespace before 'then' block");
        }
        // If a sibling follows (an `else`, a `;`), it must be white space.
        let Some(parent) = tree.parent_of(n) else { return };
        let after = last + 1;
        if after < tree.tok_end[parent as usize] && !matches!(next_leaf_of_tok(f, last), Some(Leaf::Ws(..))) {
            out.ktlint(f.tok(last).end, "Expected a whitespace after 'then' block");
        }
    }
}
