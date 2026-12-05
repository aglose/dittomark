//! `standard:mixed-condition-operators` (`MixedConditionOperatorsRule`): a `&&` or `||` whose
//! enclosing chain of binary expressions (not broken by parentheses or any other node) holds the
//! other operator too. The finding is at the start of the outermost binary expression.

use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `findOperationElementTypeOrNull`: `&&` or `||` as the operator of a binary expression.
fn logical_op(f: &KtFile, n: u32) -> Option<T> {
    let k = f.op_kind(n);
    matches!(k, T::AndAnd | T::OrOr).then_some(k)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:mixed-condition-operators")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(op) = logical_op(f, n) else { return };
        // Some enclosing binary expression, reached through binary expressions only, uses the
        // other operator (one that is not logical at all does not count).
        let mut p = tree.parent_of(n);
        let mut mixed = false;
        let mut top = None;
        while let Some(q) = p.filter(|&q| tree.k(q) == K::Binary) {
            if logical_op(f, q).is_some_and(|o| o != op) {
                mixed = true;
            }
            top = Some(q);
            p = tree.parent_of(q);
        }
        if mixed {
            if let Some(t) = top {
                out.ktlint(f.span(t).0, "A condition with mixed usage of '&&' and '||' is hard to read. Use parenthesis to clarify the (sub)condition.");
            }
        }
    }
}
