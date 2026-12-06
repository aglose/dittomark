//! androidx Compose runtime lint's `ComposableStateFlowValueDetector`.
//!
//! Source: https://github.com/androidx/androidx/blob/androidx-main/compose/runtime/runtime-lint/src/main/java/androidx/compose/runtime/lint/ComposableStateFlowValueDetector.kt
//! Issues:
//! - StateFlowValueCalledInComposition: StateFlow.value should not be called within composition
//!   (kotlin-semantic)
//!
//! A reference `value` that resolves to the property of a class inheriting from
//! `kotlinx.coroutines.flow.StateFlow`, in composition (`composable::in_composition`). As in lint,
//! a `value` a project class declares as a primary constructor's parameter resolves to the
//! parameter, which does not count.

use super::composable::in_composition;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::stub::flag;
use crate::sem::ty::{self, Ty};
use crate::sem::infer::Val;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static STATE_FLOW_VALUE_CALLED_IN_COMPOSITION: RuleMeta = RuleMeta {
    id: "StateFlowValueCalledInComposition",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&STATE_FLOW_VALUE_CALLED_IN_COMPOSITION];

pub static UNPORTED: &[(&str, &str)] = &[];

const STATE_FLOW: &str = "kotlinx.coroutines.flow.StateFlow";

#[derive(Default)]
pub struct Check;

/// Whether the class `fq` is `StateFlow` or inherits from it; `None`: not known.
pub(crate) fn inherits(cx: &mut Typed, fq: &str, base: &str) -> Option<bool> {
    let lin = cx.sem.lin(fq);
    if lin.items.iter().any(|t| ty::is_class(t, base)) {
        return Some(true);
    }
    lin.complete.then_some(false)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        if f.text(n) != b"value" {
            return;
        }
        let Some(parent) = tree.parent_of(n) else { return };
        // The property `value` refers to: on an explicit receiver, or an implicit one.
        let mem = match tree.k(parent) {
            K::DotQualified | K::SafeQualified if tree.last_child(parent) == Some(n) => {
                let Some(recv) = tree.first_child(parent).filter(|&r| r != n) else { return };
                if !matches!(cx.sem.qualifier(recv), crate::sem::infer::Qual::Value) {
                    return;
                }
                let t = cx.sem.type_of(recv);
                if !matches!(t, Ty::Class { .. }) {
                    return;
                }
                let (mems, complete) = cx.sem.members(&t, "value");
                if !complete {
                    return;
                }
                let Some(m) = mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none() && m.sig.flags & flag::STATIC == 0) else { return };
                m
            }
            K::DotQualified | K::SafeQualified | K::Call | K::CallableRef | K::ValueArgumentName => return,
            _ => match cx.sem.resolve_value(n, b"value") {
                Val::Member(m) if m.sig.kind == SigKind::Prop => m,
                _ => return,
            },
        };
        let sig = &mem.sig;
        if let Some(id) = sig.decl {
            // In the project: a property in a class body (a constructor's parameter resolves to
            // the parameter, which lint does not take for StateFlow's).
            if cx.sem.w.decl(id).flags & flag::CTOR_PROP != 0 || !sig.member {
                return;
            }
        }
        if !sig.member || inherits(cx, &sig.owner.clone(), STATE_FLOW) != Some(true) {
            return;
        }
        if in_composition(cx, n) != Some(true) {
            return;
        }
        out.report(&STATE_FLOW_VALUE_CALLED_IN_COMPOSITION, n, f.span(n).0, "StateFlow.value should not be called within composition");
    }
}
