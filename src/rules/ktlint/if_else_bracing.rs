//! `standard:if-else-bracing` (`IfElseBracingRule`, ktlint_official only): when one branch of an
//! `if … else` has braces (or the `if` this one is the `else` of has), every branch must. Whether
//! a branch has braces is decided as ktlint does: a block, or an `if` with a branch that has
//! braces, or else whatever its first child has, all the way down.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const MSG: &str = "All branches of the if statement should be wrapped between braces if at least one branch is wrapped between braces";

/// `hasBracing`: a block; an `if` with a braced branch; else what the first child has. The first
/// child in the compiler's tree is a leaf (no braces) unless a child node starts at the node's
/// first token.
pub fn has_bracing(f: &KtFile, n: Option<u32>) -> bool {
    let Some(n) = n else { return false };
    let tree = f.tree;
    match tree.k(n) {
        K::Block => true,
        K::If => has_bracing(f, tree.child(n, K::Then)) || has_bracing(f, tree.child(n, K::Else)),
        _ => {
            let Some(start) = first_tok(f, n) else { return false };
            let first = tree.first_child(n).filter(|&c| tree.tok_start[c as usize] == start && !is_empty(f, c));
            has_bracing(f, first)
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:if-else-bracing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(then) = tree.child(n, K::Then) else { return };
        let Some(els) = tree.child(n, K::Else) else { return };
        let (Some(then_start), Some(else_start)) = (first_tok(f, then), first_tok(f, els)) else { return };
        let parent_bracing = tree.parent_of(n).filter(|&p| tree.k(p) == K::Else).and_then(|p| tree.parent_of(p)).is_some_and(|g| has_bracing(f, Some(g)));
        let then_b = has_bracing(f, Some(then));
        let else_b = has_bracing(f, Some(els));
        if !(parent_bracing || then_b || else_b) {
            return;
        }
        if !then_b {
            out.ktlint(f.tok(then_start).start, MSG);
        }
        if !else_b {
            let first = tree.first_child(els).filter(|&c| tree.tok_start[c as usize] == else_start);
            if first.is_none_or(|c| tree.k(c) != K::If) {
                out.ktlint(f.tok(else_start).start, MSG);
            }
        }
    }
}
