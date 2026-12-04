//! detekt `RangeUntilInsteadOfRangeTo` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/RangeUntilInsteadOfRangeTo.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RangeUntilInsteadOfRangeTo",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["UntilInsteadOfRangeTo"],
};

#[derive(Default)]
pub struct Rule;

/// `isMinusOneExpression`: a binary `… - 1` exactly; not parenthesized, the `1` written so.
fn is_minus_one(f: &KtFile, e: u32) -> bool {
    if f.tree.k(e) != K::Binary || f.op_kind(e) != T::Minus {
        return false;
    }
    let mut kids = f.tree.children(e);
    let (Some(_left), Some(_op), Some(right)) = (kids.next(), kids.next(), kids.next()) else { return false };
    // `KtConstantExpression` with the text `1`: only an integer literal has that text.
    f.tree.k(right) == K::IntConst && f.text(right) == b"1"
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Binary, K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if tree.k(n) == K::Binary {
            if f.op_kind(n) != T::Range {
                return;
            }
            if tree.last_child(n).map_or(false, |r| tree.k(r) != K::OperationRef && is_minus_one(f, r)) {
                out.node(f, n, "`..` call can be replaced with `..<`");
            }
        } else {
            if callee_name(f, n) != Some(b"rangeTo") {
                return;
            }
            // `valueArguments.singleOrNull()`: exactly one argument, trailing lambdas counted.
            let mut only = None;
            let mut count = 0;
            for c in tree.children(n) {
                match tree.k(c) {
                    K::ValueArgumentList => {
                        for a in tree.children(c) {
                            if tree.k(a) == K::ValueArgument {
                                count += 1;
                                only = Some(a);
                            }
                        }
                    }
                    K::LambdaArgument => count += 1,
                    _ => {}
                }
            }
            if count != 1 {
                return;
            }
            let Some(arg) = only else { return };
            if arg_expression(f, arg).map_or(false, |e| is_minus_one(f, e)) {
                out.node(f, n, "`rangeTo` call can be replaced with `..<`");
            }
        }
    }
}
