//! lint's `InferredThreadDetector` (on `ThreadConstraintDetector` and the `fx` effect engine).
//!
//! Source: lint-checks 32.6 `com/android/tools/lint/checks/InferredThreadDetector.kt`,
//! `ThreadConstraintDetector.kt` and `fx/JoinEffectDetector.kt` (read from bytecode).
//! Issues:
//! - ThreadConstraint: Wrong Thread (with inference) (kotlin-semantic; aliases `WrongThread`,
//!   `WrongThreadInterprocedural`)
//! - StaticInitializerThreadConstraint: Static initializer with thread requirement
//!   (kotlin-semantic)
//!
//! lint infers a thread requirement for every function of the project (a lattice of the sets
//! of threads a function may run on: `{Main,Ui}`, `Worker`, `Binder`), through lambdas, local
//! functions, overrides and an assumption table of library calls, and reports where an
//! explicit annotation is exceeded. This port reports the certain core of it:
//!
//! - in a named function (member or top-level, not an override, not local) whose thread
//!   is written on it, or else on its immediate class (`@UiThread class C { fun f() … }`, not
//!   for a `@JvmStatic` function), a call that is directly in its body or a parameter default
//!   (not in a lambda, local function or object literal) to a project function whose own
//!   annotations name exactly one thread set the context is not within:
//!   "Call must be from `R`, but context is allowing `C`";
//! - in the initializer of a top-level property or of an `object` / `companion object`
//!   property (not a getter, delegate or `init` block, which lint does not report), such a
//!   call to a project function that requires a thread:
//!   "<Top-level | `object` | `companion object`> initialization has a call that must be from `R`".
//!
//! What it leaves to lint: requirements inferred for unannotated functions (and so every call
//! through one, or through a lambda passed to an inline or library function), library callees,
//! constructors and property accessors as callees, callees or contexts with several thread
//! annotations, overrides (inherited and conflicting annotations), and the argument / lambda
//! parameter constraints ("Argument must run from …").

use super::types::{Callee, Typed};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::stub::{flag, DeclId, DeclKind, NONE};
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static THREAD_CONSTRAINT: RuleMeta = RuleMeta {
    id: "ThreadConstraint",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["WrongThread", "WrongThreadInterprocedural"],
};

pub static STATIC_INITIALIZER_THREAD_CONSTRAINT: RuleMeta = RuleMeta {
    id: "StaticInitializerThreadConstraint",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&THREAD_CONSTRAINT, &STATIC_INITIALIZER_THREAD_CONSTRAINT];

pub static UNPORTED: &[(&str, &str)] = &[];

/// The thread annotations, under each name lint reads (`AndroidxName` old and new, and the
/// platform's `android.annotation` mapped to androidx).
const ANNOTATIONS: &[&str] = &[
    "androidx.annotation.UiThread",
    "androidx.annotation.MainThread",
    "androidx.annotation.WorkerThread",
    "androidx.annotation.BinderThread",
    "androidx.annotation.AnyThread",
    "android.support.annotation.UiThread",
    "android.support.annotation.MainThread",
    "android.support.annotation.WorkerThread",
    "android.support.annotation.BinderThread",
    "android.support.annotation.AnyThread",
    "android.annotation.UiThread",
    "android.annotation.MainThread",
    "android.annotation.WorkerThread",
    "android.annotation.BinderThread",
    "android.annotation.AnyThread",
];

/// A set of threads (lint's `ThreadConstraint` over `InferredThreadDetector.Thread`).
const MAIN_OR_UI: u8 = 1;
const WORKER: u8 = 2;
const BINDER: u8 = 4;
const ANY: u8 = MAIN_OR_UI | WORKER | BINDER;

fn thread_of(fq: &str) -> Option<u8> {
    let simple = fq
        .strip_prefix("androidx.annotation.")
        .or_else(|| fq.strip_prefix("android.support.annotation."))
        .or_else(|| fq.strip_prefix("android.annotation."))?;
    match simple {
        "UiThread" | "MainThread" => Some(MAIN_OR_UI),
        "WorkerThread" => Some(WORKER),
        "BinderThread" => Some(BINDER),
        "AnyThread" => Some(ANY),
        _ => None,
    }
}

fn render(set: u8) -> &'static str {
    match set {
        MAIN_OR_UI => "`@{Main,Ui}Thread`",
        WORKER => "`@WorkerThread`",
        BINDER => "`@BinderThread`",
        _ => "`@AnyThread`",
    }
}

/// The one thread set the annotations written on a declaration name: `Some(None)` for none,
/// `None` when unknown or when they name several.
fn own_thread(cx: &mut Typed, id: DeclId) -> Option<Option<u8>> {
    let anns = cx.own_decl_anns(id)?;
    let mut found: Option<u8> = None;
    for a in &anns {
        if let Some(t) = thread_of(&a.fq) {
            match found {
                Some(x) if x != t => return None,
                _ => found = Some(t),
            }
        }
    }
    Some(found)
}

/// Where a call is evaluated.
enum Site {
    /// In the body (or a parameter default) of the named function `fun`.
    Method(u32),
    /// In the initializer of a static property; the label of lint's `staticInitializationLabel`.
    Static(&'static str),
}

/// Whether a class or object declaration sits only in classes, objects and the file.
fn plainly_nested(f: &KtFile, mut n: u32) -> bool {
    let tree = f.tree;
    while let Some(p) = tree.parent_of(n) {
        match tree.k(p) {
            K::File => return true,
            K::ClassBody | K::Class => {}
            K::ObjectDeclaration => {
                if tree
                    .parent_of(p)
                    .is_some_and(|q| tree.k(q) == K::ObjectLiteral)
                {
                    return false;
                }
            }
            _ => return false,
        }
        n = p;
    }
    false
}

fn site_of(f: &KtFile, call: u32) -> Option<Site> {
    let tree = f.tree;
    let mut cur = tree.parent_of(call);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Fun => {
                let parent = tree.parent_of(p)?;
                return match tree.k(parent) {
                    K::File => Some(Site::Method(p)),
                    K::ClassBody if plainly_nested(f, parent) => Some(Site::Method(p)),
                    _ => None,
                };
            }
            K::Property => {
                let parent = tree.parent_of(p)?;
                return match tree.k(parent) {
                    K::File => Some(Site::Static("Top-level initialization")),
                    K::ClassBody => {
                        let obj = tree
                            .parent_of(parent)
                            .filter(|&o| tree.k(o) == K::ObjectDeclaration)?;
                        if !plainly_nested(f, obj) {
                            return None;
                        }
                        Some(Site::Static(if psi::is_companion(f, obj) {
                            "`companion object` initialization"
                        } else {
                            "`object` initialization"
                        }))
                    }
                    // A local variable: its initializer runs where it is declared.
                    _ => {
                        cur = Some(parent);
                        continue;
                    }
                };
            }
            K::Lambda
            | K::FunctionLiteral
            | K::ObjectLiteral
            | K::CallableRef
            | K::PropertyAccessor
            | K::PropertyDelegate
            | K::ClassInitializer
            | K::PrimaryConstructor
            | K::SecondaryConstructor
            | K::ConstructorDelegationCall
            | K::EnumEntry
            | K::ClassBody
            | K::Class
            | K::ObjectDeclaration
            | K::CompanionBlock
            | K::SuperTypeList
            | K::AnnotationEntry
            | K::Annotation
            | K::Script
            | K::ScriptInitializer
            | K::File => return None,
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    None
}

/// The thread set a function's context allows, from its own annotations or its immediate
/// class's (lint's `parseMethodImmediateAnnotations`). `None`: no explicit context, or unknown.
fn context_threads(cx: &mut Typed, fun: u32) -> Option<u8> {
    let f = cx.f;
    if psi::is_override(f, fun) {
        return None;
    }
    let fs = cx.sem.fs;
    let file_idx = cx.sem.w.file_index(fs.file)?;
    let decl_idx = fs
        .decls
        .iter()
        .position(|d| d.node == fun && d.kind == DeclKind::Fun)? as u32;
    let d = &fs.decls[decl_idx as usize];
    if d.flags & (flag::OVERRIDE | flag::EXPECT) != 0 {
        return None;
    }
    let parent = d.parent;
    if let Some(t) = own_thread(cx, (file_idx, decl_idx))? {
        return Some(t);
    }
    if parent == NONE || is_jvm_static(f, fun) {
        return None;
    }
    let pd = &cx.sem.fs.decls[parent as usize];
    if !matches!(
        pd.kind,
        DeclKind::Class
            | DeclKind::Interface
            | DeclKind::Object
            | DeclKind::Companion
            | DeclKind::EnumClass
    ) {
        return None;
    }
    own_thread(cx, (file_idx, parent))?
}

fn is_jvm_static(f: &KtFile, fun: u32) -> bool {
    f.annotations(fun).any(|a| {
        f.tree.child(a, K::TypeReference).is_some_and(|tr| {
            let name = f.text_str(tr);
            name == "JvmStatic" || name.ends_with(".JvmStatic")
        })
    })
}

/// The thread set a callee requires: `Some(None)` for none, `None` when it is not a project
/// function whose own annotations say it plainly.
fn callee_threads(cx: &mut Typed, callee: &Callee, written: &str) -> Option<Option<u8>> {
    let sig = &callee.sig;
    if sig.kind != SigKind::Fun || &*sig.name != written {
        return None;
    }
    let id = sig.decl?;
    let d = cx.sem.w.decl(id);
    if d.kind != DeclKind::Fun || d.flags & (flag::OVERRIDE | flag::EXPECT) != 0 {
        return None;
    }
    own_thread(cx, id)
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ANNOTATIONS]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(name) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let written = f.text_str(name).trim_matches('`');
        if !cx.may_be_annotated(written, ANNOTATIONS) {
            return;
        }
        let Some(site) = site_of(f, call) else {
            return;
        };
        let context = match site {
            Site::Method(fun) => match context_threads(cx, fun) {
                Some(c) => Some(c),
                None => return,
            },
            Site::Static(_) => None,
        };
        let Some(Some(required)) =
            cx.for_all_callees(call, |cx, callee| callee_threads(cx, callee, written))
        else {
            return;
        };
        if required == ANY {
            return;
        }
        let off = f.span(call).0;
        match (site, context) {
            (Site::Method(_), Some(c)) => {
                if c & !required != 0 {
                    out.report(
                        &THREAD_CONSTRAINT,
                        call,
                        off,
                        format!(
                            "Call must be from {}, but context is allowing {}",
                            render(required),
                            render(c)
                        ),
                    );
                }
            }
            (Site::Static(label), _) => {
                out.report(
                    &STATIC_INITIALIZER_THREAD_CONSTRAINT,
                    call,
                    off,
                    format!("{label} has a call that must be from {}", render(required)),
                );
            }
            _ => {}
        }
    }
}
