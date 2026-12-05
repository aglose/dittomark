//! `standard:multiline-if-else` (`MultiLineIfElseRule`): a branch of an `if` without braces where
//! the branch starts on a new line, or where the `if` spans lines (or is itself the `else` of
//! another `if`). An `else if` and the branch of a one-line `if … else if …` need none; nor does
//! an `else` whose expression is an `if` with `?:` or a call chained on it.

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
        crate::ktlint_meta!("standard:multiline-if-else")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Then, K::Else]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(first) = tree.first_child(n) else { return };
        let Some(start) = first_tok(f, n) else { return };
        // The child must start the branch: nothing of the branch's own comes before it.
        if tree.tok_start[first as usize] != start {
            return;
        }
        let fk = tree.k(first);
        if fk == K::Block {
            return;
        }
        if tree.k(n) == K::Else && matches!(fk, K::Binary | K::DotQualified) && tree.first_child(first).is_some_and(|c| tree.k(c) == K::If && tree.tok_start[c as usize] == start) {
            return;
        }
        let Some(prev) = prev_leaf_of_tok(f, start) else { return };
        if !prev.text(f).contains(&b'\n') {
            if fk == K::If {
                return;
            }
            let Some(parent) = tree.parent_of(n) else { return };
            let (s, e) = f.span(parent);
            if !text(f, s, e).contains(&b'\n') && tree.parent_of(parent).is_none_or(|g| tree.k(g) != K::Else) {
                return;
            }
        }
        out.ktlint(f.tok(start).start, "Missing { ... }");
    }
}
