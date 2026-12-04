//! detekt `UseLet` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseLet.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseLet",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// detekt's `isExpressionNull`: the branch is a constant, or a block of exactly one statement,
/// and that is `null` (in parentheses or not).
fn is_expression_null(f: &KtFile, branch: Option<u32>) -> bool {
    let tree = f.tree;
    let Some(e) = branch.and_then(|b| tree.first_child(b)) else { return false };
    let statement = match tree.k(e) {
        K::Block => {
            let mut statements = tree.children(e);
            match (statements.next(), statements.next()) {
                (Some(only), None) => only,
                _ => return false,
            }
        }
        K::Null | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst => e,
        _ => return false,
    };
    tree.k(deparenthesize(f, statement)) == K::Null
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The condition as written: a comparison in parentheses is not looked into.
        let Some(condition) = tree.child(n, K::Condition).and_then(|c| tree.first_child(c)) else { return };
        if tree.k(condition) != K::Binary {
            return;
        }
        let op = f.op_kind(condition);
        if op != T::EqEq && op != T::ExclEq {
            return;
        }
        // `left?.text == "null" || right?.text == "null"`.
        let mut operands = tree.children(condition).filter(|&c| tree.k(c) != K::OperationRef);
        let (left, right) = (operands.next(), operands.next());
        if left.map(|l| tree.k(l)) != Some(K::Null) && right.map(|r| tree.k(r)) != Some(K::Null) {
            return;
        }
        let branch = if op == T::EqEq { K::Then } else { K::Else };
        if is_expression_null(f, tree.child(n, branch)) {
            out.node(f, n, "Use `?.let {}` instead of if/else with a null block when checking for nullable values");
        }
    }
}
