//! detekt `EqualsAlwaysReturnsTrueOrFalse` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/EqualsAlwaysReturnsTrueOrFalse.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EqualsAlwaysReturnsTrueOrFalse",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

use super::equals_with_hash_code_exist::is_equals_function;

#[derive(Default)]
pub struct Rule;

/// The expression a `return` returns (`KtReturnExpression.returnedExpression`).
fn returned_expression(f: &KtFile, ret: u32) -> Option<u32> {
    f.tree.children(ret).find(|&c| f.tree.k(c) != K::LabelQualifier)
}

/// detekt's `isSingleReturnWithBooleanConstant`. The returns directly in the body (or directly
/// under an annotation in it) are the "valid" ones; the first of them must return `true` or
/// `false`, and then either there are no other returns, or every return anywhere in the body
/// (lambdas and local functions included) returns the same text.
fn is_single_return_with_boolean_constant(f: &KtFile, body: u32) -> bool {
    let tree = f.tree;
    let (mut first_direct, mut direct, mut all) = (None, 0u32, 0u32);
    // `collectDescendantsOfType` starts at the element itself: a body that is a `return` counts.
    for d in body..tree.end[body as usize] {
        if tree.k(d) != K::Return {
            continue;
        }
        all += 1;
        let Some(p) = tree.parent_of(d) else { continue };
        if p == body || (tree.k(p) == K::Annotated && tree.parent_of(p) == Some(body)) {
            direct += 1;
            first_direct = first_direct.or(Some(d));
        }
    }
    let Some(constant) = first_direct.and_then(|r| returned_expression(f, r)).filter(|&e| tree.k(e) == K::BoolConst) else { return false };
    if all == direct {
        return true;
    }
    let text = f.text(constant);
    (body..tree.end[body as usize]).filter(|&d| tree.k(d) == K::Return).all(|d| returned_expression(f, d).map(|e| f.text(e)) == Some(text))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_equals_function(f, n) {
            return;
        }
        let Some(body) = body_expression(f, n) else { return };
        let constant = match f.tree.k(body) {
            K::BoolConst => true,
            // The other `KtConstantExpression`s.
            K::IntConst | K::FloatConst | K::CharConst | K::Null => false,
            _ => is_single_return_with_boolean_constant(f, body),
        };
        // detekt's visitor does not descend into a function: one declared inside another (in a
        // local class or an object literal, say) is never looked at.
        if constant && f.tree.ancestor(n, &[K::Fun]).is_none() {
            out.name(f, n, "This equals function always returns the same result regardless of the input parameters.");
        }
    }
}
