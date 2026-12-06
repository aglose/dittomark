//! detekt `UnreachableCatchBlock` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnreachableCatchBlock.kt
//! Default options: {}
//!
//! A rule of the second pass. A `catch` whose parameter's type is a subtype of (or the same as)
//! the type of an earlier `catch` of the same `try`: "This catch block is unreachable.", at the
//! `catch`. Where either type is not known, nothing is reported.

use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnreachableCatchBlock",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// The class a `catch` catches, where it is known.
fn caught(cx: &mut Sem, catch: u32) -> Option<Ty> {
    let f = cx.f;
    let param = f.tree.child(catch, K::ValueParameterList).and_then(|l| f.tree.child(l, K::ValueParameter))?;
    let tr = f.tree.child(param, K::TypeReference)?;
    match cx.type_of_ref(tr) {
        t @ Ty::Class { .. } => Some(ty::erase_params(&t)),
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Try]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let catches: Vec<u32> = f.tree.children(n).filter(|&c| f.tree.k(c) == K::Catch).collect();
        if catches.len() < 2 {
            return;
        }
        let types: Vec<Option<Ty>> = catches.iter().map(|&c| caught(cx, c)).collect();
        for (i, &c) in catches.iter().enumerate().skip(1) {
            let Some(t) = &types[i] else { continue };
            let unreachable = types[..i].iter().flatten().any(|prev| {
                let Ty::Class { fq, .. } = prev else { return false };
                matches!(cx.as_super(t, fq), Ok(Some(_)))
            });
            if unreachable {
                out.node(f, c, "This catch block is unreachable.");
            }
        }
    }
}
