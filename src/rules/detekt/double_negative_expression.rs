//! detekt `DoubleNegativeExpression` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/DoubleNegativeExpression.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DoubleNegativeExpression",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_boolean_not_call(cx: &mut Sem, call: u32) -> bool {
    let f = cx.f;
    if f.tree.k(call) != K::Call || callee_name(f, call) != Some(b"not") {
        return false;
    }
    if value_args(f, call).next().is_some() || f.tree.child(call, K::LambdaArgument).is_some() {
        return false;
    }
    match cx.call_cands(call) {
        Ok(cands) => !cands.is_empty() && cands.iter().all(|c| c.sig.kind == SigKind::Fun && c.sig.member && c.sig.recv.is_none() && &*c.sig.owner == "kotlin.Boolean" && &*c.sig.name == "not"),
        Err(_) => false,
    }
}

fn is_double_negative(cx: &mut Sem, start: u32) -> bool {
    let f = cx.f;
    let mut cur = Some(start);
    let mut count = 0u32;
    while count < 2 {
        let Some(expr) = cur else { break };
        match f.tree.k(expr) {
            K::Prefix if f.op_kind(expr) == T::Excl => {
                count += 1;
                cur = f.tree.children(expr).find(|&c| f.tree.k(c) != K::OperationRef);
            }
            K::DotQualified | K::SafeQualified => {
                let Some((recv, sel)) = qualified_parts(f, expr) else { break };
                if is_boolean_not_call(cx, sel) {
                    count += 1;
                    cur = Some(recv);
                } else {
                    break;
                }
            }
            K::Call => {
                if is_boolean_not_call(cx, expr) {
                    count += 1;
                    cur = None;
                } else {
                    break;
                }
            }
            _ => break,
        }
    }
    count == 2
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Prefix, K::DotQualified, K::SafeQualified]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.parent_of(n).is_some_and(|p| matches!(f.tree.k(p), K::Prefix | K::DotQualified | K::SafeQualified)) {
            return;
        }
        if is_double_negative(cx, n) {
            out.node(f, n, "Expression with two or more calls of operator `not` could be simplified.");
        }
    }
}
