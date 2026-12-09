//! lint's `NotificationTrampolineDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NotificationTrampolineDetector.kt`.
//! Issues:
//! - LaunchActivityFromNotification: Notification Launches Services or BroadcastReceivers (kotlin-semantic)
//! - NotificationTrampoline (UNPORTED): lint 8.9.0's `findClassFromLiteral` rejects Kotlin
//!   `KtLightClassForSourceDeclaration` as `PsiBinaryFile` (`FakeFileForLightClass extends
//!   ClsFileImpl`), so `NotificationTrampoline` only fires on Java receiver/service classes,
//!   which greenlight does not parse.
//!
//! Reports `androidx.core.app.NotificationCompat.Builder.{setContentIntent, setFullScreenIntent}`
//! (not `addAction`) when passed a `PendingIntent.getBroadcast` or `PendingIntent.getService`
//! whose `Intent` is implicit/uninspectable or points to a Kotlin `BroadcastReceiver`/`Service`
//! that does not launch an activity. Stays silent when the target Kotlin receiver/service calls
//! `startActivity` or `startActivities`, so greenlight will never over-report
//! `LaunchActivityFromNotification` even against newer lint versions that fix `PsiBinaryFile`.

use super::intent_null_action::method_of;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::{ty, Local, SigKind};
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static LAUNCH_ACTIVITY_FROM_NOTIFICATION: RuleMeta = RuleMeta {
    id: "LaunchActivityFromNotification",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LAUNCH_ACTIVITY_FROM_NOTIFICATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "NotificationTrampoline",
    "lint 8.9.0's findClassFromLiteral rejects Kotlin KtLightClassForSourceDeclaration as PsiBinaryFile, so NotificationTrampoline only fires on Java receiver/service classes, which greenlight does not parse",
)];

const BUILDER: &str = "androidx.core.app.NotificationCompat.Builder";
const PENDING_INTENT: &str = "android.app.PendingIntent";

const KIND_BROADCAST: u64 = 0;
const KIND_SERVICE: u64 = 1;

/// `a = class_fq`, `n = KIND_BROADCAST (onReceive) | KIND_SERVICE (onStartCommand)`.
const CLASS_STARTS_ACTIVITY: u16 = 1;
/// `a = target_class_fq (or empty)`, `n = KIND_BROADCAST | KIND_SERVICE`.
const LAUNCH_NOTIF: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        match f.tree.k(node) {
            K::Fun => check_handler_fun(cx, node, out),
            K::Call => check_builder_call(cx, node, out),
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&LAUNCH_ACTIVITY_FROM_NOTIFICATION) {
            return;
        }
        let mut starts_activity: HashSet<(&str, u64)> = HashSet::new();
        for f in p.own(CLASS_STARTS_ACTIVITY) {
            starts_activity.insert((p.str(f.a), f.n));
        }
        for fact in p.own(LAUNCH_NOTIF) {
            let target_fq = p.str(fact.a);
            if !target_fq.is_empty() && starts_activity.contains(&(target_fq, fact.n)) {
                continue;
            }
            let kind_name = if fact.n == KIND_BROADCAST {
                "BroadcastReceiver"
            } else {
                "Service"
            };
            let msg = format!(
                "Notifications should only launch a `{kind_name}` from notification actions (`addAction`)"
            );
            out.report(&LAUNCH_ACTIVITY_FROM_NOTIFICATION, fact, msg);
        }
    }
}

fn check_handler_fun(cx: &mut Typed, fun: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(name) = f.name(fun) else { return };
    let (kind, expected_params) = match name {
        b"onReceive" => (KIND_BROADCAST, 2usize),
        b"onStartCommand" => (KIND_SERVICE, 3usize),
        _ => return,
    };
    if psi::value_params(f, fun).count() != expected_params {
        return;
    }
    let Some(body) = f.tree.parent_of(fun).filter(|&b| f.tree.k(b) == K::ClassBody) else {
        return;
    };
    let Some(cls) = f.tree.parent_of(body) else {
        return;
    };
    let Some(cls_fq) = cx.sem.class_fq_of_node(cls) else {
        return;
    };
    let end = f.tree.end[fun as usize];
    let launches = (fun + 1..end).any(|x| {
        f.tree.k(x) == K::Call
            && matches!(callee_name(f, x), Some(b"startActivity" | b"startActivities"))
    });
    if launches {
        out.fact(
            CLASS_STARTS_ACTIVITY,
            fun,
            f.span(fun).0,
            cls_fq.as_bytes(),
            b"",
            b"",
            kind,
        );
    }
}

fn check_builder_call(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(name) = callee_name(f, call) else {
        return;
    };
    if !matches!(name, b"setContentIntent" | b"setFullScreenIntent") {
        return;
    }
    let arg0 = cx.for_all_callees(call, |cx, callee| {
        if callee.sig.kind != SigKind::Fun || &*callee.sig.owner != BUILDER {
            return Some(None);
        }
        let args = cx.arguments(call, callee)?;
        Some(args.iter().find(|&&(_, i)| i == 0).map(|&(e, _)| e))
    });
    let Some(Some(pi_arg)) = arg0 else {
        return;
    };
    let Some((pi_call, kind)) = find_pending_intent_call(cx, pi_arg, call, 0) else {
        return;
    };
    let target_fq = find_target_kotlin_class(cx, pi_call).unwrap_or_default();
    // Primary location is `getCallLocation(node, includeReceiver = false, includeArguments = true)`:
    // the call node itself (`setContentIntent(...)`), without the receiver chain.
    out.fact(
        LAUNCH_NOTIF,
        call,
        cx.f.span(call).0,
        target_fq.as_bytes(),
        b"",
        b"",
        kind,
    );
}

fn trampoline_kind(f: &KtFile, call: u32) -> Option<u64> {
    match callee_name(f, call)? {
        b"getBroadcast" => Some(KIND_BROADCAST),
        b"getService" => Some(KIND_SERVICE),
        _ => None,
    }
}

fn is_pending_intent_get(cx: &mut Typed, call: u32) -> Option<u64> {
    let kind = trampoline_kind(cx.f, call)?;
    let ok = cx.for_all_callees(call, |_, callee| {
        Some(callee.sig.kind == SigKind::Fun && &*callee.sig.owner == PENDING_INTENT)
    });
    (ok == Some(true)).then_some(kind)
}

fn find_pending_intent_call(cx: &mut Typed, expr: u32, before_call: u32, depth: u8) -> Option<(u32, u64)> {
    if depth > 6 {
        return None;
    }
    let f = cx.f;
    let e = deparenthesize(f, expr);
    match f.tree.k(e) {
        K::Call => {
            if let Some(kind) = is_pending_intent_get(cx, e) {
                return Some((e, kind));
            }
            // Check helper function declared in the same file.
            let decl_id = cx.for_all_callees(e, |_, callee| Some(callee.sig.decl))??;
            if cx.sem.w.file_index(cx.sem.fs.file) == Some(decl_id.0) {
                let fun_node = cx.sem.w.decl(decl_id).node;
                return find_returned_pending_intent(cx, fun_node, depth + 1);
            }
            None
        }
        K::DotQualified | K::SafeQualified => {
            let (_, sel) = qualified_parts(f, e)?;
            if f.tree.k(sel) == K::Call {
                return find_pending_intent_call(cx, sel, before_call, depth + 1);
            }
            None
        }
        K::NameRef => {
            let var_name = f.text(e);
            let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(e, var_name) else {
                return None;
            };
            let rhs = find_last_local_assignment(f, decl, var_name, before_call)?;
            let rhs = deparenthesize(f, rhs);
            let sel = unwrap_selector(f, rhs);
            if f.tree.k(sel) == K::Call {
                return is_pending_intent_get(cx, sel).map(|k| (sel, k));
            }
            None
        }
        _ => None,
    }
}

fn find_returned_pending_intent(cx: &mut Typed, fun_node: u32, depth: u8) -> Option<(u32, u64)> {
    let f = cx.f;
    let end = f.tree.end[fun_node as usize];
    let mut found = None;
    for x in fun_node + 1..end {
        if f.tree.k(x) == K::Return {
            if let Some(ret_expr) = f.tree.last_child(x) {
                if let Some(res) = find_pending_intent_call(cx, ret_expr, x, depth + 1) {
                    found = Some(res);
                }
            }
        }
    }
    found
}

/// If `pi_call` is a 4-param `PendingIntent.getBroadcast`/`getService` whose `Intent` argument
/// is a local variable assigned from `Intent(ctx, Cls::class.java)` (or 4-arg Intent ctor)
/// referring to a Kotlin project class, return that class's FQ name.
fn find_target_kotlin_class(cx: &mut Typed, pi_call: u32) -> Option<String> {
    let intent_arg = cx.for_all_callees(pi_call, |cx, callee| {
        if callee.sig.params.len() != 4 {
            return Some(None);
        }
        let args = cx.arguments(pi_call, callee)?;
        Some(args.iter().find(|&&(_, i)| i == 2).map(|&(e, _)| e))
    })??;
    let f = cx.f;
    let intent_arg = deparenthesize(f, intent_arg);
    if f.tree.k(intent_arg) != K::NameRef {
        return None;
    }
    let var_name = f.text(intent_arg);
    let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(intent_arg, var_name) else {
        return None;
    };
    let rhs = find_last_local_assignment(f, decl, var_name, pi_call)?;
    let intent_call = unwrap_selector(f, deparenthesize(f, rhs));
    if f.tree.k(intent_call) != K::Call {
        return None;
    }
    let cls_arg = cx.for_all_callees(intent_call, |cx, callee| {
        let idx = match callee.sig.params.len() {
            2 => 1,
            4 => 3,
            _ => return Some(None),
        };
        if ty::fq_of(&callee.sig.params[idx].ty) != Some("java.lang.Class") {
            return Some(None);
        }
        let args = cx.arguments(intent_call, callee)?;
        Some(args.iter().find(|&&(_, i)| i == idx).map(|&(e, _)| e))
    })??;
    class_fq_from_literal(cx, cls_arg)
}

fn class_fq_from_literal(cx: &mut Typed, expr: u32) -> Option<String> {
    let f = cx.f;
    let e = deparenthesize(f, expr);
    let cls_lit = match f.tree.k(e) {
        K::ClassLiteral => e,
        K::DotQualified => {
            let (r, s) = qualified_parts(f, e)?;
            if f.tree.k(r) == K::ClassLiteral
                && f.tree.k(s) == K::NameRef
                && matches!(f.text(s), b"java" | b"javaObjectType")
            {
                r
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let target = f.tree.first_child(cls_lit)?;
    let text = f.text_str(target).trim();
    let ctx = cx.sem.node_ctx(cls_lit);
    let t = cx.sem.resolve_text(text, &ctx);
    let fq = ty::fq_of(&t)?;
    // Only project Kotlin classes (not library binary classes).
    cx.sem.w.classifier(fq)?;
    Some(fq.to_string())
}

fn unwrap_selector(f: &KtFile, mut e: u32) -> u32 {
    loop {
        e = deparenthesize(f, e);
        if matches!(f.tree.k(e), K::DotQualified | K::SafeQualified) {
            if let Some(sel) = f.tree.last_child(e) {
                e = sel;
                continue;
            }
        }
        return e;
    }
}

fn find_last_local_assignment(f: &KtFile, decl: u32, var_name: &[u8], before_call: u32) -> Option<u32> {
    if method_of(f, decl) != method_of(f, before_call) {
        return None;
    }
    let mut last: Option<u32> = None;
    if f.tree.k(decl) == K::Property {
        if let Some(init) = psi::initializer(f, decl) {
            last = Some(init);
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
                    last = Some(rhs);
                }
            }
        }
    }
    last
}
