//! lint's `WorkManagerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WorkManagerDetector.kt`.
//! Issues:
//! - EnqueueWork: WorkManager Enqueue (kotlin-semantic)
//!
//! Tracks `WorkContinuation`s returned by `WorkManager` / `WorkContinuation` `beginWith`,
//! `beginUniqueWork`, `then`, and `combine` intra-procedurally via `dataflow` to verify that
//! `enqueue()`, `enqueueSync()`, `enqueueUniquePeriodicWork()`, `then()`, or `combine()` is
//! reached (directly or via a list/variable passed to `combine`), unless the enclosing method
//! returns `androidx.work.WorkContinuation`.

use super::dataflow::{self, DataFlowHandler, FlowState, ResolvedRef, VarId};
use super::deprecated_since_api::qualified_call_offset;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static ENQUEUE_WORK: RuleMeta = RuleMeta {
    id: "EnqueueWork",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ENQUEUE_WORK];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CLASS_WORK_MANAGER: &str = "androidx.work.WorkManager";
const CLASS_WORK_CONTINUATION: &str = "androidx.work.WorkContinuation";

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&ENQUEUE_WORK) {
            return;
        }
        let f = cx.f;
        let Some(raw) = callee_name(f, call) else { return };
        if !matches!(unquote(raw), b"beginWith" | b"beginUniqueWork" | b"then" | b"combine") {
            return;
        }
        let is_wm_or_cont = cx.for_all_callees(call, |_, c| {
            Some(c.sig.member && matches!(c.sig.owner.as_ref(), CLASS_WORK_MANAGER | CLASS_WORK_CONTINUATION))
        });
        if is_wm_or_cont != Some(true) {
            return;
        }
        let Some(method) = dataflow::enclosing_method(f, call) else { return };
        if method_returns_work_continuation(cx, method) != Some(false) {
            return;
        }

        let mut extra_vars: Vec<VarId> = Vec::new();
        let mut final_enqueued = false;
        let mut final_uncertain = false;
        let mut final_failed_resolve = false;
        for _ in 0..8 {
            let mut handler = WorkManagerHandler::default();
            let state = dataflow::analyze_with_vars(cx, method, &[call], &extra_vars, &mut handler);
            if handler.enqueued {
                final_enqueued = true;
                break;
            }
            let mut grew = false;
            for v in handler.added_vars {
                if !extra_vars.contains(&v) {
                    extra_vars.push(v);
                    grew = true;
                }
            }
            final_uncertain = state.uncertain;
            final_failed_resolve = state.failed_resolve;
            if !grew {
                break;
            }
        }
        if final_enqueued || final_uncertain {
            return;
        }
        if final_failed_resolve && any_enqueue_call_in(f, method) {
            return;
        }

        let id = assigned_local_name(f, call)
            .map(|nm| format!("`{}` ", String::from_utf8_lossy(unquote(nm))))
            .unwrap_or_default();
        let msg = format!("WorkContinuation {id}not enqueued: did you forget to call `enqueue()`?");
        out.report(&ENQUEUE_WORK, call, qualified_call_offset(f, call), msg);
    }
}

fn unquote(b: &[u8]) -> &[u8] {
    if b.len() >= 2 && b[0] == b'`' && b[b.len() - 1] == b'`' {
        &b[1..b.len() - 1]
    } else {
        b
    }
}

fn is_enqueue_name(name: &[u8]) -> bool {
    matches!(name, b"enqueue" | b"enqueueSync" | b"enqueueUniquePeriodicWork" | b"then" | b"combine")
}

fn any_enqueue_call_in(f: &KtFile, scope: u32) -> bool {
    let tree = f.tree;
    for n in tree.descendants(scope) {
        if tree.k(n) == K::Call && callee_name(f, n).map(unquote).is_some_and(is_enqueue_name) {
            return true;
        }
    }
    false
}

/// Whether `method` has return type `androidx.work.WorkContinuation`. Returns `None` if the
/// return type cannot be determined (unknown is silent).
fn method_returns_work_continuation(cx: &mut Typed, method: u32) -> Option<bool> {
    let f = cx.f;
    let tree = f.tree;
    match tree.k(method) {
        K::Fun => {
            if let Some(tr) = declared_type(f, method) {
                let ty = cx.sem.type_of_ref(tr);
                if matches!(ty, Ty::Unknown) {
                    return None;
                }
                return Some(ty::fq_of(&ty) == Some(CLASS_WORK_CONTINUATION));
            }
            if tree.child(method, K::Block).is_some() {
                // Block-bodied function without explicit return type returns Unit.
                return Some(false);
            }
            if let Some(expr) = initializer(f, method) {
                let ty = cx.sem.type_of(expr);
                if matches!(ty, Ty::Unknown) {
                    return None;
                }
                return Some(ty::fq_of(&ty) == Some(CLASS_WORK_CONTINUATION));
            }
            Some(false)
        }
        K::PropertyAccessor => {
            let is_getter = f.text(method).starts_with(b"get");
            if !is_getter {
                return Some(false);
            }
            if let Some(prop) = tree.parent_of(method).filter(|&p| tree.k(p) == K::Property) {
                if let Some(tr) = declared_type(f, prop) {
                    let ty = cx.sem.type_of_ref(tr);
                    if matches!(ty, Ty::Unknown) {
                        return None;
                    }
                    return Some(ty::fq_of(&ty) == Some(CLASS_WORK_CONTINUATION));
                }
            }
            if let Some(expr) = initializer(f, method) {
                let ty = cx.sem.type_of(expr);
                if matches!(ty, Ty::Unknown) {
                    return None;
                }
                return Some(ty::fq_of(&ty) == Some(CLASS_WORK_CONTINUATION));
            }
            Some(false)
        }
        // `init` blocks and secondary constructors never return `WorkContinuation`.
        _ => Some(false),
    }
}

/// Matches `WorkManagerDetector`'s message variable lookup:
/// `(node.uastParent?.skipParenthesizedExprUp()?.uastParent?.skipParenthesizedExprUp() as? ULocalVariable)?.name`.
fn assigned_local_name<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    let p1 = skip_parens_up(f, tree.parent_of(call)?)?;
    // For qualified calls (`wm.beginWith(...)`), `p1` is the `DotQualified`/`SafeQualified`,
    // and its parent (skipping parens) is the local `K::Property` (`val c = wm.beginWith(...)`).
    if !matches!(tree.k(p1), K::DotQualified | K::SafeQualified) || tree.last_child(p1) != Some(call) {
        return None;
    }
    let p2 = skip_parens_up(f, tree.parent_of(p1)?)?;
    if tree.k(p2) != K::Property || !is_local_property(f, p2) {
        return None;
    }
    // Make sure `p1` is the property's initializer (not e.g. a delegate or annotation).
    let init = initializer(f, p2)?;
    if deparenthesize(f, init) != p1 {
        return None;
    }
    f.name(p2)
}

fn skip_parens_up(f: &KtFile, mut n: u32) -> Option<u32> {
    while f.tree.k(n) == K::Parenthesized {
        n = f.tree.parent_of(n)?;
    }
    Some(n)
}

fn is_local_property(f: &KtFile, prop: u32) -> bool {
    let Some(p) = f.tree.parent_of(prop) else { return false };
    !matches!(f.tree.k(p), K::File | K::ClassBody)
}

#[derive(Default)]
struct WorkManagerHandler {
    enqueued: bool,
    added_vars: Vec<VarId>,
}

impl DataFlowHandler for WorkManagerHandler {
    fn stop(&self) -> bool {
        self.enqueued
    }

    fn receiver(&mut self, cx: &mut Typed, call: u32) {
        if callee_name(cx.f, call).map(unquote).is_some_and(is_enqueue_name) {
            self.enqueued = true;
        }
    }

    fn argument(&mut self, cx: &mut Typed, call: u32, _arg: u32) {
        let f = cx.f;
        let tree = f.tree;
        if callee_name(f, call).map(unquote) == Some(b"combine") {
            self.enqueued = true;
            return;
        }
        // Track collections/lists into which the continuation is added or wrapped:
        // - `list.add(c)` -> track local `list`
        // - `val xs = Collections.singletonList(c)` -> track local `xs`
        // - `val xs = listOf(c)` -> track local `xs`
        let Some(parent) = tree.parent_of(call).and_then(|p| skip_parens_up(f, p)) else { return };
        if matches!(tree.k(parent), K::DotQualified | K::SafeQualified) && tree.last_child(parent) == Some(call) {
            if let Some(recv) = tree.first_child(parent).filter(|&r| r != call) {
                let recv = deparenthesize(f, recv);
                if matches!(tree.k(recv), K::NameRef | K::This) {
                    if let ResolvedRef::Local(v) = dataflow::resolve_ref(cx, recv) {
                        self.added_vars.push(v);
                        return;
                    }
                }
            }
            if let Some(gp) = tree.parent_of(parent).and_then(|p| skip_parens_up(f, p)) {
                if tree.k(gp) == K::Property && is_local_property(f, gp) {
                    self.added_vars.push(VarId::Node(gp));
                }
            }
        } else if tree.k(parent) == K::Property && is_local_property(f, parent) {
            self.added_vars.push(VarId::Node(parent));
        }
    }

    fn returns_self(&mut self, cx: &mut Typed, call: u32, state: &mut FlowState) -> bool {
        if callee_name(cx.f, call).map(unquote) == Some(b"synchronous") {
            return true;
        }
        dataflow::default_returns_self(cx, call, self.ignore_copies(), state)
    }
}
