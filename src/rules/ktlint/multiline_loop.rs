//! `standard:multiline-loop` (`MultilineLoopRule`): the body of a `for`, `while` or `do` loop
//! without braces when the loop spans lines.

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
        crate::ktlint_meta!("standard:multiline-loop")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Body]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(first) = tree.first_child(n) else { return };
        let Some(start) = first_tok(f, n) else { return };
        if tree.tok_start[first as usize] != start || tree.k(first) == K::Block {
            return;
        }
        let Some(lp) = tree.parent_of(n) else { return };
        let (s, e) = f.span(lp);
        if text(f, s, e).contains(&b'\n') {
            out.ktlint(f.tok(start).start, "Missing { ... }");
        }
    }
}
