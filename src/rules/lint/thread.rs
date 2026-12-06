//! lint's `ThreadDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ThreadDetector.kt`.
//! Issues:
//! - WrongThread: Wrong Thread (kotlin-semantic)
//!
//! A check of the second pass (`types`): calls from a function/class annotated with a thread
//! constraint (`@UiThread`, `@MainThread`, `@WorkerThread`, `@BinderThread`) to a callee whose
//! thread constraint is incompatible. `@AnyThread` is compatible with every thread, and
//! `@UiThread` / `@MainThread` are mutually compatible. Calls inside lambdas, object literals,
//! or unannotated callers stay silent.

use super::types::{Callee, Typed};
use crate::rules::prelude::*;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static WRONG_THREAD: RuleMeta = RuleMeta {
    id: "WrongThread",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_THREAD];

pub static UNPORTED: &[(&str, &str)] = &[];

const UI_THREAD: &str = "androidx.annotation.UiThread";
const MAIN_THREAD: &str = "androidx.annotation.MainThread";
const WORKER_THREAD: &str = "androidx.annotation.WorkerThread";
const BINDER_THREAD: &str = "androidx.annotation.BinderThread";
const ANY_THREAD: &str = "androidx.annotation.AnyThread";

const ANNOTATIONS: &[&str] = &[UI_THREAD, MAIN_THREAD, WORKER_THREAD, BINDER_THREAD, ANY_THREAD];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Thread {
    Ui,
    Main,
    Worker,
    Binder,
    Any,
}

impl Thread {
    fn from_fq(fq: &str) -> Option<Thread> {
        match fq {
            UI_THREAD => Some(Thread::Ui),
            MAIN_THREAD => Some(Thread::Main),
            WORKER_THREAD => Some(Thread::Worker),
            BINDER_THREAD => Some(Thread::Binder),
            ANY_THREAD => Some(Thread::Any),
            _ => None,
        }
    }

    fn from_simple(name: &str) -> Option<Thread> {
        match name.rsplit('.').next().unwrap_or(name) {
            "UiThread" => Some(Thread::Ui),
            "MainThread" => Some(Thread::Main),
            "WorkerThread" => Some(Thread::Worker),
            "BinderThread" => Some(Thread::Binder),
            "AnyThread" => Some(Thread::Any),
            _ => None,
        }
    }

    fn describe(self) -> &'static str {
        match self {
            Thread::Ui => "UI",
            Thread::Main => "main",
            Thread::Worker => "worker",
            Thread::Binder => "binder",
            Thread::Any => "any",
        }
    }

    fn compatible(self, other: Thread) -> bool {
        self == other
            || self == Thread::Any
            || other == Thread::Any
            || matches!((self, other), (Thread::Ui, Thread::Main) | (Thread::Main, Thread::Ui))
    }
}

#[derive(Default)]
pub struct Check;

/// Find the thread annotation(s) on the nearest enclosing function or class around `node`.
/// Returns `None` if inside a lambda or object literal (whose thread may differ) or if no
/// enclosing declaration carries a thread annotation.
fn caller_threads(f: &KtFile, node: u32) -> Option<Vec<Thread>> {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            // Lambdas and anonymous objects can execute on a different thread -> stay silent.
            K::Lambda | K::FunctionLiteral | K::ObjectLiteral => return None,
            K::Fun | K::Class | K::ObjectDeclaration => {
                let mut threads = Vec::new();
                for ann in f.annotations(p) {
                    if let Some(tr) = tree.child(ann, K::TypeReference) {
                        let name = f.text_str(tr).split('<').next().unwrap_or("").trim();
                        if let Some(t) = Thread::from_simple(name) {
                            if !threads.contains(&t) {
                                threads.push(t);
                            }
                        }
                    }
                }
                if !threads.is_empty() {
                    return Some(threads);
                }
            }
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    None
}

fn check_callee(cx: &mut Typed, callee: &Callee, caller: &[Thread]) -> Option<Option<String>> {
    if callee.sig.kind != SigKind::Fun {
        return Some(None);
    }
    let ctx = cx.context(callee)?;
    if ctx.is_empty() {
        return Some(None);
    }
    let infos = cx.relevant(&ctx, ANNOTATIONS)?;
    if infos.is_empty() {
        return Some(None);
    }
    // Use the nearest origin's thread annotations (Method overrides Class).
    let nearest_origin = infos[0].origin;
    let mut required = Vec::new();
    for info in &infos {
        if info.origin != nearest_origin {
            break;
        }
        if let Some(t) = Thread::from_fq(info.fq()) {
            if !required.contains(&t) {
                required.push(t);
            }
        }
    }
    if required.is_empty() {
        return Some(None);
    }
    // Compatible if ANY required thread matches ANY caller thread.
    if required.iter().any(|&r| caller.iter().any(|&c| r.compatible(c))) {
        return Some(None);
    }
    let req_desc = required[0].describe();
    let cur_desc = caller[0].describe();
    Some(Some(format!(
        "Method {} must be called from the {req_desc} thread, currently inferred thread is {cur_desc} thread",
        callee.sig.name
    )))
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
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let written = f.text_str(callee_node).trim_matches('`');
        if !cx.may_be_annotated(written, ANNOTATIONS) {
            return;
        }
        let Some(caller) = caller_threads(f, call) else {
            return;
        };
        if caller.contains(&Thread::Any) {
            return;
        }
        let Some(Some(msg)) = cx.for_all_callees(call, |cx, callee| check_callee(cx, callee, &caller)) else {
            return;
        };
        out.report(&WRONG_THREAD, call, f.span(call).0, msg);
    }
}
