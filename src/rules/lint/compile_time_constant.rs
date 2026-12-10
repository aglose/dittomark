//! lint's `CompileTimeConstantDetector` (lint 9.6).
//!
//! Source: lint-checks `com/android/tools/lint/checks/CompileTimeConstantDetector.kt`.
//! Issues:
//! - CompileTimeConstant: Compile-time constant required (kotlin-semantic)
//!
//! A check of the second pass (`types`), on the two shapes of it that Kotlin code meets:
//!
//! - An argument passed to a parameter annotated `@CompileTimeConstant` (Error Prone's, written
//!   on the parameter itself: lint's `inheritAnnotation` is false) that is certainly not a
//!   compile-time constant by the detector's `isConstant`: a call (other than the collection
//!   factories `listOf`, `setOf`, `emptyList`, `emptySet`, `of`, whose arguments it looks into),
//!   a qualified expression whose selector is one, a local `var`, a project property that is a
//!   `var` or a non-private `val` that is neither `const` nor annotated (it is read through its
//!   getter), a parameter not annotated `@CompileTimeConstant`, an `if` with such a branch, and
//!   an operator expression or string template over such a parameter (UAST's evaluator knows
//!   nothing of a parameter's value, so the expression evaluates to nothing). Locals that are
//!   `val`, `when`, `?:`, blocks, Java members and the collection factories stay silent: whether
//!   UAST's evaluator folds them is not modelled. A callee that overrides a method whose
//!   parameter carries the annotation too is never reported: lint takes the annotation for the
//!   inherited one.
//! - A Kotlin property, or a primary constructor's `val`/`var` parameter, annotated
//!   `@CompileTimeConstant` (without use-site target or with `@field:`): a `var` is reported as a
//!   non-final field, a `@field:` on a constructor property as unnecessary, and a non-private one
//!   without `@JvmField` as needing to be private. A property with accessors, a delegate or a
//!   receiver, and a declaration with a comment before it (where lint's location starts), stay
//!   silent.
//!
//! Not ported (left to lint): callable references to a function with such a parameter, operator
//! calls and assignments (`+`, `++`, `x = …` on an annotated variable), property setters,
//! overrides that add the annotation, and interfaces whose methods disagree with an inherited
//! implementation.

use super::types::{Callee, Origin as From, Typed};
use crate::kotlin::Soft;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::ty;
use crate::sem::{Local, Sig, SigKind};
use crate::sem::stub::flag;

pub const IMPLEMENTED: bool = true;

pub static COMPILE_TIME_CONSTANT: RuleMeta = RuleMeta {
    id: "CompileTimeConstant",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&COMPILE_TIME_CONSTANT];

pub static UNPORTED: &[(&str, &str)] = &[];

/// `CompileTimeConstantDetector.applicableAnnotations`.
const ANNOTATIONS: &[&str] = &["CompileTimeConstant"];

const CTC: &str = "com.google.errorprone.annotations.CompileTimeConstant";
const JVM_FIELD: &str = "kotlin.jvm.JvmField";

/// `isConstantMethodReturn`'s names: calls whose arguments decide.
const FACTORIES: &[&str] = &["emptyList", "emptySet", "listOf", "setOf", "of"];

const MSG_ARG: &str = "Non-compile-time constant expression passed to parameter with `@CompileTimeConstant` annotation";
const MSG_NON_FINAL: &str = "`@CompileTimeConstant` found on non-final field. Fields annotated with `@CompileTimeConstant` must be declared `val`.";
const MSG_PRIVATE: &str = "Property must be declared `private` or use `@JvmField` to allow `@CompileTimeConstant`";
const MSG_FIELD_TARGET: &str = "Annotating backing field of constructor property with `@field:CompileTimeConstant`\nis unsafe and unnecessary. Annotate as `@CompileTimeConstant` only.";

#[derive(Default)]
pub struct Check;

fn unparen(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        match f.tree.first_child(e) {
            Some(i) => e = i,
            None => break,
        }
    }
    e
}

/// The use-site target of an annotation entry (`field` for `@field:Name`), if any.
fn target<'a>(f: &KtFile<'a>, entry: u32) -> Option<&'a str> {
    let tree = f.tree;
    let holder = match tree.parent_of(entry) {
        Some(p) if tree.k(p) == K::Annotation => p,
        _ => entry,
    };
    let t = f.text_str(holder).strip_prefix('@')?;
    let end = t.find(|c: char| !c.is_ascii_alphabetic())?;
    (end > 0 && t[end..].trim_start().starts_with(':')).then(|| &t[..end])
}

/// The qualified name of the class an annotation entry names, or `None` if it does not resolve.
fn ann_fq(cx: &mut Typed, entry: u32) -> Option<String> {
    let f = cx.f;
    let name = f.tree.child(entry, K::TypeReference).map(|t| f.text_str(t))?;
    let name = name.split('<').next().unwrap_or("").trim();
    if name.is_empty() {
        return None;
    }
    let ctx = cx.sem.node_ctx(entry);
    let t = cx.sem.resolve_text(name, &ctx);
    ty::fq_of(&t).map(String::from)
}

/// Each annotation entry on a declaration, with its target and resolved class; `None` if one
/// does not resolve.
fn resolved_anns<'a>(cx: &mut Typed<'_, 'a>, decl: u32) -> Option<Vec<(Option<&'a str>, String)>> {
    let f = cx.f;
    let entries: Vec<u32> = f.annotations(decl).collect();
    let mut out = Vec::with_capacity(entries.len());
    for e in entries {
        let fq = ann_fq(cx, e)?;
        out.push((target(f, e), fq));
    }
    Some(out)
}

/// Whether a parameter is certainly not annotated `@CompileTimeConstant` (`isAnnotatedCtc`
/// matches any class of that simple name).
fn unannotated_param(cx: &mut Typed, prm: u32) -> bool {
    let f = cx.f;
    if f.tree.k(prm) != K::ValueParameter || f.name(prm).is_none() {
        return false;
    }
    match resolved_anns(cx, prm) {
        Some(anns) => !anns.iter().any(|(_, fq)| fq == "CompileTimeConstant" || fq.ends_with(".CompileTimeConstant")),
        None => false,
    }
}

/// A reference to a parameter (of a function, constructor, lambda, accessor, `for` or `catch`)
/// that is not annotated: to UAST's evaluator its value is unknown, and to `isConstant` it is not
/// a constant.
fn unknown_param(cx: &mut Typed, e: u32) -> bool {
    let f = cx.f;
    let name = f.text_str(e).trim_matches('`');
    match cx.sem.resolve_value(e, name.as_bytes()) {
        Val::Local(Local::It(_)) => true,
        Val::Local(Local::Var(n)) | Val::Local(Local::CtorParam(n)) => unannotated_param(cx, n),
        _ => false,
    }
}

/// Whether UAST's `evaluate()` certainly gives nothing for `e`, and `isConstant(e)` is false:
/// an expression over a parameter whose value is unknown.
fn unknown(cx: &mut Typed, e: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let e = unparen(f, e);
    match tree.k(e) {
        K::NameRef => unknown_param(cx, e),
        K::Binary => {
            let op = f.op_text(e);
            let ok = matches!(
                op,
                b"+" | b"-" | b"*" | b"/" | b"%" | b"<" | b">" | b"<=" | b">=" | b"==" | b"!=" | b"===" | b"!==" | b"&&" | b"||" | b"and" | b"or" | b"xor" | b"shl" | b"shr" | b"ushr"
            );
            if !ok {
                return false;
            }
            let Some(l) = tree.first_child(e) else { return false };
            let Some(r) = tree.last_child(e) else { return false };
            if tree.k(l) == K::OperationRef || tree.k(r) == K::OperationRef {
                return false;
            }
            unknown(cx, l) || unknown(cx, r)
        }
        K::Prefix => {
            if !matches!(f.op_text(e), b"-" | b"+" | b"!") {
                return false;
            }
            match tree.last_child(e) {
                Some(x) if tree.k(x) != K::OperationRef => unknown(cx, x),
                _ => false,
            }
        }
        K::Postfix => {
            if f.op_text(e) != b"!!" {
                return false;
            }
            match tree.first_child(e) {
                Some(x) if tree.k(x) != K::OperationRef => unknown(cx, x),
                _ => false,
            }
        }
        K::StringTemplate => {
            let entries: Vec<u32> = tree.children(e).filter(|&c| matches!(tree.k(c), K::ShortTemplateEntry | K::LongTemplateEntry)).collect();
            for entry in entries {
                if let Some(x) = tree.first_child(entry) {
                    if unknown(cx, x) {
                        return true;
                    }
                }
            }
            false
        }
        _ => false,
    }
}

/// A project property read through its getter or a non-final field: never a constant.
fn non_constant_property(cx: &mut Typed, sig: &Sig) -> bool {
    if sig.kind != SigKind::Prop || sig.flags & flag::CONST != 0 {
        return false;
    }
    let Some(id) = sig.decl else { return false };
    if sig.flags & flag::VAR != 0 {
        return true;
    }
    if sig.flags & flag::PRIVATE != 0 {
        return false;
    }
    // `@JvmField` (or anything that might be it) makes it a field.
    cx.written_annotations(id).is_empty()
}

/// Whether a call is a `UCallExpression` that `isConstant` takes as not constant: any call but
/// the collection factories (whose answer depends on what they resolve to).
fn non_constant_call(cx: &mut Typed, call: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let Some(callee) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return false };
    let written = f.text_str(callee).trim_matches('`');
    if FACTORIES.contains(&written) {
        return false;
    }
    // An alias of one of them.
    !cx.sem.fs.imports.iter().any(|i| !i.star && &*i.name == written && i.path.rsplit('.').next().is_some_and(|last| FACTORIES.contains(&last)))
}

/// Whether `isConstant(e)` is certainly false.
fn non_constant(cx: &mut Typed, e: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let e = unparen(f, e);
    if unknown(cx, e) {
        return true;
    }
    match tree.k(e) {
        K::Call => non_constant_call(cx, e),
        K::DotQualified | K::SafeQualified => {
            let Some(sel) = tree.last_child(e) else { return false };
            let Some(recv) = tree.first_child(e).filter(|&r| r != sel) else { return false };
            match tree.k(sel) {
                K::Call => non_constant_call(cx, sel),
                K::NameRef => {
                    let name = f.text_str(sel).trim_matches('`');
                    let t = cx.sem.type_of(recv);
                    let (mems, _) = cx.sem.members(&t, name);
                    let props: Vec<_> = mems.into_iter().filter(|m| m.sig.kind == SigKind::Prop).collect();
                    if props.len() != 1 {
                        return false;
                    }
                    let sig = props[0].sig.clone();
                    non_constant_property(cx, &sig)
                }
                _ => false,
            }
        }
        K::NameRef => {
            let name = f.text_str(e).trim_matches('`');
            match cx.sem.resolve_value(e, name.as_bytes()) {
                Val::Local(Local::Var(n)) => tree.k(n) == K::Property && f.own_token(n, T::Var).is_some(),
                Val::Member(m) => non_constant_property(cx, &m.sig),
                Val::Top(sigs) if sigs.len() == 1 => {
                    let sig = sigs[0].clone();
                    non_constant_property(cx, &sig)
                }
                _ => false,
            }
        }
        K::If => {
            let then = tree.child(e, K::Then).and_then(|t| tree.first_child(t));
            let els = tree.child(e, K::Else).and_then(|t| tree.first_child(t));
            match (then, els) {
                (Some(a), Some(b)) => non_constant(cx, a) || non_constant(cx, b),
                _ => false,
            }
        }
        _ => false,
    }
}

/// The arguments of `call` lint reports for one callee.
fn check_callee(cx: &mut Typed, call: u32, callee: &Callee) -> Option<Vec<u32>> {
    if !matches!(callee.sig.kind, SigKind::Fun | SigKind::Ctor) {
        return None;
    }
    let f = cx.f;
    let args = cx.arguments(call, callee)?;
    let mut out = Vec::new();
    for (arg, idx) in args {
        let infos = cx.parameter(callee, idx, ANNOTATIONS)?;
        if !infos.iter().any(|i| i.origin == From::Parameter && !i.inherited) {
            continue;
        }
        // An override whose overridden method has the annotation too: lint takes the annotation
        // for the inherited one, and reports nothing.
        if cx.overridden_parameter_named(callee, idx, ANNOTATIONS)? {
            continue;
        }
        // A spread (`*array`).
        if let Some(va) = f.tree.parent_of(arg).filter(|&p| f.tree.k(p) == K::ValueArgument) {
            if f.own_token(va, T::Mul).is_some() {
                continue;
            }
        }
        if non_constant(cx, arg) {
            out.push(arg);
        }
    }
    Some(out)
}

fn check_call(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if psi::value_args(f, call).next().is_none() {
        return;
    }
    let Some(callee) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
    let written = f.text_str(callee).trim_matches('`');
    // An import alias stands for the name it imports (the shortcut knows declarations' names,
    // not aliases).
    let imported = cx.sem.fs.imports.iter().find(|i| !i.star && &*i.name == written).and_then(|i| i.path.rsplit('.').next()).map(String::from);
    let name = imported.as_deref().unwrap_or(written);
    if !cx.may_be_annotated(name, ANNOTATIONS) {
        return;
    }
    let Some(args) = cx.for_all_callees(call, |cx, c| check_callee(cx, call, c)) else { return };
    for arg in args {
        out.report(&COMPILE_TIME_CONSTANT, arg, f.span(arg).0, MSG_ARG);
    }
}

/// Whether a comment lies between a node and the token before it.
fn comment_before(f: &KtFile, n: u32) -> bool {
    let first = f.span(n).0;
    let t = f.tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    f.lexed.comments.iter().any(|c| c.start >= prev_end && c.start < first)
}

/// Whether a declaration might carry `@CompileTimeConstant`, before anything is resolved.
fn may_carry(cx: &Typed, decl: u32) -> bool {
    let f = cx.f;
    let mut entries = f.annotations(decl).peekable();
    if entries.peek().is_none() {
        return false;
    }
    let aliased = cx.sem.fs.imports.iter().any(|i| !i.star && i.path.ends_with(".CompileTimeConstant") && &*i.name != "CompileTimeConstant");
    aliased || f.annotations(decl).any(|a| f.annotation_name(a) == b"CompileTimeConstant")
}

/// `visitField` for a property declared in a file or a class body.
fn check_property(cx: &mut Typed, n: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if !matches!(tree.parent_of(n).map(|p| tree.k(p)), Some(K::File) | Some(K::ClassBody)) || !may_carry(cx, n) {
        return;
    }
    // Only a property that certainly has its backing field.
    let lateinit = f.has_modifier(n, Soft::Lateinit);
    if (psi::initializer(f, n).is_none() && !lateinit)
        || tree.child(n, K::PropertyDelegate).is_some()
        || tree.child(n, K::PropertyAccessor).is_some()
        || psi::receiver_type(f, n).is_some()
        || f.has_modifier(n, Soft::Abstract)
        || f.has_modifier(n, Soft::Expect)
    {
        return;
    }
    let Some(anns) = resolved_anns(cx, n) else { return };
    let ctc: Vec<Option<&str>> = anns.iter().filter(|(_, fq)| fq == CTC).map(|(t, _)| *t).collect();
    if ctc.is_empty() || ctc.iter().any(|t| !matches!(t, None | Some("field"))) {
        return;
    }
    let jvm_field = anns.iter().any(|(_, fq)| fq == JVM_FIELD);
    let at = psi::psi_start(f, n);
    if f.own_token(n, T::Var).is_some() {
        out.report(&COMPILE_TIME_CONSTANT, n, at, MSG_NON_FINAL);
    }
    if !f.has_modifier(n, Soft::Private) && !jvm_field {
        out.report(&COMPILE_TIME_CONSTANT, n, at, MSG_PRIVATE);
    }
}

/// `visitField` for a primary constructor's `val`/`var` parameter.
fn check_ctor_property(cx: &mut Typed, n: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let Some(list) = tree.parent_of(n).filter(|&l| tree.k(l) == K::ValueParameterList) else { return };
    let Some(ctor) = tree.parent_of(list).filter(|&c| tree.k(c) == K::PrimaryConstructor) else { return };
    let var = f.own_token(n, T::Var).is_some();
    if !var && f.own_token(n, T::Val).is_none() {
        return;
    }
    if !may_carry(cx, n) || comment_before(f, n) {
        return;
    }
    // Annotation classes have no fields; value classes and `expect` classes are left alone.
    let Some(class) = tree.parent_of(ctor).filter(|&c| tree.k(c) == K::Class) else { return };
    if f.has_modifier(class, Soft::Annotation) || f.has_modifier(class, Soft::Value) || f.has_modifier(class, Soft::Inline) || f.has_modifier(class, Soft::Expect) {
        return;
    }
    let Some(anns) = resolved_anns(cx, n) else { return };
    let ctc: Vec<Option<&str>> = anns.iter().filter(|(_, fq)| fq == CTC).map(|(t, _)| *t).collect();
    if ctc.is_empty() || ctc.iter().any(|t| !matches!(t, None | Some("field"))) {
        return;
    }
    // `isFieldTargetedCtc` asks the entry as written: `@field:` and the short name.
    let field_targeted = f.annotations(n).any(|a| target(f, a) == Some("field") && f.annotation_name(a) == b"CompileTimeConstant");
    let jvm_field = anns.iter().any(|(_, fq)| fq == JVM_FIELD);
    let at = f.span(n).0;
    if var && !field_targeted {
        out.report(&COMPILE_TIME_CONSTANT, n, at, MSG_NON_FINAL);
    }
    if field_targeted {
        out.report(&COMPILE_TIME_CONSTANT, n, at, MSG_FIELD_TARGET);
    }
    if !f.has_modifier(n, Soft::Private) && !jvm_field {
        out.report(&COMPILE_TIME_CONSTANT, n, at, MSG_PRIVATE);
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Property, K::ValueParameter]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ANNOTATIONS]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        match cx.f.tree.k(n) {
            K::Call => check_call(cx, n, out),
            K::Property => check_property(cx, n, out),
            K::ValueParameter => check_ctor_property(cx, n, out),
            _ => {}
        }
    }
}
