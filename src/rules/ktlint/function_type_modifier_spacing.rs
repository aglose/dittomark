//! `standard:function-type-modifier-spacing` (`FunctionTypeModifierSpacingRule`): one space between
//! a modifier list and the function type after it (`suspend () -> Unit`).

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
        crate::ktlint_meta!("standard:function-type-modifier-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::FunctionType]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(p) = tree.parent_of(n) else { return };
        // The function type is the next code sibling of a modifier list.
        let Some(list) = tree.children(p).take_while(|&c| c != n).last() else { return };
        if tree.k(list) != K::ModifierList {
            return;
        }
        let Some(first) = first_tok(f, n) else { return };
        if tree.tok_end[list as usize] != first {
            return;
        }
        let single = matches!(prev_leaf_of_tok(f, first), Some(l @ Leaf::Ws(..)) if l.text(f) == b" ");
        if !single {
            out.ktlint(f.tok(first).start, "Expected a single space between the modifier list and the function type");
            // ktlint emits it while visiting the modifier list.
            out.sig_visiting(list);
        }
    }
}
