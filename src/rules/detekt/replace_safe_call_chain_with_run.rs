//! detekt `ReplaceSafeCallChainWithRun` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/ReplaceSafeCallChainWithRun.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ReplaceSafeCallChainWithRun",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

/// Whether the selector of `safe_q` (`recv?.sel`) is known to have a non-nullable signature return type.
/// `None` means nullable or unknown (stop the chain conservatively).
fn selector_return_is_not_null(cx: &mut Sem, safe_q: u32) -> Option<bool> {
    let f = cx.f;
    let (recv, sel) = qualified_parts(f, safe_q)?;
    match f.tree.k(sel) {
        K::Call => {
            let cands = cx.call_cands(sel).ok()?;
            if cands.is_empty() {
                return None;
            }
            let mut any = false;
            for c in &cands {
                let ret = ty::subst(&c.sig.ret, &c.env);
                match ret {
                    Ty::Class { null: Null::NotNull, .. } => any = true,
                    Ty::Class { null: Null::Nullable | Null::Platform, .. } => return Some(false),
                    _ => return None,
                }
            }
            any.then_some(true)
        }
        K::NameRef => {
            let recv_ty = cx.flow_type(recv).ty;
            if !matches!(recv_ty, Ty::Class { .. }) {
                return None;
            }
            let recv_nn = ty::with_null(recv_ty, Null::NotNull);
            let name = std::str::from_utf8(unquote(f.text(sel))).ok()?;
            let (mems, complete) = cx.members(&recv_nn, name);
            let props: Vec<_> = mems.iter().filter(|m| m.sig.kind == SigKind::Prop).collect();
            if props.is_empty() {
                if !complete {
                    return None;
                }
                match cx.resolve_value(sel, unquote(f.text(sel))) {
                    Val::Top(sigs) if !sigs.is_empty() => {
                        for s in sigs {
                            match s.ret {
                                Ty::Class { null: Null::NotNull, .. } => {}
                                Ty::Class { null: Null::Nullable | Null::Platform, .. } => return Some(false),
                                _ => return None,
                            }
                        }
                        return Some(true);
                    }
                    _ => return None,
                }
            }
            for m in props {
                let ret = ty::subst(&m.sig.ret, &m.env);
                match ret {
                    Ty::Class { null: Null::NotNull, .. } => {}
                    Ty::Class { null: Null::Nullable | Null::Platform, .. } => return Some(false),
                    _ => return None,
                }
            }
            Some(true)
        }
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::SafeQualified]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::SafeQualified) {
            return;
        }
        let mut counter = 0u32;
        let mut recv = f.tree.first_child(n);
        while let Some(r) = recv {
            if f.tree.k(r) != K::SafeQualified {
                break;
            }
            if selector_return_is_not_null(cx, r) != Some(true) {
                break;
            }
            counter += 1;
            recv = f.tree.first_child(r);
        }
        if counter >= 1 {
            out.node(f, n, "Chains of safe calls on non-nullable types can be surrounded with `run {}`.");
        }
    }
}
