//! androidx Compose runtime lint's `ComposableFlowOperatorDetector`.
//!
//! Source: https://github.com/androidx/androidx/blob/androidx-main/compose/runtime/runtime-lint/src/main/java/androidx/compose/runtime/lint/ComposableFlowOperatorDetector.kt
//! Issues:
//! - FlowOperatorInvokedInComposition: Flow operator functions should not be invoked within
//!   composition (kotlin-semantic)
//!
//! A call of an extension function that is not `@Composable`, whose declared receiver and result
//! types are `kotlinx.coroutines.flow.Flow` or subtypes, nullable or not, a type parameter by its
//! bounds (so not `T.apply {}`), in composition
//! (`composable::in_composition`).

use super::composable::{callee_is_composable, in_composition};
use super::composable_state_flow_value::inherits;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::{Sig, SigKind};

pub const IMPLEMENTED: bool = true;

pub static FLOW_OPERATOR_INVOKED_IN_COMPOSITION: RuleMeta = RuleMeta {
    id: "FlowOperatorInvokedInComposition",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FLOW_OPERATOR_INVOKED_IN_COMPOSITION];

pub static UNPORTED: &[(&str, &str)] = &[];

const FLOW: &str = "kotlinx.coroutines.flow.Flow";

#[derive(Default)]
pub struct Check;

/// Whether a declared type is a not-null `Flow` or subtype; `None`: not known.
/// Whether a declared type is `Flow` or a subtype, as the Analysis API's `isSubtypeOf(ClassId)`
/// answers: nullability aside, and a type parameter by its bounds.
fn is_flow(cx: &mut Typed, sig: &Sig, t: &Ty, depth: u8) -> Option<bool> {
    match t {
        Ty::Class { fq, .. } => inherits(cx, &fq.clone(), FLOW),
        Ty::Param { name, .. } => {
            if depth > 4 {
                return None;
            }
            let mut known = true;
            for (_, b) in sig.bounds.iter().filter(|(n, _)| **n == **name) {
                match is_flow(cx, sig, b, depth + 1) {
                    Some(true) => return Some(true),
                    Some(false) => {}
                    None => known = false,
                }
            }
            known.then_some(false)
        }
        Ty::Unknown => None,
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        // Without Flow on the classpath nothing is a Flow operator.
        if cx.sem.class(FLOW).is_none() {
            return;
        }
        let operator = cx.for_all_callees(call, |cx, c| {
            if c.sig.kind != SigKind::Fun {
                return Some(false);
            }
            let sig = c.sig.clone();
            let Some(recv) = &sig.recv else { return Some(false) };
            if !is_flow(cx, &sig, recv, 0)? || !is_flow(cx, &sig, &sig.ret, 0)? {
                return Some(false);
            }
            Some(!callee_is_composable(cx, c)?)
        });
        if operator != Some(true) || in_composition(cx, call) != Some(true) {
            return;
        }
        out.report(&FLOW_OPERATOR_INVOKED_IN_COMPOSITION, call, f.span(callee).0, "Flow operator functions should not be invoked within composition");
    }
}
