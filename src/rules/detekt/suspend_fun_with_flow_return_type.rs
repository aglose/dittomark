//! detekt `SuspendFunWithFlowReturnType` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/SuspendFunWithFlowReturnType.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every named function that has the `suspend` modifier
//! and asks the compiler whether its return type, declared or inferred, is a subtype of
//! `kotlinx.coroutines.flow.Flow` (`isSubtypeOf(ClassId)` does not look at nullability: a nullable
//! `Flow<T>?` is one too). The finding is the `suspend` modifier.
//!
//! The rule does not go into a function it visits (`visitNamedFunction` does not call `super`),
//! so a function declared inside another function's body is never looked at.
//!
//! The resolver answers for a declared type, and for an expression body when it can infer that
//! expression; a type it cannot tell is no finding.

use crate::rules::prelude::*;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SuspendFunWithFlowReturnType",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const FLOW: &str = "kotlinx.coroutines.flow.Flow";

/// The first token of a modifier list that is the given modifier keyword (not one inside an
/// annotation's arguments).
fn modifier_token(f: &KtFile, list: u32, m: Soft) -> Option<u32> {
    let tree = f.tree;
    let mut t = tree.tok_start[list as usize];
    let end = tree.tok_end[list as usize];
    let mut kids = tree.children(list);
    let mut next_kid = kids.next();
    while t < end {
        if let Some(kid) = next_kid {
            if t >= tree.tok_start[kid as usize] {
                t = tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        if f.tok(t).soft() == m {
            return Some(t);
        }
        t += 1;
    }
    None
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.name(n).is_none() {
            return;
        }
        let Some(list) = f.tree.child(n, K::ModifierList) else { return };
        let Some(suspend) = modifier_token(f, list, Soft::Suspend) else { return };
        // Nothing inside a function that is itself a function is visited.
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            if f.tree.k(a) == K::Fun && f.name(a).is_some() {
                return;
            }
            p = f.tree.parent_of(a);
        }
        let t = match return_type(f, n) {
            Some(r) => cx.type_of_ref(r),
            None => match body_expression(f, n) {
                Some(e) => cx.type_of(e),
                None => return,
            },
        };
        if !matches!(t, Ty::Class { .. }) {
            return;
        }
        if matches!(cx.as_super(&ty::with_null(t, Null::NotNull), FLOW), Ok(Some(_))) {
            out.tok(f, n, suspend, "`suspend` function returns Coroutines Flow.");
        }
    }
}
