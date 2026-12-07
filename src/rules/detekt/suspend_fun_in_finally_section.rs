//! detekt `SuspendFunInFinallySection` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/SuspendFunInFinallySection.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::stub::flag;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SuspendFunInFinallySection",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Suspend functions should not be called from a 'finally' section without using 'NonCancellable' context as they won't execute if parent coroutine scope is cancelled.";

fn is_suspend_call(cx: &mut Sem, call: u32) -> bool {
    let Ok(cands) = cx.call_cands(call) else { return false };
    !cands.is_empty() && cands.iter().all(|c| c.sig.kind == SigKind::Fun && c.sig.flags & flag::SUSPEND != 0)
}

enum WithContextState {
    Found(u32),
    NotFound,
    Unknown,
}

fn find_with_context(cx: &mut Sem, call: u32, finally_sec: u32) -> WithContextState {
    let f = cx.f;
    let mut cur = Some(call);
    while let Some(c) = cur {
        if c == finally_sec {
            break;
        }
        if f.tree.k(c) == K::Call {
            match cx.call_cands(c) {
                Ok(cands) if !cands.is_empty() => {
                    let all_wc = cands.iter().all(|cand| cand.sig.kind == SigKind::Fun && !cand.sig.member && &*cand.sig.owner == "kotlinx.coroutines" && &*cand.sig.name == "withContext");
                    if all_wc {
                        return WithContextState::Found(c);
                    }
                    let any_wc = cands.iter().any(|cand| &*cand.sig.name == "withContext");
                    if any_wc {
                        return WithContextState::Unknown;
                    }
                }
                _ => {
                    if callee_name(f, c) == Some(b"withContext") {
                        return WithContextState::Unknown;
                    }
                }
            }
        }
        cur = f.tree.parent_of(c);
    }
    WithContextState::NotFound
}

fn plus_result_fq(cx: &mut Sem, bin: u32) -> Option<String> {
    let f = cx.f;
    if f.tree.k(bin) != K::Binary || f.op_kind(bin) != T::Plus {
        return None;
    }
    let mut kids = f.tree.children(bin).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (Some(l), Some(r), None) = (kids.next(), kids.next(), kids.next()) else { return None };
    let lt = cx.flow_type(l).ty;
    let rt = cx.flow_type(r).ty;
    if !matches!(lt, Ty::Class { .. }) || !matches!(rt, Ty::Class { .. }) {
        return None;
    }
    let lt_nn = ty::with_null(lt, Null::NotNull);
    let rt_nn = ty::with_null(rt, Null::NotNull);
    let (mems, complete) = cx.members(&lt_nn, "plus");
    if !complete {
        return None;
    }
    let cands: Vec<_> = mems
        .iter()
        .filter(|m| m.sig.kind == SigKind::Fun && m.sig.flags & flag::OPERATOR != 0 && m.sig.params.len() == 1)
        .filter(|m| {
            let pty = ty::subst(&m.sig.params[0].ty, &m.env);
            match pty {
                Ty::Class { fq, .. } => matches!(cx.as_super(&rt_nn, &fq), Ok(Some(_))),
                _ => false,
            }
        })
        .collect();
    if cands.is_empty() {
        return None;
    }
    let first_fq = ty::fq_of(&ty::subst(&cands[0].sig.ret, &cands[0].env))?.to_string();
    cands.iter().all(|m| ty::fq_of(&ty::subst(&m.sig.ret, &m.env)) == Some(first_fq.as_str())).then_some(first_fq)
}

fn is_non_cancellable_arg(cx: &mut Sem, wc_call: u32) -> Option<bool> {
    let f = cx.f;
    let first_arg = value_args(f, wc_call).next()?;
    let expr = arg_expression(f, first_arg)?;
    match cx.flow_type(expr).ty {
        Ty::Class { fq, .. } => Some(&*fq == "kotlinx.coroutines.NonCancellable"),
        Ty::Unknown => plus_result_fq(cx, expr).map(|fq| fq == "kotlinx.coroutines.NonCancellable"),
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Finally]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        for d in f.tree.descendants(n) {
            if f.tree.k(d) != K::Call {
                continue;
            }
            if !is_suspend_call(cx, d) {
                continue;
            }
            let report = match find_with_context(cx, d, n) {
                WithContextState::NotFound => true,
                WithContextState::Found(wc) => is_non_cancellable_arg(cx, wc) == Some(false),
                WithContextState::Unknown => false,
            };
            if report {
                if let Some(callee) = f.tree.first_child(d) {
                    out.node(f, callee, MESSAGE);
                }
            }
        }
    }
}
