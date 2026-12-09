//! lint's `SdkIntDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdkIntDetector.kt`,
//! `ExtensionSdk.kt`, and `ApiLevel.kt`.
//! Issues:
//! - AnnotateVersionCheck: Annotate SDK_INT checks (kotlin-semantic)
//!
//! Reports public functions and `@JvmField` fields in Android library modules (Gradle
//! `com.android.library` / `Model::kind == "lib"` or CLI `project.properties`
//! `android.library=true`) that perform `Build.VERSION.SDK_INT`, `SDK_INT_FULL`,
//! `getBuildSdkInt()`, or `SdkExtensions.getExtensionVersion(...)` version checks without
//! `@androidx.annotation.ChecksSdkIntAtLeast`.

use super::types::Typed;
use crate::classpath::Const;
use crate::project::ModuleKind;
use crate::rules::android;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::stub::NONE;
use crate::sem::{ty, Ctx, Local};
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static ANNOTATE_VERSION_CHECK: RuleMeta = RuleMeta {
    id: "AnnotateVersionCheck",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ANNOTATE_VERSION_CHECK];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Candidate finding emitted in Pass 2 (`sem_node`), filtered by Android library module in `finish`:
/// - `a`: formatted message
const CANDIDATE: u16 = 1;

const BUILD_VERSION: &str = "android.os.Build.VERSION";
const SDK_EXTENSIONS: &str = "android.os.ext.SdkExtensions";
const CHECKS_SDK_INT_AT_LEAST: &str = "androidx.annotation.ChecksSdkIntAtLeast";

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
        &[K::NameRef, K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&ANNOTATE_VERSION_CHECK) {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::NameRef => {
                let text = f.text_str(node).trim_matches('`');
                if text != "SDK_INT" && text != "SDK_INT_FULL" {
                    return;
                }
                if is_ignored_name_ref(f, node) {
                    return;
                }
                if !resolves_to_build_version_field(cx, node, text) {
                    return;
                }
                let is_full = text == "SDK_INT_FULL";
                let sdk_int_expr = qualified_wrapper_if_selector(f, node);
                check_annotation(cx, sdk_int_expr, 0, is_full, out);
            }
            K::Call => {
                let Some(name) = callee_name(f, node) else { return };
                if name != b"getBuildSdkInt" && name != b"getExtensionVersion" {
                    return;
                }
                let Ok(callees) = cx.callees(node) else { return };
                if callees.is_empty() {
                    return;
                }
                let sdk_id = if name == b"getExtensionVersion" {
                    if !callees.iter().all(|c| &*c.sig.owner == SDK_EXTENSIONS) {
                        return;
                    }
                    let Some(arg0) = value_args(f, node).next().and_then(|a| arg_expression(f, a)) else {
                        return;
                    };
                    let Some(v) = eval_int_const(cx, arg0, 0) else {
                        return;
                    };
                    v
                } else {
                    0
                };
                let sdk_int_expr = qualified_wrapper_if_selector(f, node);
                check_annotation(cx, sdk_int_expr, sdk_id, false, out);
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let cands = p.own(CANDIDATE);
        if cands.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();
        let cli_is_android_lib = !gradle && p.android_library && p.root.join("AndroidManifest.xml").is_file();
        for c in cands {
            let is_lib = if gradle {
                let m = p.module(c.file);
                m != u32::MAX
                    && p.module_info.get(m as usize).is_some_and(|mi| {
                        mi.kind == ModuleKind::Library
                            && mi.plugins.iter().any(|pl| pl == "com.android.library" || pl == "com.android.kotlin.multiplatform.library")
                    })
            } else {
                cli_is_android_lib
            };
            if is_lib {
                out.report(&ANNOTATE_VERSION_CHECK, c, p.str(c.a));
            }
        }
    }
}

fn is_ignored_name_ref(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::ImportDirective | K::PackageDirective | K::UserType | K::ValueArgumentName | K::LabelQualifier => return true,
            K::DotQualified | K::SafeQualified => {
                if tree.last_child(p) != Some(node) {
                    return true;
                }
            }
            _ => break,
        }
        cur = tree.parent_of(p);
    }
    false
}

fn qualified_wrapper_if_selector(f: &KtFile, node: u32) -> u32 {
    if let Some(p) = f.tree.parent_of(node) {
        if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(node) {
            return p;
        }
    }
    node
}

fn resolve_classifier_fq(cx: &mut Typed, node: u32) -> Option<String> {
    let node = psi::deparenthesize(cx.f, node);
    let text = cx.f.text_str(node).trim();
    if cx.sem.class(text).is_some() {
        return Some(text.to_string());
    }
    match cx.f.tree.k(node) {
        K::NameRef => {
            if let Val::Classifier(fq) = cx.sem.resolve_value(node, text.as_bytes()) {
                return Some(fq.to_string());
            }
        }
        K::DotQualified | K::SafeQualified => {
            let (recv, sel) = qualified_parts(cx.f, node)?;
            let sel = psi::deparenthesize(cx.f, sel);
            if cx.f.tree.k(sel) == K::NameRef {
                let sel_name = cx.f.text_str(sel).trim_matches('`');
                if let Some(base_fq) = resolve_classifier_fq(cx, recv) {
                    let cand = format!("{base_fq}.{sel_name}");
                    if cx.sem.class(&cand).is_some() {
                        return Some(cand);
                    }
                }
            }
        }
        _ => {}
    }
    None
}

fn resolves_to_build_version_field(cx: &mut Typed, node: u32, field_name: &str) -> bool {
    let f = cx.f;
    let tree = f.tree;
    // Verify field exists in `android.os.Build.VERSION` on the active SDK classpath.
    let field_exists_in_sdk = cx
        .sem
        .class(BUILD_VERSION)
        .is_some_and(|c| match c {
            crate::sem::Cls::Lib(lib) => lib.members.iter().any(|m| &*m.name == field_name),
            crate::sem::Cls::Proj(_) => false,
        });
    if !field_exists_in_sdk {
        return false;
    }

    if let Some(q) = tree.parent_of(node).filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node)) {
        let Some(recv) = tree.first_child(q).filter(|&r| r != node) else { return false };
        return resolve_classifier_fq(cx, recv).as_deref() == Some(BUILD_VERSION);
    }
    match cx.sem.resolve_value(node, field_name.as_bytes()) {
        Val::Member(m) => &*m.sig.owner == BUILD_VERSION,
        Val::Top(sigs) if sigs.len() == 1 => &*sigs[0].owner == BUILD_VERSION,
        Val::Unknown(_) => {
            let shadowed = cx.sem.fs.decls.iter().any(|d| d.parent == NONE && &*d.name == field_name);
            if shadowed {
                return false;
            }
            android::imports(f).any(|i| {
                (!i.star && i.alias.is_none() && i.path.starts_with(b"android.os.Build.VERSION.") && &i.path[b"android.os.Build.VERSION.".len()..] == field_name.as_bytes())
                    || (i.star && i.path == BUILD_VERSION.as_bytes())
            })
        }
        _ => false,
    }
}

fn skip_parens_self_up(f: &KtFile, mut n: u32) -> u32 {
    while let Some(p) = f.tree.parent_of(n) {
        if f.tree.k(p) == K::Parenthesized {
            n = p;
        } else {
            break;
        }
    }
    n
}

fn enclosing_binary_if_direct_lhs(f: &KtFile, sdk_int_expr: u32) -> Option<(u32, bool, u32)> {
    let curr = skip_parens_self_up(f, sdk_int_expr);
    let p = f.tree.parent_of(curr)?;
    if f.tree.k(p) != K::Binary {
        return None;
    }
    let op = f.op_kind(p);
    if !matches!(op, T::Gt | T::GtEq) {
        return None;
    }
    let lhs = f.tree.first_child(p)?;
    if psi::deparenthesize(f, lhs) != sdk_int_expr {
        return None;
    }
    let rhs = f.tree.last_child(p)?;
    Some((p, op == T::GtEq, psi::deparenthesize(f, rhs)))
}

fn check_annotation(cx: &mut Typed, sdk_int_expr: u32, sdk_id: i32, is_full: bool, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;

    let Some((binary, is_equals, right_expr)) = enclosing_binary_if_direct_lhs(f, sdk_int_expr) else {
        // No comparison binary -> check field alias (`@JvmField val x = SdkExtensions.getExtensionVersion(...)`).
        let curr = skip_parens_self_up(f, sdk_int_expr);
        if let Some(prop) = tree.parent_of(curr) {
            if tree.k(prop) == K::Property && psi::initializer(f, prop) == Some(curr) {
                check_field_alias(cx, prop, sdk_id, out);
            }
        }
        return;
    };

    let mut cond = skip_parens_self_up(f, binary);
    let mut parent = tree.parent_of(cond);

    // Handle `&&` conjunctions (`flag && SDK_INT >= 33`, `SDK_INT >= 35 && SDK_INT_FULL >= ...`).
    if let Some(p) = parent {
        if tree.k(p) == K::Binary && f.op_kind(p) == T::AndAnd {
            let lhs = f.tree.first_child(p).map(|n| psi::deparenthesize(f, n));
            let rhs = f.tree.last_child(p).map(|n| psi::deparenthesize(f, n));
            if is_full {
                if rhs == Some(binary) && lhs.is_some_and(|l| is_sdk_int_comparison(cx, l)) {
                    cond = skip_parens_self_up(f, p);
                    parent = tree.parent_of(cond);
                }
            } else if lhs == Some(binary) {
                if let Some(r) = rhs {
                    if f.text_str(r).contains("SDK_INT_FULL") {
                        return;
                    }
                }
                return;
            } else if rhs == Some(binary) {
                cond = skip_parens_self_up(f, p);
                parent = tree.parent_of(cond);
            } else {
                return;
            }
        }
    }

    let Some(parent) = parent else { return };
    match tree.k(parent) {
        K::Property if psi::initializer(f, parent) == Some(cond) => {
            check_field(cx, right_expr, is_equals, parent, sdk_id, out);
        }
        K::Fun if f.own_token(parent, T::Eq).is_some() && psi::body_expression(f, parent) == Some(cond) => {
            check_method(cx, right_expr, is_equals, parent, sdk_id, -1, is_full, out);
        }
        K::Return => {
            let Some(block) = tree.parent_of(parent) else { return };
            if tree.k(block) == K::Block {
                if let Some(fun_node) = tree.parent_of(block).filter(|&u| tree.k(u) == K::Fun) {
                    if block_expressions_count(f, block) == 1 {
                        check_method(cx, right_expr, is_equals, fun_node, sdk_id, -1, is_full, out);
                    }
                }
            }
        }
        K::Condition => {
            let Some(if_node) = tree.parent_of(parent).filter(|&u| tree.k(u) == K::If) else { return };
            let Some(then_node) = tree.child(if_node, K::Then) else { return };
            let Some(first_stmt) = first_expr_in_branch(f, then_node) else { return };
            let Some(recv_node) = call_receiver_name_ref(f, first_stmt) else { return };
            let Some(fun_node) = enclosing_single_stmt_fun(f, if_node) else { return };
            check_method_with_lambda_param(cx, fun_node, recv_node, right_expr, is_equals, sdk_id, is_full, out);
        }
        K::WhenConditionExpr => {
            let Some(entry) = tree.parent_of(parent).filter(|&u| tree.k(u) == K::WhenEntry) else { return };
            let Some(when_node) = tree.parent_of(entry).filter(|&u| tree.k(u) == K::When) else { return };
            let Some(body_expr) = single_expr_in_when_entry(f, entry) else { return };
            let Some(recv_node) = call_receiver_name_ref(f, body_expr) else { return };
            let Some(fun_node) = enclosing_single_stmt_fun(f, when_node) else { return };
            check_method_with_lambda_param(cx, fun_node, recv_node, right_expr, is_equals, sdk_id, is_full, out);
        }
        _ => {}
    }
}

fn is_sdk_int_comparison(cx: &mut Typed, node: u32) -> bool {
    let f = cx.f;
    if f.tree.k(node) != K::Binary {
        return false;
    }
    if !matches!(f.op_kind(node), T::Gt | T::GtEq | T::Lt | T::LtEq | T::EqEq | T::ExclEq) {
        return false;
    }
    let Some(lhs) = f.tree.first_child(node).map(|n| psi::deparenthesize(f, n)) else { return false };
    let name_ref = match f.tree.k(lhs) {
        K::NameRef => lhs,
        K::DotQualified | K::SafeQualified => match f.tree.last_child(lhs) {
            Some(sel) if f.tree.k(sel) == K::NameRef => sel,
            _ => return false,
        },
        _ => return false,
    };
    f.text_str(name_ref).trim_matches('`') == "SDK_INT" && resolves_to_build_version_field(cx, name_ref, "SDK_INT")
}

fn is_block_stmt(k: K) -> bool {
    psi::is_expression(k) || matches!(k, K::Property | K::DestructuringDeclaration | K::Class | K::ObjectDeclaration | K::TypeAlias)
}

fn block_expressions_count(f: &KtFile, block: u32) -> usize {
    f.tree.children(block).filter(|&c| is_block_stmt(f.tree.k(c))).count()
}

fn first_expr_in_branch(f: &KtFile, then_node: u32) -> Option<u32> {
    let expr = f.tree.children(then_node).find(|&c| is_block_stmt(f.tree.k(c)))?;
    if f.tree.k(expr) == K::Block {
        let first = f.tree.children(expr).find(|&c| is_block_stmt(f.tree.k(c)))?;
        Some(psi::deparenthesize(f, first))
    } else {
        Some(psi::deparenthesize(f, expr))
    }
}

fn single_expr_in_when_entry(f: &KtFile, entry: u32) -> Option<u32> {
    let body = f.tree.children(entry).find(|&c| !matches!(f.tree.k(c), K::WhenConditionExpr | K::Else) && is_block_stmt(f.tree.k(c)))?;
    if f.tree.k(body) == K::Block {
        let mut exprs = f.tree.children(body).filter(|&c| is_block_stmt(f.tree.k(c)));
        let first = exprs.next()?;
        if exprs.next().is_some() {
            return None;
        }
        Some(psi::deparenthesize(f, first))
    } else {
        Some(psi::deparenthesize(f, body))
    }
}

fn call_receiver_name_ref(f: &KtFile, expr: u32) -> Option<u32> {
    let tree = f.tree;
    match tree.k(expr) {
        K::DotQualified | K::SafeQualified => {
            let (recv, sel) = qualified_parts(f, expr)?;
            let recv = psi::deparenthesize(f, recv);
            let sel = psi::deparenthesize(f, sel);
            if tree.k(sel) == K::Call && tree.k(recv) == K::NameRef {
                Some(recv)
            } else {
                None
            }
        }
        K::Call => {
            let callee = tree.first_child(expr)?;
            if tree.k(callee) == K::NameRef {
                Some(callee)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn enclosing_single_stmt_fun(f: &KtFile, stmt: u32) -> Option<u32> {
    let tree = f.tree;
    let curr = skip_parens_self_up(f, stmt);
    let p = tree.parent_of(curr)?;
    match tree.k(p) {
        K::Fun if f.own_token(p, T::Eq).is_some() => Some(p),
        K::Return => {
            let up = tree.parent_of(p)?;
            if tree.k(up) == K::Fun {
                Some(up)
            } else if tree.k(up) == K::Block {
                let fun_node = tree.parent_of(up).filter(|&u| tree.k(u) == K::Fun)?;
                (block_expressions_count(f, up) == 1).then_some(fun_node)
            } else {
                None
            }
        }
        K::Block => {
            let fun_node = tree.parent_of(p).filter(|&u| tree.k(u) == K::Fun)?;
            let stmts: Vec<u32> = tree.children(p).filter(|&c| is_block_stmt(tree.k(c))).collect();
            if stmts.first().copied() == Some(curr) && (stmts.len() == 1 || (stmts.len() == 2 && tree.k(psi::deparenthesize(f, stmts[1])) == K::Return)) {
                Some(fun_node)
            } else {
                None
            }
        }
        _ => None,
    }
}

fn check_method_with_lambda_param(
    cx: &mut Typed,
    fun_node: u32,
    recv_node: u32,
    right_expr: u32,
    is_equals: bool,
    sdk_id: i32,
    is_full: bool,
    out: &mut Sink,
) {
    let recv_name = cx.f.text(recv_node);
    let Val::Local(Local::Var(param_node)) = cx.sem.resolve_value(recv_node, recv_name) else {
        return;
    };
    let Some(param_idx) = psi_param_index(cx.f, fun_node, param_node) else {
        return;
    };
    let param_ty = cx.sem.type_of(recv_node);
    if !is_lambda_type(cx, &param_ty) {
        return;
    }
    check_method(cx, right_expr, is_equals, fun_node, sdk_id, param_idx, is_full, out);
}

fn psi_param_index(f: &KtFile, fun_node: u32, param_node: u32) -> Option<i32> {
    let mut idx = if psi::receiver_type(f, fun_node).is_some() { 1i32 } else { 0i32 };
    for p in psi::value_params(f, fun_node) {
        if p == param_node {
            return Some(idx);
        }
        idx += 1;
    }
    None
}

fn is_lambda_type(cx: &mut Typed, t: &crate::sem::ty::Ty) -> bool {
    let Some(fq) = ty::fq_of(t) else { return false };
    if fq == "java.lang.Runnable" || fq == "java.util.function.Function" || fq.starts_with("kotlin.Function") || fq.starts_with("kotlin.coroutines.SuspendFunction") {
        return true;
    }
    if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
        if ca.anns.iter().any(|a| &*a.fq == "java.lang.FunctionalInterface") {
            return true;
        }
    }
    let lin = cx.sem.lin(fq);
    for sup in lin.items.iter() {
        let Some(sfq) = ty::fq_of(sup) else { continue };
        if sfq == "kotlin.Function" || sfq == "java.util.function.Function" {
            return true;
        }
    }
    false
}

fn is_public_member_or_top(f: &KtFile, decl: u32) -> bool {
    let Some(p) = f.tree.parent_of(decl) else { return false };
    if !matches!(f.tree.k(p), K::File | K::ClassBody) {
        return false;
    }
    !f.has_modifier(decl, Soft::Private)
        && !f.has_modifier(decl, Soft::Protected)
        && !f.has_modifier(decl, Soft::Internal)
}

fn is_public_jvm_field(cx: &mut Typed, prop: u32) -> bool {
    let f = cx.f;
    if !is_public_member_or_top(f, prop) {
        return false;
    }
    let Some(ctx) = decl_ctx_of(cx, prop) else { return false };
    for a in f.annotations(prop) {
        if let Some(tr) = f.tree.child(a, K::TypeReference) {
            let name = f.text_str(tr).split('<').next().unwrap_or("").trim();
            if name == "JvmField" || name == "kotlin.jvm.JvmField" || ty::fq_of(&cx.sem.resolve_text(name, &ctx)) == Some("kotlin.jvm.JvmField") {
                return true;
            }
        }
    }
    false
}

fn decl_ctx_of<'a>(cx: &Typed<'_, 'a>, decl_node: u32) -> Option<Ctx<'a>> {
    let fi = cx.sem.w.file_index(cx.sem.fs.file)?;
    if let Some((di, _)) = cx.sem.fs.decls.iter().enumerate().find(|(_, d)| d.node == decl_node) {
        return Some(cx.sem.decl_ctx((fi, di as u32), false));
    }
    Some(cx.sem.decl_ctx((fi, 0), false))
}

fn has_checks_sdk_int_annotation(cx: &mut Typed, decl: u32) -> bool {
    let Some(ctx) = decl_ctx_of(cx, decl) else { return false };
    for a in cx.f.annotations(decl) {
        if let Some(tr) = cx.f.tree.child(a, K::TypeReference) {
            let name = cx.f.text_str(tr).split('<').next().unwrap_or("").trim();
            if name == CHECKS_SDK_INT_AT_LEAST || ty::fq_of(&cx.sem.resolve_text(name, &ctx)) == Some(CHECKS_SDK_INT_AT_LEAST) {
                return true;
            }
        }
    }
    false
}

fn check_field(cx: &mut Typed, right_expr: u32, is_equals: bool, field: u32, sdk_id: i32, out: &mut Sink) {
    if !is_public_jvm_field(cx, field) {
        return;
    }
    let Some(val) = eval_int_const(cx, right_expr, 0) else {
        return;
    };
    let api = if is_equals { val } else { val + 1 };
    if has_checks_sdk_int_annotation(cx, field) {
        return;
    }
    let build_code = get_build_code(cx.f, api, sdk_id, is_equals.then_some(right_expr));
    let args = if sdk_id != 0 {
        format!("api={build_code}, extension={}", get_sdk_constant(cx, sdk_id))
    } else {
        format!("api={build_code}")
    };
    let msg = format!("This field should be annotated with `ChecksSdkIntAtLeast({args})`");
    let at = cx.f.name_node(field).unwrap_or(field);
    out.fact(CANDIDATE, field, cx.f.span(at).0, msg.as_bytes(), b"", b"", 0);
}

fn check_field_alias(cx: &mut Typed, field: u32, sdk_id: i32, out: &mut Sink) {
    if !is_public_jvm_field(cx, field) || has_checks_sdk_int_annotation(cx, field) {
        return;
    }
    let ext = get_sdk_constant(cx, sdk_id);
    let msg = format!("This field should be annotated with `ChecksSdkIntAtLeast(extension={ext})`");
    let at = cx.f.name_node(field).unwrap_or(field);
    out.fact(CANDIDATE, field, cx.f.span(at).0, msg.as_bytes(), b"", b"", 0);
}

#[allow(clippy::too_many_arguments)]
fn check_method(
    cx: &mut Typed,
    right_expr: u32,
    is_equals: bool,
    method: u32,
    sdk_id: i32,
    lambda_idx: i32,
    is_full: bool,
    out: &mut Sink,
) {
    if !is_public_member_or_top(cx.f, method) {
        return;
    }
    if let Some(val) = eval_int_const(cx, right_expr, 0) {
        let api = if is_equals { val } else { val + 1 };
        if has_checks_sdk_int_annotation(cx, method) {
            return;
        }
        let build_code = get_build_code(cx.f, api, sdk_id, is_equals.then_some(right_expr));
        let mut args = format!("api={build_code}");
        if lambda_idx != -1 {
            args.push_str(&format!(", lambda={lambda_idx}"));
        }
        if sdk_id != 0 {
            args.push_str(&format!(", extension={}", get_sdk_constant(cx, sdk_id)));
        }
        let msg = format!("This method should be annotated with `@ChecksSdkIntAtLeast({args})`");
        let at = cx.f.name_node(method).unwrap_or(method);
        out.fact(CANDIDATE, method, cx.f.span(at).0, msg.as_bytes(), b"", b"", 0);
    } else if matches!(cx.f.tree.k(right_expr), K::NameRef) {
        if is_full {
            return;
        }
        let name = cx.f.text(right_expr);
        let Val::Local(Local::Var(param_node)) = cx.sem.resolve_value(right_expr, name) else {
            return;
        };
        let Some(param_idx) = psi_param_index(cx.f, method, param_node) else {
            return;
        };
        if has_checks_sdk_int_annotation(cx, method) {
            return;
        }
        let mut args = format!("parameter={param_idx}");
        if lambda_idx != -1 {
            args.push_str(&format!(", lambda={lambda_idx}"));
        }
        if sdk_id != 0 {
            args.push_str(&format!(", extension={}", get_sdk_constant(cx, sdk_id)));
        }
        let msg = format!("This method should be annotated with `@ChecksSdkIntAtLeast({args})`");
        let at = cx.f.name_node(method).unwrap_or(method);
        out.fact(CANDIDATE, method, cx.f.span(at).0, msg.as_bytes(), b"", b"", 0);
    }
}

fn get_sdk_constant(cx: &Typed, sdk_id: i32) -> String {
    if sdk_id > 0 {
        if let Some(api) = cx.api() {
            if let Some(ext) = api.extension_sdks().iter().find(|e| e.id == sdk_id as u32) {
                if let Some(r) = &ext.reference {
                    return r.to_string();
                }
            }
        }
    }
    if sdk_id <= 999_999 {
        android_version_field(sdk_id)
    } else {
        sdk_id.to_string()
    }
}

fn get_build_code(f: &KtFile, api: i32, sdk_id: i32, reference: Option<u32>) -> String {
    if let Some(r) = reference {
        if matches!(f.tree.k(r), K::NameRef | K::DotQualified | K::SafeQualified) {
            return f.text_str(r).trim().to_string();
        }
    }
    if sdk_id != 0 {
        return api.to_string();
    }
    android_version_field(api)
}

const BUILD_CODES_8_9: &[&str] = &[
    "BASE",
    "BASE_1_1",
    "CUPCAKE",
    "DONUT",
    "ECLAIR",
    "ECLAIR_0_1",
    "ECLAIR_MR1",
    "FROYO",
    "GINGERBREAD",
    "GINGERBREAD_MR1",
    "HONEYCOMB",
    "HONEYCOMB_MR1",
    "HONEYCOMB_MR2",
    "ICE_CREAM_SANDWICH",
    "ICE_CREAM_SANDWICH_MR1",
    "JELLY_BEAN",
    "JELLY_BEAN_MR1",
    "JELLY_BEAN_MR2",
    "KITKAT",
    "KITKAT_WATCH",
    "LOLLIPOP",
    "LOLLIPOP_MR1",
    "M",
    "N",
    "N_MR1",
    "O",
    "O_MR1",
    "P",
    "Q",
    "R",
    "S",
    "S_V2",
    "TIRAMISU",
    "UPSIDE_DOWN_CAKE",
    "VANILLA_ICE_CREAM",
];

fn android_version_field(api: i32) -> String {
    if let Some(code) = usize::try_from(api - 1).ok().and_then(|i| BUILD_CODES_8_9.get(i)) {
        format!("android.os.Build.VERSION_CODES.{code}")
    } else {
        api.to_string()
    }
}

fn eval_int_const(cx: &mut Typed, e: u32, depth: u32) -> Option<i32> {
    if depth > 16 {
        return None;
    }
    let f = cx.f;
    let e = psi::deparenthesize(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_i32_literal(f.text_str(e)),
        K::Prefix => {
            let op = f.op_kind(e);
            let inner = f.tree.last_child(e)?;
            let v = eval_int_const(cx, inner, depth + 1)?;
            match op {
                T::Minus => v.checked_neg(),
                T::Plus => Some(v),
                _ => None,
            }
        }
        K::Binary => {
            let lhs = eval_int_const(cx, f.tree.first_child(e)?, depth + 1)?;
            let rhs = eval_int_const(cx, f.tree.last_child(e)?, depth + 1)?;
            match f.op_kind(e) {
                T::Plus => Some(lhs.wrapping_add(rhs)),
                T::Minus => Some(lhs.wrapping_sub(rhs)),
                T::Mul => Some(lhs.wrapping_mul(rhs)),
                T::Div => (rhs != 0).then(|| lhs.wrapping_div(rhs)),
                T::Perc => (rhs != 0).then(|| lhs.wrapping_rem(rhs)),
                _ => None,
            }
        }
        K::DotQualified | K::SafeQualified => {
            let sel = f.tree.last_child(e)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let recv = f.tree.first_child(e)?;
            let name = f.text_str(sel).trim_matches('`');
            if let Some(owner_fq) = resolve_classifier_fq(cx, recv) {
                if let Some(v) = lib_int_const(cx, &owner_fq, name) {
                    return Some(v);
                }
                if let Some(crate::sem::Cls::Proj(cid)) = cx.sem.class(&owner_fq) {
                    if cx.sem.w.file_index(cx.sem.fs.file) == Some(cid.0) {
                        let fs = &cx.sem.w.files[cid.0 as usize];
                        for &c in &fs.decls[cid.1 as usize].children {
                            let cd = &fs.decls[c as usize];
                            if cd.kind == crate::sem::stub::DeclKind::Prop && &*cd.name == name {
                                return eval_int_const(cx, psi::initializer(f, cd.node)?, depth + 1);
                            }
                            if cd.kind == crate::sem::stub::DeclKind::Companion {
                                for &cc in &cd.children {
                                    let ccd = &fs.decls[cc as usize];
                                    if ccd.kind == crate::sem::stub::DeclKind::Prop && &*ccd.name == name {
                                        return eval_int_const(cx, psi::initializer(f, ccd.node)?, depth + 1);
                                    }
                                }
                            }
                        }
                    }
                }
            }
            None
        }
        K::NameRef => {
            let name = f.text(e);
            match cx.sem.resolve_value(e, name) {
                Val::Local(Local::Var(node)) if f.tree.k(node) == K::Property => {
                    eval_int_const(cx, psi::initializer(f, node)?, depth + 1)
                }
                Val::Member(mem) => {
                    if let Some(id) = mem.sig.decl {
                        if cx.sem.w.file_index(cx.sem.fs.file) == Some(id.0) {
                            let node = cx.sem.w.decl(id).node;
                            eval_int_const(cx, psi::initializer(f, node)?, depth + 1)
                        } else {
                            None
                        }
                    } else {
                        lib_int_const(cx, &mem.sig.owner, &mem.sig.name)
                    }
                }
                Val::Top(sigs) if sigs.len() == 1 => {
                    if let Some(id) = sigs[0].decl {
                        if cx.sem.w.file_index(cx.sem.fs.file) == Some(id.0) {
                            let node = cx.sem.w.decl(id).node;
                            eval_int_const(cx, psi::initializer(f, node)?, depth + 1)
                        } else {
                            None
                        }
                    } else {
                        lib_int_const(cx, &sigs[0].owner, &sigs[0].name)
                    }
                }
                Val::Unknown(_) => {
                    // Imported `android.os.Build.VERSION_CODES.*` or `VERSION_CODES.*`.
                    let name_str = std::str::from_utf8(name).ok()?;
                    for imp in android::imports(f) {
                        if !imp.star && imp.local_name() == name {
                            let path = std::str::from_utf8(imp.path).ok()?;
                            if let Some((owner, field)) = path.rsplit_once('.') {
                                return lib_int_const(cx, owner, field);
                            }
                        } else if imp.star {
                            if let Ok(pkg) = std::str::from_utf8(imp.path) {
                                if let Some(v) = lib_int_const(cx, pkg, name_str) {
                                    return Some(v);
                                }
                            }
                        }
                    }
                    None
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn lib_int_const(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<i32> {
    let lin = cx.sem.lin(owner_fq);
    for t in lin.items.iter() {
        let Some(fq) = ty::fq_of(t) else { continue };
        if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
            for m in ca.members.iter().flatten() {
                if &*m.name == name {
                    if let Some(Const::Int(v)) = m.constant {
                        return i32::try_from(v).ok();
                    }
                }
            }
        }
    }
    None
}

fn parse_i32_literal(raw: &str) -> Option<i32> {
    let raw = raw.trim();
    if raw.ends_with(['L', 'l', 'U', 'u']) {
        return None;
    }
    let clean = raw.replace('_', "");
    let v = if let Some(h) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if let Some(b) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        i64::from_str_radix(b, 2).ok()?
    } else {
        clean.parse::<i64>().ok()?
    };
    i32::try_from(v).ok()
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use crate::model::{Model, Module};
    use std::path::PathBuf;
    use std::sync::Arc;

    fn lint_cp() -> Vec<PathBuf> {
        let Some(list) = std::env::var_os("GREENLIGHT_TEST_LINT_CLASSPATH") else {
            return Vec::new();
        };
        std::fs::read_to_string(list)
            .unwrap_or_default()
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .collect()
    }

    #[test]
    fn gradle_model_kind_gates_annotate_version_check() {
        let cp = lint_cp();
        if cp.is_empty() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("greenlight-sdkint-model-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("lib/src/main/kotlin/test")).unwrap();
        std::fs::create_dir_all(dir.join("app/src/main/kotlin/test")).unwrap();
        std::fs::write(dir.join("settings.gradle.kts"), "include(\":lib\", \":app\")\n").unwrap();
        std::fs::write(dir.join("lib/build.gradle.kts"), "// no plugins block; kind comes from Model\n").unwrap();
        std::fs::write(dir.join("app/build.gradle.kts"), "// no plugins block; kind comes from Model\n").unwrap();
        std::fs::write(dir.join("lib/src/main/AndroidManifest.xml"), "<manifest package=\"test.lib\" />\n").unwrap();
        std::fs::write(dir.join("app/src/main/AndroidManifest.xml"), "<manifest package=\"test.app\" />\n").unwrap();
        let kt = "package test\nimport android.os.Build\nfun isR(): Boolean = Build.VERSION.SDK_INT >= 30\n";
        std::fs::write(dir.join("lib/src/main/kotlin/test/Checks.kt"), kt).unwrap();
        std::fs::write(dir.join("app/src/main/kotlin/test/Checks.kt"), kt).unwrap();

        let mut model = Model::default();
        model.modules = vec![
            Module {
                path: ":lib".into(),
                dir: "lib".into(),
                kind: Some("lib".into()),
                ..Default::default()
            },
            Module {
                path: ":app".into(),
                dir: "app".into(),
                kind: Some("app".into()),
                ..Default::default()
            },
        ];

        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["AnnotateVersionCheck".into()];
        cfg.detekt_enabled = false;
        cfg.classpath = cp;
        cfg.model = Some(Arc::new(model));
        let run = Engine::new(cfg).run();
        let files: Vec<&str> = run.findings.iter().map(|f| run.files[f.file as usize].rel.as_str()).collect();
        assert_eq!(files, vec!["lib/src/main/kotlin/test/Checks.kt"]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
