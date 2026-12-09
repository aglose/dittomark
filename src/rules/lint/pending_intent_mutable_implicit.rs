//! lint's `PendingIntentMutableImplicitDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PendingIntentMutableImplicitDetector.kt`.
//! Issues:
//! - MutableImplicitPendingIntent: Mutable Implicit PendingIntent is disallowed (kotlin-semantic)
//!
//! Reports `PendingIntent.{getActivity, getActivities, getBroadcast, getService}` calls when:
//! - `targetSdkVersion >= 23` (Warning with "once this app starts targeting Android 14 or above"
//!   for `23..34`; Error for `>= 34`);
//! - the flags argument has `FLAG_MUTABLE` without `FLAG_NO_CREATE` or
//!   `FLAG_ALLOW_UNSAFE_IMPLICIT_INTENT`;
//! - the `Intent` (or `Array<Intent>`) argument resolves to an implicit `Intent` (no component,
//!   no package, not escaped).

use super::intent_null_action::method_of;
use super::security::main_target_sdk;
use super::types::Typed;
use super::unsafe_implicit_intent::eval_int_const;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::{ty, Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static MUTABLE_IMPLICIT_PENDING_INTENT: RuleMeta = RuleMeta {
    id: "MutableImplicitPendingIntent",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MUTABLE_IMPLICIT_PENDING_INTENT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PENDING_INTENT: &str = "android.app.PendingIntent";
const INTENT: &str = "android.content.Intent";

const FLAG_ALLOW_UNSAFE_IMPLICIT_INTENT: i32 = 1 << 24; // 16777216
const FLAG_MUTABLE: i32 = 1 << 25; // 33554432
const FLAG_NO_CREATE: i32 = 1 << 29; // 536870912

const MSG_34_PLUS: &str = "Mutable implicit `PendingIntent` will throw an exception, follow either of these recommendations: for an existing `PendingIntent` use `FLAG_NO_CREATE` and for a new `PendingIntent` either make it immutable or make the `Intent` within explicit";
const MSG_PRE_34: &str = "Mutable implicit `PendingIntent` will throw an exception once this app starts targeting Android 14 or above, follow either of these recommendations: for an existing `PendingIntent` use `FLAG_NO_CREATE` and for a new `PendingIntent` either make it immutable or make the `Intent` within explicit";

const FINDING: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = callee_name(f, call) else {
            return;
        };
        if !matches!(name, b"getActivity" | b"getActivities" | b"getBroadcast" | b"getService") {
            return;
        }
        let args_opt = cx.for_all_callees(call, |cx, callee| {
            if callee.sig.kind != SigKind::Fun || &*callee.sig.owner != PENDING_INTENT {
                return Some(None);
            }
            let args = cx.arguments(call, callee)?;
            let intent_arg = args.iter().find(|&&(_, i)| i == 2).map(|&(e, _)| e)?;
            let flags_arg = args.iter().find(|&&(_, i)| i == 3).map(|&(e, _)| e)?;
            Some(Some((intent_arg, flags_arg)))
        });
        let Some(Some((intent_arg, flags_arg))) = args_opt else {
            return;
        };
        let Some(flags) = eval_int_const(cx, flags_arg, 0) else {
            return;
        };
        if !is_new_mutable_non_exempted(flags) {
            return;
        }
        let intent_type = intent_type_for_expr(cx, intent_arg, call, 0);
        if intent_type.is_implicit() {
            let at = call_with_receiver_offset(cx.f, call);
            out.fact(FINDING, call, at, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&MUTABLE_IMPLICIT_PENDING_INTENT) {
            return;
        }
        for fact in p.own(FINDING) {
            let Some(target) = main_target_sdk(p, fact.file) else {
                continue;
            };
            if target < 23 {
                continue;
            }
            if target < 34 {
                out.report_with(
                    &MUTABLE_IMPLICIT_PENDING_INTENT,
                    fact,
                    Some(Severity::Warning),
                    MSG_PRE_34,
                );
            } else {
                out.report(&MUTABLE_IMPLICIT_PENDING_INTENT, fact, MSG_34_PLUS);
            }
        }
    }
}

fn is_new_mutable_non_exempted(flags: i32) -> bool {
    (flags & FLAG_MUTABLE) != 0
        && (flags & FLAG_NO_CREATE) == 0
        && (flags & FLAG_ALLOW_UNSAFE_IMPLICIT_INTENT) == 0
}

fn call_with_receiver_offset(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

#[derive(Clone, Copy, Debug)]
struct IntentType {
    has_component: bool,
    has_package: bool,
    is_escaped: bool,
}

impl IntentType {
    fn implicit() -> Self {
        Self { has_component: false, has_package: false, is_escaped: false }
    }

    fn not_implicit() -> Self {
        Self { has_component: true, has_package: true, is_escaped: false }
    }

    fn explicit_component() -> Self {
        Self { has_component: true, has_package: false, is_escaped: false }
    }

    fn is_implicit(self) -> bool {
        !self.is_escaped && !self.has_component && !self.has_package
    }
}

fn intent_type_for_expr(cx: &mut Typed, expr: u32, pi_call: u32, depth: u8) -> IntentType {
    if depth > 12 {
        return IntentType::not_implicit();
    }
    let f = cx.f;
    let e = deparenthesize(f, expr);
    match f.tree.k(e) {
        K::Call => intent_type_for_call(cx, e, pi_call, depth + 1),
        K::DotQualified | K::SafeQualified => intent_type_for_qualified(cx, e, pi_call, depth + 1),
        K::NameRef => intent_type_for_simple_name(cx, e, pi_call, depth + 1),
        _ => IntentType::not_implicit(),
    }
}

fn intent_type_for_call(cx: &mut Typed, call: u32, pi_call: u32, depth: u8) -> IntentType {
    let f = cx.f;
    let Some(name) = callee_name(f, call) else {
        return IntentType::not_implicit();
    };
    if name == b"Intent" {
        let ctor_res = cx.for_all_callees(call, |_, callee| {
            if callee.sig.kind != SigKind::Ctor || &*callee.sig.owner != INTENT {
                return Some(None);
            }
            let p = &callee.sig.params;
            let explicit = (p.len() == 2
                && ty::fq_of(&p[0].ty) == Some("android.content.Context")
                && ty::fq_of(&p[1].ty) == Some("java.lang.Class"))
                || (p.len() == 4
                    && ty::fq_of(&p[0].ty) == Some("kotlin.String")
                    && ty::fq_of(&p[1].ty) == Some("android.net.Uri")
                    && ty::fq_of(&p[2].ty) == Some("android.content.Context")
                    && ty::fq_of(&p[3].ty) == Some("java.lang.Class"));
            Some(Some(explicit))
        });
        return match ctor_res {
            Some(Some(true)) => IntentType::explicit_component(),
            Some(Some(false)) => IntentType::implicit(),
            _ => IntentType::not_implicit(),
        };
    }
    if name == b"with" {
        return intent_type_for_with_scope(cx, call, pi_call, depth);
    }
    if matches!(name, b"arrayOf" | b"listOf") {
        let args: Vec<u32> = psi::value_args(f, call)
            .filter_map(|a| psi::arg_expression(f, a))
            .collect();
        let any_implicit = args
            .into_iter()
            .any(|a| intent_type_for_expr(cx, a, pi_call, depth + 1).is_implicit());
        return if any_implicit {
            IntentType::implicit()
        } else {
            IntentType::not_implicit()
        };
    }
    IntentType::not_implicit()
}

fn intent_type_for_with_scope(cx: &mut Typed, call: u32, pi_call: u32, depth: u8) -> IntentType {
    let f = cx.f;
    let mut args = psi::value_args(f, call);
    let Some(target) = args.next().and_then(|a| psi::arg_expression(f, a)) else {
        return IntentType::not_implicit();
    };
    let lambda = if let Some(a1) = args.next().and_then(|a| psi::arg_expression(f, a)) {
        if f.tree.k(a1) == K::Lambda {
            f.tree.child(a1, K::FunctionLiteral)
        } else {
            None
        }
    } else {
        f.tree
            .children(call)
            .find(|&c| f.tree.k(c) == K::LambdaArgument)
            .and_then(|l| f.tree.child(l, K::Lambda))
            .and_then(|l| f.tree.child(l, K::FunctionLiteral))
    };
    let Some(literal) = lambda else {
        return IntentType::not_implicit();
    };
    if !all_lambda_stmts_intent_calls(cx, literal, true) {
        return IntentType::not_implicit();
    }
    let mut ty = intent_type_for_expr(cx, target, pi_call, depth + 1);
    apply_lambda_mutations(cx, literal, None, &mut ty);
    ty
}

fn intent_type_for_qualified(cx: &mut Typed, q: u32, pi_call: u32, depth: u8) -> IntentType {
    let f = cx.f;
    let chain = qualified_chain(f, q);
    if chain.is_empty() {
        return IntentType::not_implicit();
    }
    // Strip `android.content.` prefix on qualified `android.content.Intent(...)`.
    let start = if chain.len() >= 3
        && f.text(chain[0]) == b"android"
        && f.text(chain[1]) == b"content"
    {
        2
    } else {
        0
    };
    let mut ty = intent_type_for_expr(cx, chain[start], pi_call, depth + 1);
    for &sel in &chain[start + 1..] {
        if ty.is_escaped {
            break;
        }
        if f.tree.k(sel) != K::Call {
            continue;
        }
        let Some(name) = callee_name(f, sel) else {
            ty.is_escaped = true;
            break;
        };
        if matches!(name, b"apply" | b"also" | b"let" | b"run") {
            let Some(literal) = scope_lambda(f, sel) else {
                return IntentType::not_implicit();
            };
            let is_this_scope = matches!(name, b"apply" | b"run");
            if matches!(name, b"let" | b"run") && !all_lambda_stmts_intent_calls(cx, literal, is_this_scope) {
                return IntentType::not_implicit();
            }
            let param = if is_this_scope {
                None
            } else {
                lambda_param(f, literal)
            };
            apply_lambda_mutations(cx, literal, param, &mut ty);
        } else {
            apply_intent_call_in_place(cx, sel, &mut ty);
        }
    }
    ty
}

fn intent_type_for_simple_name(cx: &mut Typed, name_ref: u32, pi_call: u32, depth: u8) -> IntentType {
    let f = cx.f;
    let Some(enclosing_method) = method_of(f, name_ref) else {
        return IntentType::not_implicit();
    };
    let var_name = f.text(name_ref);
    let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(name_ref, var_name) else {
        return IntentType::not_implicit();
    };
    // Must be declared in the same enclosing method.
    if method_of(f, decl) != Some(enclosing_method) {
        return IntentType::not_implicit();
    }
    // Find last assignment to this local variable before `pi_call`.
    let Some((assign_node, rhs)) = find_last_local_assignment(f, decl, var_name, pi_call) else {
        return IntentType::not_implicit();
    };
    let rhs = deparenthesize(f, rhs);

    // Handle `arrayOfNulls<Intent>(size)`.
    if f.tree.k(rhs) == K::Call && callee_name(f, rhs) == Some(b"arrayOfNulls") {
        let mut args = psi::value_args(f, rhs);
        let (Some(a0), None) = (args.next(), args.next()) else {
            return IntentType::not_implicit();
        };
        let Some(size) = psi::arg_expression(f, a0).and_then(|e| eval_int_const(cx, e, 0)) else {
            return IntentType::not_implicit();
        };
        if size <= 0 || size > 64 {
            return IntentType::not_implicit();
        }
        return analyze_intent_array_var(cx, assign_node, var_name, size as usize, pi_call, depth);
    }

    let mut ty = intent_type_for_expr(cx, rhs, pi_call, depth + 1);
    if ty.is_escaped {
        return ty;
    }

    // Track mutations and escapes of `var_name` between `assign_node` and `pi_call`.
    let start_node = f.tree.end[assign_node as usize];
    let limit_off = f.span(pi_call).0;
    let end_node = f.tree.end[enclosing_method as usize];
    let mut x = start_node;
    while x < end_node {
        if ty.is_escaped || f.span(x).0 >= limit_off {
            break;
        }
        if f.tree.k(x) == K::NameRef && f.text(x) == var_name {
            if let Some(p) = f.tree.parent_of(x) {
                match f.tree.k(p) {
                    K::DotQualified | K::SafeQualified if f.tree.first_child(p) == Some(x) => {
                        if let Some(sel) = f.tree.last_child(p) {
                            match f.tree.k(sel) {
                                K::Call => {
                                    let cname = callee_name(f, sel);
                                    if matches!(cname, Some(b"apply" | b"also" | b"let" | b"run")) {
                                        if let Some(literal) = scope_lambda(f, sel) {
                                            let param = if matches!(cname, Some(b"apply" | b"run")) {
                                                None
                                            } else {
                                                lambda_param(f, literal)
                                            };
                                            apply_lambda_mutations(cx, literal, param, &mut ty);
                                        }
                                    } else {
                                        apply_intent_call_in_place(cx, sel, &mut ty);
                                    }
                                }
                                K::NameRef => {
                                    apply_intent_prop_in_place(f, sel, p, &mut ty);
                                }
                                _ => {}
                            }
                        }
                    }
                    K::ValueArgument => {
                        if let Some(call) = f.tree.parent_of(p).and_then(|l| f.tree.parent_of(l)) {
                            if f.tree.k(call) == K::Call && !is_ignored_arg_call(cx, call, pi_call) {
                                ty.is_escaped = true;
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        x += 1;
    }
    ty
}

fn analyze_intent_array_var(
    cx: &mut Typed,
    assign_node: u32,
    var_name: &[u8],
    size: usize,
    pi_call: u32,
    depth: u8,
) -> IntentType {
    let f = cx.f;
    let Some(enclosing_method) = method_of(f, assign_node) else {
        return IntentType::not_implicit();
    };
    let mut elem_implicit = vec![false; size];
    let mut escaped = false;
    let start_node = f.tree.end[assign_node as usize];
    let limit_off = f.span(pi_call).0;
    let end_node = f.tree.end[enclosing_method as usize];

    for x in start_node..end_node {
        if escaped || f.span(x).0 >= limit_off {
            break;
        }
        if f.tree.k(x) == K::ArrayAccess {
            if let Some(recv) = f.tree.first_child(x) {
                if f.tree.k(recv) == K::NameRef && f.text(recv) == var_name {
                    if let Some(bin) = f.tree.parent_of(x) {
                        if f.tree.k(bin) == K::Binary
                            && f.tree.first_child(bin) == Some(x)
                            && f.op_kind(bin) == T::Eq
                        {
                            if let (Some(idx_expr), Some(rhs)) = (
                                f.tree.child(x, K::Indices).and_then(|c| f.tree.first_child(c)),
                                f.tree.last_child(bin),
                            ) {
                                if let Some(idx) = eval_int_const(cx, idx_expr, 0) {
                                    if idx >= 0 && (idx as usize) < size {
                                        elem_implicit[idx as usize] =
                                            intent_type_for_expr(cx, rhs, pi_call, depth + 1).is_implicit();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else if f.tree.k(x) == K::NameRef && f.text(x) == var_name {
            if let Some(p) = f.tree.parent_of(x) {
                if f.tree.k(p) == K::ValueArgument {
                    if let Some(call) = f.tree.parent_of(p).and_then(|l| f.tree.parent_of(l)) {
                        if f.tree.k(call) == K::Call && !is_ignored_arg_call(cx, call, pi_call) {
                            escaped = true;
                        }
                    }
                }
            }
        }
    }
    let any_implicit = elem_implicit.into_iter().any(|b| b);
    IntentType {
        has_component: !any_implicit,
        has_package: !any_implicit,
        is_escaped: escaped,
    }
}

fn find_last_local_assignment(f: &KtFile, decl: u32, var_name: &[u8], before_call: u32) -> Option<(u32, u32)> {
    let mut last: Option<(u32, u32)> = None;
    if f.tree.k(decl) == K::Property {
        if let Some(init) = psi::initializer(f, decl) {
            last = Some((decl, init));
        }
    }
    let limit_off = f.span(before_call).0;
    let block = f.tree.parent_of(decl)?;
    let start = f.tree.end[decl as usize];
    let end = f.tree.end[block as usize];
    for x in start..end {
        if f.span(x).0 >= limit_off {
            break;
        }
        if f.tree.k(x) == K::Binary && f.op_kind(x) == T::Eq {
            if let (Some(lhs), Some(rhs)) = (f.tree.first_child(x), f.tree.last_child(x)) {
                if f.tree.k(lhs) == K::NameRef && f.text(lhs) == var_name {
                    last = Some((x, rhs));
                }
            }
        }
    }
    last
}

fn is_ignored_arg_call(cx: &mut Typed, call: u32, pi_call: u32) -> bool {
    if call == pi_call {
        return true;
    }
    let Some(name) = callee_name(cx.f, call) else {
        return false;
    };
    if matches!(name, b"with" | b"arrayOf" | b"listOf") {
        return true;
    }
    if matches!(name, b"getActivity" | b"getActivities" | b"getBroadcast" | b"getService") {
        let is_pi = cx.for_all_callees(call, |_, callee| {
            Some(&*callee.sig.owner == PENDING_INTENT)
        });
        if is_pi == Some(true) {
            return true;
        }
    }
    false
}

fn is_intent_method_call(cx: &mut Typed, call: u32) -> bool {
    cx.for_all_callees(call, |_, callee| {
        Some(callee.sig.kind == SigKind::Fun && &*callee.sig.owner == INTENT)
    }) == Some(true)
}

fn is_first_arg_null(f: &KtFile, call: u32) -> bool {
    let Some(arg0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) else {
        return false;
    };
    f.tree.k(deparenthesize(f, arg0)) == K::Null
}

fn apply_intent_call_in_place(cx: &mut Typed, call: u32, ty: &mut IntentType) {
    let f = cx.f;
    let Some(name) = callee_name(f, call) else {
        ty.is_escaped = true;
        return;
    };
    match name {
        b"setComponent" => ty.has_component = !is_first_arg_null(f, call),
        b"setPackage" => ty.has_package = !is_first_arg_null(f, call),
        b"setClass" | b"setClassName" => ty.has_component = true,
        _ => {}
    }
    if !ty.is_escaped
        && !is_intent_method_call(cx, call)
        && !matches!(name, b"apply" | b"also" | b"let" | b"run" | b"with")
    {
        ty.is_escaped = true;
    }
}

fn apply_intent_prop_in_place(f: &KtFile, sel: u32, q: u32, ty: &mut IntentType) {
    let name = f.text_str(sel).trim_matches('`');
    if let Some(p) = f.tree.parent_of(q) {
        if f.tree.k(p) == K::Binary && f.tree.first_child(p) == Some(q) && f.op_kind(p) == T::Eq {
            let is_null = f
                .tree
                .last_child(p)
                .is_some_and(|rhs| f.tree.k(deparenthesize(f, rhs)) == K::Null);
            match name {
                "component" => ty.has_component = !is_null,
                "package" => ty.has_package = !is_null,
                _ => {}
            }
        }
    }
}

fn all_lambda_stmts_intent_calls(cx: &mut Typed, literal: u32, is_this_scope: bool) -> bool {
    let f = cx.f;
    let Some(body) = f.tree.child(literal, K::Block) else {
        return false;
    };
    let mut had_any = false;
    for stmt in f.tree.children(body) {
        had_any = true;
        let e = if f.tree.k(stmt) == K::Return {
            match f.tree.last_child(stmt) {
                Some(r) => deparenthesize(f, r),
                None => return false,
            }
        } else {
            deparenthesize(f, stmt)
        };
        match f.tree.k(e) {
            K::Call => {
                if !is_intent_method_call(cx, e) {
                    return false;
                }
            }
            K::DotQualified | K::SafeQualified => {
                let chain = qualified_chain(f, e);
                if chain.len() < 2 {
                    return false;
                }
                let head_ok = if is_this_scope {
                    f.tree.k(chain[0]) == K::This
                } else {
                    f.tree.k(chain[0]) == K::NameRef && f.text(chain[0]) == b"it"
                };
                if !head_ok {
                    return false;
                }
                for &s in &chain[1..] {
                    if f.tree.k(s) != K::Call || !is_intent_method_call(cx, s) {
                        return false;
                    }
                }
            }
            _ => return false,
        }
    }
    had_any
}

fn apply_lambda_mutations(cx: &mut Typed, literal: u32, param: Option<&[u8]>, ty: &mut IntentType) {
    let f = cx.f;
    let Some(body) = f.tree.child(literal, K::Block) else {
        return;
    };
    let end = f.tree.end[body as usize];
    for x in body + 1..end {
        if ty.is_escaped {
            break;
        }
        match f.tree.k(x) {
            K::Call => {
                let p = f.tree.parent_of(x);
                let qualified = p.is_some_and(|p| {
                    matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)
                        && f.tree.last_child(p) == Some(x)
                });
                if !qualified && param.is_none() {
                    if is_intent_method_call(cx, x) {
                        apply_intent_call_in_place(cx, x, ty);
                    }
                } else if qualified {
                    if let Some(p) = p {
                        if let Some(r) = f.tree.first_child(p) {
                            let matches_ctx = match param {
                                None => f.tree.k(r) == K::This,
                                Some(pn) => f.tree.k(r) == K::NameRef && f.text(r) == pn,
                            };
                            if matches_ctx {
                                apply_intent_call_in_place(cx, x, ty);
                            }
                        }
                    }
                }
            }
            K::NameRef => {
                let p = f.tree.parent_of(x);
                if param.is_none() {
                    let qualified = p.is_some_and(|p| {
                        matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)
                            && f.tree.last_child(p) == Some(x)
                    });
                    if !qualified {
                        let name = f.text_str(x).trim_matches('`');
                        if matches!(name, "component" | "package") {
                            if let Some(bin) = p {
                                if f.tree.k(bin) == K::Binary
                                    && f.tree.first_child(bin) == Some(x)
                                    && f.op_kind(bin) == T::Eq
                                {
                                    let is_null = f
                                        .tree
                                        .last_child(bin)
                                        .is_some_and(|rhs| f.tree.k(deparenthesize(f, rhs)) == K::Null);
                                    if name == "component" {
                                        ty.has_component = !is_null;
                                    } else {
                                        ty.has_package = !is_null;
                                    }
                                }
                            }
                        }
                    }
                } else if Some(f.text(x)) == param {
                    if let Some(p) = p {
                        if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)
                            && f.tree.first_child(p) == Some(x)
                        {
                            if let Some(sel) = f.tree.last_child(p) {
                                if f.tree.k(sel) == K::NameRef {
                                    apply_intent_prop_in_place(f, sel, p, ty);
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

fn qualified_chain(f: &KtFile, e: u32) -> Vec<u32> {
    let mut parts = Vec::new();
    let mut cur = deparenthesize(f, e);
    while matches!(f.tree.k(cur), K::DotQualified | K::SafeQualified) {
        let Some((r, s)) = qualified_parts(f, cur) else {
            break;
        };
        parts.push(s);
        cur = deparenthesize(f, r);
    }
    parts.push(cur);
    parts.reverse();
    parts
}

fn scope_lambda(f: &KtFile, call: u32) -> Option<u32> {
    if value_args(f, call).next().is_some() {
        return None;
    }
    let mut lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument);
    let (Some(arg), None) = (lambdas.next(), lambdas.next()) else {
        return None;
    };
    let lambda = f.tree.child(arg, K::Lambda)?;
    f.tree.child(lambda, K::FunctionLiteral)
}

fn lambda_param<'a>(f: &KtFile<'a>, literal: u32) -> Option<&'a [u8]> {
    match f.tree.child(literal, K::ValueParameterList) {
        None => Some(b"it"),
        Some(l) => {
            let mut ps = f.tree.children(l);
            match (ps.next(), ps.next()) {
                (Some(p), None)
                    if f.tree.k(p) == K::ValueParameter
                        && f.tree.child(p, K::DestructuringDeclaration).is_none() =>
                {
                    f.name(p)
                }
                _ => None,
            }
        }
    }
}
