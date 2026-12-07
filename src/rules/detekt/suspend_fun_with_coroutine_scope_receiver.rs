//! detekt `SuspendFunWithCoroutineScopeReceiver` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/SuspendFunWithCoroutineScopeReceiver.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SuspendFunWithCoroutineScopeReceiver",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["SuspendFunctionOnCoroutineScope"],
};

#[derive(Default)]
pub struct Rule;

const COROUTINE_SCOPE: &str = "kotlinx.coroutines.CoroutineScope";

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
        // `visitNamedFunction` does not call `super`, so nested named functions are not visited.
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            if f.tree.k(a) == K::Fun && f.name(a).is_some() {
                return;
            }
            p = f.tree.parent_of(a);
        }
        let Some(list) = f.tree.child(n, K::ModifierList) else { return };
        let Some(suspend) = modifier_token(f, list, Soft::Suspend) else { return };
        let Some(recv) = receiver_type(f, n) else { return };
        let t = cx.type_of_ref(recv);
        if !matches!(t, Ty::Class { .. }) {
            return;
        }
        if matches!(cx.as_super(&ty::with_null(t, Null::NotNull), COROUTINE_SCOPE), Ok(Some(_))) {
            out.tok(f, n, suspend, "`suspend` function uses CoroutineScope as receiver.");
        }
    }
}
