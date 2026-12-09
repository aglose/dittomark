//! lint's `JavaScriptInterfaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/JavaScriptInterfaceDetector.kt`.
//! Issues:
//! - JavascriptInterface: Missing `@JavascriptInterface` on methods (kotlin-semantic)
//!
//! Checks two conditions:
//! 1. Non-public (`private` or `protected`; Kotlin `internal` compiles to `public` in JVM
//!    bytecode) declarations annotated with `@android.webkit.JavascriptInterface`.
//! 2. Calls to `android.webkit.WebView.addJavascriptInterface(obj, name)` when `targetSdk >= 17`,
//!    where `obj`'s resolved class (and its superclasses) has neither `@JavascriptInterface` on
//!    the class nor on any method. Stays silent when the argument's type or its supertype chain
//!    is incomplete/unknown.

use super::foreground_service_permission::{mains, target_of};
use super::types::Typed;
use crate::classpath::class_flags;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclId, DeclKind};
use crate::sem::{ty, SigKind};

pub const IMPLEMENTED: bool = true;

pub static JAVASCRIPT_INTERFACE: RuleMeta = RuleMeta {
    id: "JavascriptInterface",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&JAVASCRIPT_INTERFACE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const WEB_VIEW: &str = "android.webkit.WebView";
const JS_ANN_FQ: &str = "android.webkit.JavascriptInterface";

const MSG_NON_PUBLIC: &str = "Must be public when using `@JavascriptInterface`";

/// Missing `@JavascriptInterface` on `addJavascriptInterface(obj, name)`: `a` is simple class name.
const MISSING_ANN_CALL: u16 = 1;

#[derive(Default)]
pub struct Check;

fn has_js_ann_written(names: &[Box<str>], file_imports: &[crate::sem::stub::Imp], file_pkg: &str) -> bool {
    for raw in names {
        let n = raw.as_ref();
        if n == JS_ANN_FQ {
            return true;
        }
        let simple = n.rsplit('.').next().unwrap_or(n);
        if simple == "JavascriptInterface" {
            if n == simple
                && (file_pkg == "android.webkit"
                    || file_imports.iter().any(|imp| {
                        (!imp.star && imp.path.as_ref() == JS_ANN_FQ && !imp.aliased)
                            || (imp.star && imp.path.as_ref() == "android.webkit")
                    }))
            {
                return true;
            }
        } else if file_imports.iter().any(|imp| imp.aliased && imp.path.as_ref() == JS_ANN_FQ && imp.name.as_ref() == n) {
            return true;
        }
    }
    false
}

/// Three-valued check: `Some(true)` = class or a superclass has `@JavascriptInterface`,
/// `Some(false)` = definitely none, `None` = unknown (missing class or incomplete hierarchy).
fn is_js_annotated(cx: &mut Typed, fq: &str) -> Option<bool> {
    let lin = cx.sem.lin(fq);
    let mut classes: Vec<String> = vec![fq.to_string()];
    for t in &lin.items {
        if let Some(s) = ty::fq_of(t) {
            if !classes.iter().any(|c| c == s) {
                classes.push(s.to_string());
            }
        }
    }
    let complete = lin.complete;
    for cls_fq in &classes {
        if matches!(cls_fq.as_str(), "kotlin.Any" | "java.lang.Object") {
            continue;
        }
        if let Some(id) = cx.sem.w.classifier(cls_fq) {
            let file_idx = id.0;
            let class_decl_idx = id.1;
            let fs = &cx.sem.w.files[file_idx as usize];
            let pkg = fs.package.clone();
            let imps = fs.imports.clone();
            let member_ids: Vec<DeclId> = fs
                .decls
                .iter()
                .enumerate()
                .filter(|(_, d)| d.parent == class_decl_idx && matches!(d.kind, DeclKind::Fun | DeclKind::Prop))
                .map(|(i, _)| (file_idx, i as u32))
                .collect();
            let cls_anns = cx.written_annotations(id);
            if has_js_ann_written(&cls_anns, &imps, &pkg) {
                return Some(true);
            }
            for mid in member_ids {
                let manns = cx.written_annotations(mid);
                if has_js_ann_written(&manns, &imps, &pkg) {
                    return Some(true);
                }
            }
        } else if let Some(ca) = cx.sem.w.cp.class_anns(cls_fq) {
            if ca.anns.iter().any(|a| a.fq.as_ref() == JS_ANN_FQ) {
                return Some(true);
            }
            if ca.members.iter().flatten().any(|m| m.anns.iter().any(|a| a.fq.as_ref() == JS_ANN_FQ)) {
                return Some(true);
            }
        } else {
            return None;
        }
    }
    if !complete {
        return None;
    }
    Some(false)
}

/// Lint evaluates `arg0` via `TypeEvaluator.evaluate`, which traces assignments to their concrete
/// runtime class. Without flow-sensitive `TypeEvaluator`, only report when `arg0`'s runtime class
/// is guaranteed to be `fq`: either `arg0` is a direct constructor call to `fq`, or `fq` cannot be
/// subclassed (Kotlin `final` class / `object` / `enum`, or a `final` library class).
fn runtime_type_certain(cx: &mut Typed, arg0: u32, fq: &str) -> bool {
    if cx.f.tree.k(arg0) == K::Call
        && cx.for_all_callees(arg0, |_, c| Some(c.sig.kind == SigKind::Ctor && &*c.sig.owner == fq)) == Some(true)
    {
        return true;
    }
    if let Some(id) = cx.sem.w.classifier(fq) {
        let d = cx.sem.w.decl(id);
        return matches!(d.kind, DeclKind::Object | DeclKind::Companion | DeclKind::EnumClass)
            || (d.kind == DeclKind::Class && d.flags & (flag::OPEN | flag::ABSTRACT | flag::SEALED) == 0);
    }
    if let Some(cls) = cx.sem.w.cp.class(fq) {
        return cls.flags & class_flags::FINAL != 0;
    }
    false
}

fn is_non_public_kt(f: &KtFile, decl: u32) -> bool {
    f.has_modifier(decl, Soft::Private) || f.has_modifier(decl, Soft::Protected)
}

fn has_js_ann_on_node(f: &KtFile, decl: u32) -> bool {
    let Some(mods) = f.tree.child(decl, K::ModifierList) else { return false };
    for c in f.tree.children(mods) {
        if f.tree.k(c) != K::AnnotationEntry {
            continue;
        }
        let Some(ty_ref) = f.tree.descendants(c).find(|&n| f.tree.k(n) == K::UserType) else { continue };
        let txt = f.text_str(ty_ref).trim();
        if txt == JS_ANN_FQ || refers_to_type(f, txt.as_bytes(), JS_ANN_FQ) {
            return true;
        }
    }
    false
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun, K::Property, K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::Fun | K::Property | K::Class | K::ObjectDeclaration => {
                if !is_non_public_kt(f, node) || !has_js_ann_on_node(f, node) {
                    return;
                }
                if let Some(name_node) = tree.child(node, K::Name) {
                    out.report(&JAVASCRIPT_INTERFACE, node, f.span(name_node).0, MSG_NON_PUBLIC);
                }
            }
            K::Call => {
                let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else { return };
                if f.text_str(callee_node).trim_matches('`') != "addJavascriptInterface" {
                    return;
                }
                let Some(arg_list) = tree.child(node, K::ValueArgumentList) else { return };
                let args: Vec<u32> = tree
                    .children(arg_list)
                    .filter(|&c| tree.k(c) == K::ValueArgument)
                    .filter_map(|a| tree.children(a).filter(|&c| tree.k(c) != K::ValueArgumentName).last())
                    .collect();
                if args.len() != 2 {
                    return;
                }
                if cx.for_all_callees(node, |_, callee| Some(&*callee.sig.owner == WEB_VIEW)) != Some(true) {
                    return;
                }
                let arg0 = args[0];
                if tree.k(arg0) == K::ObjectLiteral {
                    return;
                }
                let arg0_ty = cx.sem.type_of(arg0);
                let Some(fq) = ty::fq_of(&arg0_ty) else { return };
                let fq = fq.to_string();
                if matches!(fq.as_str(), "kotlin.Any" | "java.lang.Object") {
                    return;
                }
                if !runtime_type_certain(cx, arg0, &fq) {
                    return;
                }
                if is_js_annotated(cx, &fq) == Some(false) {
                    let simple = fq.rsplit('.').next().unwrap_or(&fq);
                    out.fact(MISSING_ANN_CALL, node, f.span(callee_node).0, simple.as_bytes(), b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&JAVASCRIPT_INTERFACE) {
            return;
        }
        let gradle = !p.modules.is_empty();
        for fact in p.own(MISSING_ANN_CALL) {
            if gradle && p.in_test_sources(fact.file) {
                continue;
            }
            if target_of(p, mains(p, fact.file)[0]).is_some_and(|t| t >= 17) {
                let name = p.str(fact.a);
                out.report(
                    &JAVASCRIPT_INTERFACE,
                    fact,
                    format!("None of the methods in the added interface ({name}) have been annotated with `@android.webkit.JavascriptInterface`; they will not be visible in API 17"),
                );
            }
        }
    }
}
