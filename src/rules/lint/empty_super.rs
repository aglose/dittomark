//! lint's `EmptySuperDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/EmptySuperDetector.kt`.
//! Issues:
//! - EmptySuperCall: Calling an empty super method (kotlin-semantic)
//!
//! Reports when an overriding method calls `super.<name>(...)` resolving to a direct super method
//! that is itself annotated with `androidx.annotation.EmptySuper` (not inherited: if an
//! intermediate subclass overrides the method without `@EmptySuper`, calling `super` is valid).

use super::call_super::super_targets_class;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::Sig;
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

pub static EMPTY_SUPER_CALL: RuleMeta = RuleMeta {
    id: "EmptySuperCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EMPTY_SUPER_CALL];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const EMPTY_SUPER_FQ: &str = "androidx.annotation.EmptySuper";

#[derive(Default)]
pub struct Check;

fn sig_matches(a: &Sig, b: &Sig) -> bool {
    a.owner == b.owner && a.name == b.name && a.params.len() == b.params.len()
        && a.params.iter().zip(&b.params).all(|(p, q)| p.ty == q.ty)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn sem_node(&self, cx: &mut Typed, fun: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        if !is_override(f, fun) || f.has_modifier(fun, Soft::Abstract) || receiver_type(f, fun).is_some() {
            return;
        }
        let Some(body) = tree.parent_of(fun).filter(|&b| tree.k(b) == K::ClassBody) else { return };
        let Some(enclosing_class) = tree.parent_of(body) else { return };

        let Some(direct_supers) = cx.direct_overridden_of_fun(fun) else { return };
        let mut empty_supers: Vec<Arc<Sig>> = Vec::new();
        for sup in direct_supers {
            let Some(anns) = cx.own_method_anns(&sup) else { continue };
            if anns.iter().any(|a| &*a.fq == EMPTY_SUPER_FQ) {
                empty_supers.push(sup);
            }
        }
        if empty_supers.is_empty() {
            return;
        }

        for n in fun + 1..tree.end[fun as usize] {
            if tree.k(n) != K::Call {
                continue;
            }
            let Some(parent) = tree.parent_of(n).filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(n)) else {
                continue;
            };
            let Some(recv) = tree.first_child(parent).map(|r| deparenthesize(f, r)) else { continue };
            if tree.k(recv) != K::Super || !super_targets_class(f, recv, enclosing_class) {
                continue;
            }
            let Some(callee_node) = tree.first_child(n).filter(|&c| tree.k(c) == K::NameRef) else { continue };
            let Some(cands) = cx.super_callees(recv, n, enclosing_class) else { continue };
            if cands.len() != 1 {
                continue;
            }
            let resolved = &cands[0];
            if let Some(matched) = empty_supers.iter().find(|s| sig_matches(s, resolved)) {
                out.report(
                    &EMPTY_SUPER_CALL,
                    n,
                    f.span(callee_node).0,
                    format!("No need to call `super.{}`; the super method is defined to be empty", matched.name),
                );
            }
        }
    }
}
