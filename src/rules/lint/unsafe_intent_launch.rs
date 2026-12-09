//! lint's `UnsafeIntentLaunchDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeIntentLaunchDetector.kt`.
//! Issues:
//! - UnsafeIntentLaunch: Launched Unsafe Intent (kotlin-semantic + manifest-cross)
//!
//! Tracks intents received from untrusted sources:
//! - Parameters of exported component lifecycle callbacks (`Activity.onNewIntent`/`onActivityResult`/
//!   `onActivityReenter`, `Service.onBind`/`onUnbind`/`onRebind`/`onTaskRemoved`/`onStartCommand`/
//!   `onStart`, `BroadcastReceiver.onReceive`)
//! - `Intent.getParcelableExtra`, `IntentCompat.getParcelableExtra`, `Bundle.getParcelable`,
//!   `BundleCompat.getParcelable`, `Context.getIntent` (including Kotlin synthetic `intent`),
//!   and `Intent.parseUri` when given an unparcelled string (`getStringExtra`/`getString`)
//! through local variables, method returns-self chains, and same-file helper calls (depth <= 3)
//! into system launch sinks (`Context`/`ContextCompat`, `Activity`/`ActivityCompat` launch methods,
//! `BroadcastReceiver.peekService`, `PendingIntent.get*`), suppressed for `onReceive` inside
//! protected broadcast branches and for components not exported or protected by signature permission.

use super::accessibility_scroll::{is_kotlin_scope_fn, scope_lambda_parts};
use super::relative_class_attribute::{module_namespace, note_namespace};
use super::types::{Callee, Typed};
use super::unsafe_filename::eval_string_const;
use super::unsafe_implicit_intent::eval_int_const;
use crate::kotlin::{KtFile, K, T};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::{ty, Local, SigKind};
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static UNSAFE_INTENT_LAUNCH: RuleMeta = RuleMeta {
    id: "UnsafeIntentLaunch",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSAFE_INTENT_LAUNCH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CONTEXT: &str = "android.content.Context";
const CONTEXT_COMPAT: &str = "androidx.core.content.ContextCompat";
const ACTIVITY: &str = "android.app.Activity";
const ACTIVITY_COMPAT: &str = "androidx.core.app.ActivityCompat";
const SERVICE: &str = "android.app.Service";
const BROADCAST_RECEIVER: &str = "android.content.BroadcastReceiver";
const PENDING_INTENT: &str = "android.app.PendingIntent";
const INTENT: &str = "android.content.Intent";
const INTENT_COMPAT: &str = "androidx.core.content.IntentCompat";
const BUNDLE: &str = "android.os.Bundle";
const BUNDLE_COMPAT: &str = "androidx.core.os.BundleCompat";
const INTENT_FILTER: &str = "android.content.IntentFilter";

const RECEIVER_NOT_EXPORTED: i32 = 0x4;
const MAX_CALL_DEPTH: u8 = 3;

const UNPROTECTED_MANIFEST: u16 = 1;
const UNPROTECTED_RUNTIME_COMP: u16 = 2;
const INCIDENT: u16 = 3;

const REGISTER_RECEIVER_METHODS: &[&str] = &[
    "registerReceiver",
    "registerReceiverAsUser",
    "registerReceiverForAllUsers",
];

const ACTIVITY_PARAM_METHODS: &[&str] = &["onNewIntent", "onActivityResult", "onActivityReenter"];
const SERVICE_PARAM_METHODS: &[&str] = &["onBind", "onUnbind", "onRebind", "onTaskRemoved", "onStartCommand", "onStart"];
const RECEIVER_PARAM_METHODS: &[&str] = &["onReceive"];

const ACTIVITY_INTENT_LAUNCH_METHODS: &[&str] = &[
    "createPendingResult",
    "navigateUpTo",
    "navigateUpToFromChild",
    "startActivityIfNeeded",
    "startActivityForResult",
    "startActivityFromChild",
    "startActivityFromFragment",
    "startIntentSender",
    "startIntentSenderFromChild",
    "startIntentSenderForResult",
    "startNextMatchingActivity",
    "setResult",
];

const PENDING_INTENT_LAUNCH_METHODS: &[&str] = &[
    "getActivity",
    "getBroadcast",
    "getService",
    "getForegroundService",
];

const INTENT_METHODS_RETURNS_INTENT_BUT_NOT_SELF: &[&str] = &[
    "cloneFilter",
    "getOriginalIntent",
    "getSelector",
    "getParcelableExtra",
];

static KNOWN_NORMAL_PERMISSIONS: &[&str] = &[
    "android.permission.ACCESS_LOCATION_EXTRA_COMMANDS",
    "android.permission.ACCESS_NETWORK_STATE",
    "android.permission.ACCESS_NOTIFICATION_POLICY",
    "android.permission.ACCESS_WIFI_STATE",
    "android.permission.AUTHENTICATE_ACCOUNTS",
    "android.permission.BLUETOOTH",
    "android.permission.BLUETOOTH_ADMIN",
    "android.permission.BROADCAST_STICKY",
    "android.permission.CALL_COMPANION_APP",
    "android.permission.CHANGE_NETWORK_STATE",
    "android.permission.CHANGE_WIFI_MULTICAST_STATE",
    "android.permission.CHANGE_WIFI_STATE",
    "android.permission.DELIVER_COMPANION_MESSAGES",
    "android.permission.DISABLE_KEYGUARD",
    "android.permission.EXPAND_STATUS_BAR",
    "android.permission.FLASHLIGHT",
    "android.permission.FOREGROUND_SERVICE",
    "android.permission.GET_PACKAGE_SIZE",
    "android.permission.GET_TASKS",
    "android.permission.HIDE_OVERLAY_WINDOWS",
    "android.permission.HIGH_SAMPLING_RATE_SENSORS",
    "android.permission.INTERNET",
    "android.permission.KILL_BACKGROUND_PROCESSES",
    "android.permission.MANAGE_ACCOUNTS",
    "android.permission.MANAGE_OWN_CALLS",
    "android.permission.MODIFY_AUDIO_SETTINGS",
    "android.permission.NFC",
    "android.permission.NFC_PREFERRED_PAYMENT_INFO",
    "android.permission.NFC_TRANSACTION_EVENT",
    "android.permission.PERSISTENT_ACTIVITY",
    "android.permission.QUERY_ALL_PACKAGES",
    "android.permission.READ_BASIC_PHONE_STATE",
    "android.permission.READ_INSTALL_SESSIONS",
    "android.permission.READ_NEARBY_STREAMING_POLICY",
    "android.permission.READ_PROFILE",
    "android.permission.READ_SOCIAL_STREAM",
    "android.permission.READ_SYNC_SETTINGS",
    "android.permission.READ_SYNC_STATS",
    "android.permission.READ_USER_DICTIONARY",
    "android.permission.RECEIVE_BOOT_COMPLETED",
    "android.permission.REORDER_TASKS",
    "android.permission.REQUEST_COMPANION_PROFILE_WATCH",
    "android.permission.REQUEST_COMPANION_RUN_IN_BACKGROUND",
    "android.permission.REQUEST_COMPANION_START_FOREGROUND_SERVICES_FROM_BACKGROUND",
    "android.permission.REQUEST_COMPANION_USE_DATA_IN_BACKGROUND",
    "android.permission.REQUEST_DELETE_PACKAGES",
    "android.permission.REQUEST_IGNORE_BATTERY_OPTIMIZATIONS",
    "android.permission.REQUEST_OBSERVE_COMPANION_DEVICE_PRESENCE",
    "android.permission.REQUEST_PASSWORD_COMPLEXITY",
    "android.permission.RESTART_PACKAGES",
    "android.permission.SCHEDULE_EXACT_ALARM",
    "android.permission.SET_WALLPAPER",
    "android.permission.SET_WALLPAPER_HINTS",
    "android.permission.SUBSCRIBED_FEEDS_READ",
    "android.permission.SUBSCRIBED_FEEDS_WRITE",
    "android.permission.TRANSMIT_IR",
    "android.permission.TURN_SCREEN_ON",
    "android.permission.UPDATE_PACKAGES_WITHOUT_USER_ACTION",
    "android.permission.USE_BIOMETRIC",
    "android.permission.USE_CREDENTIALS",
    "android.permission.USE_EXACT_ALARM",
    "android.permission.USE_FINGERPRINT",
    "android.permission.USE_FULL_SCREEN_INTENT",
    "android.permission.VIBRATE",
    "android.permission.WAKE_LOCK",
    "android.permission.WRITE_PROFILE",
    "android.permission.WRITE_SMS",
    "android.permission.WRITE_SOCIAL_STREAM",
    "android.permission.WRITE_SYNC_SETTINGS",
    "android.permission.WRITE_USER_DICTIONARY",
    "com.android.alarm.permission.SET_ALARM",
    "com.android.browser.permission.READ_HISTORY_BOOKMARKS",
    "com.android.browser.permission.WRITE_HISTORY_BOOKMARKS",
    "com.android.launcher.permission.INSTALL_SHORTCUT",
    "com.android.launcher.permission.UNINSTALL_SHORTCUT",
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["activity", "service", "receiver"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if !f.parent(e).is_some_and(|p| f.name(p) == b"application") {
            return;
        }
        let exported = f.attr_uri(e, ANDROID_URI, b"exported").map(|a| f.value(a));
        let is_exported = exported.as_deref() == Some(b"true")
            || (exported.as_deref().is_none_or(|v| v.is_empty())
                && f.children(e).any(|c| f.name(c) == b"intent-filter"));
        if !is_exported {
            return;
        }
        let perm = f.attr_uri(e, ANDROID_URI, b"permission").map(|a| f.value(a));
        if is_probably_protected_by_signature_permission(perm.as_deref()) {
            return;
        }
        let Some(name_attr) = f.attr_uri(e, ANDROID_URI, b"name") else {
            return;
        };
        let name = f.value(name_attr);
        if name.is_empty() {
            return;
        }
        let pkg = f.root().and_then(|r| f.attr(r, b"package")).map(|a| f.value(a)).unwrap_or_default();
        out.fact(UNPROTECTED_MANIFEST, e, f.elem(e).start, &name, &pkg, b"", 0);
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        note_namespace(f, n, out);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::ObjectLiteral, K::Call, K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        match cx.f.tree.k(node) {
            K::Class | K::ObjectDeclaration | K::ObjectLiteral => check_component_class(cx, node, out),
            K::Call => check_call_entry(cx, node, out),
            K::NameRef => check_synthetic_get_intent(cx, node, out),
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let incidents = p.own_lint_order(INCIDENT);
        if incidents.is_empty() {
            return;
        }
        let mut unprotected: HashSet<(u32, Vec<u8>)> = HashSet::new();
        for f in p.own(UNPROTECTED_MANIFEST) {
            let m = p.module(f.file);
            let pkg = Some(p.s(f.b)).filter(|b| !b.is_empty()).or_else(|| module_namespace(p, m));
            let resolved = resolve_component_name(p.s(f.a), pkg);
            unprotected.insert((m, resolved));
        }
        // In Gradle/partial-results mode, runtime-registered named receivers also count.
        if !p.modules.is_empty() {
            for f in p.own(UNPROTECTED_RUNTIME_COMP) {
                unprotected.insert((p.module(f.file), p.s(f.a).to_vec()));
            }
        }
        for inc in incidents {
            let m = p.module(inc.file);
            let cls = p.s(inc.a);
            let is_unprotected = unprotected.contains(&(m, cls.to_vec()))
                || unprotected.iter().any(|(_, c)| c.as_slice() == cls);
            if is_unprotected && !out.suppressed_at(&UNSAFE_INTENT_LAUNCH, inc) {
                let msg = format_issue_message(Some(p.str(inc.a)));
                out.report(&UNSAFE_INTENT_LAUNCH, inc, msg);
            }
        }
    }
}

fn is_probably_protected_by_signature_permission(perm: Option<&[u8]>) -> bool {
    let Some(bytes) = perm else {
        return false;
    };
    let Ok(s) = std::str::from_utf8(bytes) else {
        return false;
    };
    let s = s.trim();
    if s.is_empty() {
        return false;
    }
    KNOWN_NORMAL_PERMISSIONS.binary_search(&s).is_err()
}

fn resolve_component_name(name: &[u8], pkg: Option<&[u8]>) -> Vec<u8> {
    let class: Vec<u8> = name.iter().map(|&b| if b == b'$' { b'.' } else { b }).collect();
    if class.first() == Some(&b'.') {
        if let Some(p) = pkg {
            let mut full = p.to_vec();
            full.extend_from_slice(&class);
            return full;
        }
    }
    class
}

fn format_issue_message(incident_class: Option<&str>) -> String {
    let where_str = match incident_class {
        Some(c) if !c.trim().is_empty() => format!(" {c}"),
        _ => String::new(),
    };
    format!(
        "This intent could be coming from an untrusted source. It is later launched by an unprotected component{where_str}. You could either make the component{where_str} protected; or sanitize this intent using androidx.core.content.IntentSanitizer."
    )
}

fn check_component_class(cx: &mut Typed, node: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let is_obj_lit = tree.k(node) == K::ObjectLiteral;
    let obj = if is_obj_lit {
        tree.child(node, K::ObjectDeclaration).unwrap_or(node)
    } else {
        if tree.k(node) == K::ObjectDeclaration && tree.parent_of(node).is_some_and(|p| tree.k(p) == K::ObjectLiteral) {
            return;
        }
        if psi::is_interface(f, node) {
            return;
        }
        node
    };

    let fq = if is_obj_lit { None } else { cx.sem.class_fq_of_node(obj) };
    let extends = |cx: &mut Typed, base: &str| -> bool {
        if let Some(ref fqn) = fq {
            fqn != base && cx.is_subclass_of(fqn, base)
        } else {
            cx.class_node_is_subclass_of(obj, base)
        }
    };

    let (methods, check_protected) = if extends(cx, ACTIVITY) {
        (ACTIVITY_PARAM_METHODS, false)
    } else if extends(cx, SERVICE) {
        (SERVICE_PARAM_METHODS, false)
    } else if extends(cx, BROADCAST_RECEIVER) {
        (RECEIVER_PARAM_METHODS, true)
    } else {
        return;
    };

    let Some(body) = tree.child(obj, K::ClassBody) else {
        return;
    };
    for fun in tree.children(body).filter(|&c| tree.k(c) == K::Fun) {
        let Some(fname) = f.name(fun).and_then(|b| std::str::from_utf8(b).ok()).map(|s| s.trim_matches('`')) else {
            continue;
        };
        if !methods.contains(&fname) {
            continue;
        }
        let mut intent_param: Option<u32> = None;
        for p in psi::value_params(f, fun) {
            if let Some(tr) = tree.child(p, K::TypeReference) {
                if ty::fq_of(&cx.sem.type_of_ref(tr)) == Some(INTENT) {
                    intent_param = Some(p);
                    break;
                }
            }
        }
        let Some(param) = intent_param else {
            continue;
        };
        let Some(fun_body) = psi::body_expression(f, fun) else {
            continue;
        };
        let mut checker = Checker::new(cx, check_protected, fq.clone(), f.span(param).0);
        checker.tracked_vars.push(param);
        checker.scan(cx, fun_body);
        if checker.launched {
            emit_checker_result(cx, &checker, param, f.span(param).0, is_obj_lit.then_some(node), out);
        }
    }
}

fn check_call_entry(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(name_bytes) = psi::callee_name(f, call) else {
        return;
    };
    let Ok(name) = std::str::from_utf8(name_bytes) else {
        return;
    };
    let is_reg = REGISTER_RECEIVER_METHODS.contains(&name);
    let is_unparcel = matches!(name, "getParcelableExtra" | "getParcelable" | "getIntent" | "parseUri");
    if !is_reg && !is_unparcel {
        return;
    }

    let matches_source = match cx.callees(call) {
        Ok(callees) if !callees.is_empty() => {
            if is_reg {
                if callees.iter().all(|c| cx.is_subclass_of(&c.sig.owner, CONTEXT)) {
                    process_runtime_receiver(cx, call, &callees[0], out);
                }
                return;
            }
            callees.iter().all(|c| is_unparcelling_intent_method(cx, c))
                || callees.iter().all(|c| is_parse_unsafe_uri(cx, call, c))
        }
        _ => {
            if is_reg || name != "getParcelableExtra" {
                return;
            }
            is_qualified_on_synthetic_intent(cx, call)
        }
    };
    if !matches_source {
        return;
    }

    let root_expr = call_root_expr(f, call);
    let Some(scope_root) = enclosing_scan_root(f, root_expr) else {
        return;
    };
    let (incident_class, anon_obj) = enclosing_uclass_info(cx, call);
    let mut checker = Checker::new(cx, false, incident_class, f.span(root_expr).0);
    checker.tracked_exprs.insert(root_expr);
    checker.scan(cx, scope_root);
    if checker.launched {
        emit_checker_result(cx, &checker, root_expr, f.span(root_expr).0, anon_obj, out);
    }
}

fn check_synthetic_get_intent(cx: &mut Typed, n: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if f.text(n) != b"intent" {
        return;
    }
    let Some(p) = tree.parent_of(n) else {
        return;
    };
    match tree.k(p) {
        K::Call if tree.first_child(p) == Some(n) => return,
        K::UserType
        | K::TypeReference
        | K::ValueArgumentName
        | K::LabelQualifier
        | K::ImportDirective
        | K::PackageDirective
        | K::CallableRef
        | K::TypeConstraint => return,
        _ => {}
    }

    let is_selector = matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(n);
    let root_expr = if is_selector {
        let Some(c) = cx.getter(n) else {
            return;
        };
        if c.sig.name.as_ref() != "getIntent" || !cx.is_subclass_of(&c.sig.owner, CONTEXT) {
            return;
        }
        p
    } else {
        if !matches!(cx.sem.resolve_value(n, b"intent"), Val::Unknown(_)) {
            return;
        }
        if is_assignment_lhs(f, n) || !is_implicit_context_get_intent(cx, n) {
            return;
        }
        n
    };

    let Some(scope_root) = enclosing_scan_root(f, root_expr) else {
        return;
    };
    let (incident_class, anon_obj) = enclosing_uclass_info(cx, n);
    let mut checker = Checker::new(cx, false, incident_class, f.span(root_expr).0);
    checker.tracked_exprs.insert(root_expr);
    checker.scan(cx, scope_root);
    if checker.launched {
        emit_checker_result(cx, &checker, root_expr, f.span(root_expr).0, anon_obj, out);
    }
}

fn is_assignment_lhs(f: &KtFile, mut expr: u32) -> bool {
    while let Some(p) = f.tree.parent_of(expr) {
        if f.tree.k(p) == K::Parenthesized {
            expr = p;
            continue;
        }
        return f.tree.k(p) == K::Binary && f.tree.first_child(p) == Some(expr) && crate::sem::solve::is_assignment(f.op_kind(p));
    }
    false
}

fn is_implicit_context_get_intent(cx: &mut Typed, n: u32) -> bool {
    let t = cx.sem.this_type(n);
    if let Some(fq) = ty::fq_of(&t) {
        if cx.is_subclass_of(fq, CONTEXT) {
            let (mems, _) = cx.sem.members(&t, "getIntent");
            return mems.iter().any(|m| m.sig.kind == SigKind::Fun && m.sig.params.is_empty());
        }
        return false;
    }
    // Check anonymous/local class enclosing `n`.
    let tree = cx.f.tree;
    let mut cur = tree.parent_of(n);
    while let Some(p) = cur {
        if matches!(tree.k(p), K::Class | K::ObjectDeclaration) {
            return cx.class_node_is_subclass_of(p, ACTIVITY);
        }
        cur = tree.parent_of(p);
    }
    false
}

fn emit_checker_result(
    cx: &mut Typed,
    checker: &Checker,
    primary_node: u32,
    primary_off: u32,
    anon_obj_lit: Option<u32>,
    out: &mut Sink,
) {
    if let Some(ref ic) = checker.incident_class {
        out.fact(INCIDENT, primary_node, primary_off, ic.as_bytes(), b"", b"", 0);
    } else if let Some(obj_lit) = anon_obj_lit {
        if is_anonymous_receiver_unprotected(cx, obj_lit) {
            out.report(&UNSAFE_INTENT_LAUNCH, primary_node, primary_off, format_issue_message(None));
        }
    }
}

fn is_unparcelling_intent_method(cx: &mut Typed, callee: &Callee) -> bool {
    let sig = &callee.sig;
    if sig.kind != SigKind::Fun {
        return false;
    }
    match &*sig.name {
        "getParcelableExtra" => cx.is_subclass_of(&sig.owner, INTENT) || &*sig.owner == INTENT_COMPAT,
        "getParcelable" => cx.is_subclass_of(&sig.owner, BUNDLE) || &*sig.owner == BUNDLE_COMPAT,
        "getIntent" => cx.is_subclass_of(&sig.owner, CONTEXT),
        _ => false,
    }
}

fn is_unparcelling_string_method(cx: &mut Typed, callee: &Callee) -> bool {
    let sig = &callee.sig;
    if sig.kind != SigKind::Fun {
        return false;
    }
    match &*sig.name {
        "getStringExtra" => cx.is_subclass_of(&sig.owner, INTENT),
        "getString" => cx.is_subclass_of(&sig.owner, BUNDLE),
        _ => false,
    }
}

fn receiver_is_synthetic_intent(cx: &mut Typed, recv: u32) -> bool {
    let d = psi::deparenthesize(cx.f, recv);
    cx.f.tree.k(d) == K::NameRef
        && cx.f.text(d) == b"intent"
        && matches!(cx.sem.resolve_value(d, b"intent"), Val::Unknown(_))
        && is_implicit_context_get_intent(cx, d)
}

fn is_qualified_on_synthetic_intent(cx: &mut Typed, call: u32) -> bool {
    let f = cx.f;
    let Some(p) = f.tree.parent_of(call) else {
        return false;
    };
    matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)
        && f.tree.last_child(p) == Some(call)
        && f.tree.first_child(p).is_some_and(|r| receiver_is_synthetic_intent(cx, r))
}

fn is_parse_unsafe_uri(cx: &mut Typed, call: u32, callee: &Callee) -> bool {
    let sig = &callee.sig;
    if sig.kind != SigKind::Fun || &*sig.name != "parseUri" || &*sig.owner != INTENT {
        return false;
    }
    let f = cx.f;
    let Some(arg0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) else {
        return false;
    };
    let mut e = psi::deparenthesize(f, arg0);
    if f.tree.k(e) == K::NameRef {
        if let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(e, f.text(e)) {
            if let Some(rhs) = find_last_local_assignment(f, decl, call) {
                e = psi::deparenthesize(f, rhs);
            } else {
                return false;
            }
        } else {
            return false;
        }
    }
    let sel_call = match f.tree.k(e) {
        K::Call => e,
        K::DotQualified | K::SafeQualified => match f.tree.last_child(e) {
            Some(sel) if f.tree.k(sel) == K::Call => sel,
            _ => return false,
        },
        _ => return false,
    };
    cx.for_all_callees(sel_call, |cx, c| Some(is_unparcelling_string_method(cx, c))) == Some(true)
        || (psi::callee_name(f, sel_call) == Some(b"getStringExtra") && is_qualified_on_synthetic_intent(cx, sel_call))
}

fn process_runtime_receiver(cx: &mut Typed, call: u32, callee: &Callee, out: &mut Sink) {
    let f = cx.f;
    let Some(args) = cx.arguments(call, callee) else {
        return;
    };
    let mut recv_expr = None;
    for (expr, idx) in &args {
        if let Some(p) = callee.sig.params.get(*idx) {
            if ty::fq_of(&p.ty) == Some(BROADCAST_RECEIVER) {
                recv_expr = Some(*expr);
                break;
            }
        }
    }
    let Some(recv_expr) = recv_expr else {
        return;
    };
    if f.tree.k(psi::deparenthesize(f, recv_expr)) == K::Null {
        return;
    }
    if !is_runtime_receiver_protected(cx, call, callee) {
        if let Some(fq) = find_receiver_construction_class(cx, recv_expr, call) {
            out.fact(UNPROTECTED_RUNTIME_COMP, call, f.span(call).0, fq.as_bytes(), b"", b"", 0);
        }
    }
}

fn is_runtime_receiver_protected(cx: &mut Typed, call: u32, callee: &Callee) -> bool {
    let Some(args) = cx.arguments(call, callee) else {
        return true;
    };
    let mut flags_expr = None;
    let mut perm_expr = None;
    let mut filter_expr = None;
    for (expr, idx) in args {
        let Some(p) = callee.sig.params.get(idx) else {
            continue;
        };
        match ty::fq_of(&p.ty) {
            Some("kotlin.Int" | "java.lang.Integer") => flags_expr = Some(expr),
            Some("kotlin.String" | "java.lang.String") => perm_expr = Some(expr),
            Some(INTENT_FILTER) => filter_expr = Some(expr),
            _ => {}
        }
    }
    if let Some(fe) = flags_expr {
        if let Some(flags) = eval_int_const(cx, fe, 0) {
            if flags & RECEIVER_NOT_EXPORTED != 0 {
                return true;
            }
        }
    }
    if let Some(pe) = perm_expr {
        if let Some(perm) = eval_string_const(cx, pe, 0) {
            if is_probably_protected_by_signature_permission(Some(perm.as_bytes())) {
                return true;
            }
        }
    }
    let Some(filter) = filter_expr else {
        return true;
    };
    is_protected_intent_filter(cx, filter, call)
}

fn is_protected_intent_filter(cx: &mut Typed, filter_expr: u32, call: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let e = psi::deparenthesize(f, filter_expr);
    // Check simple local IntentFilter(...) construction (or local variable initialized with IntentFilter(...)).
    let (ctor_call, var_decl) = match tree.k(e) {
        K::Call => (e, None),
        K::NameRef => {
            let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(e, f.text(e)) else {
                return false;
            };
            let Some(rhs) = find_last_local_assignment(f, decl, call) else {
                return false;
            };
            let drhs = psi::deparenthesize(f, rhs);
            if tree.k(drhs) == K::Call {
                (drhs, Some(decl))
            } else {
                return false;
            }
        }
        _ => return false,
    };
    if cx.for_all_callees(ctor_call, |_, c| Some(&*c.sig.owner == INTENT_FILTER)) != Some(true) {
        return false;
    }
    let mut actions = Vec::new();
    if let Some(arg0) = psi::value_args(f, ctor_call).next().and_then(|a| psi::arg_expression(f, a)) {
        if let Some(s) = eval_string_const(cx, arg0, 0) {
            actions.push(s);
        }
    }
    if let Some(decl) = var_decl {
        let Some(scope_root) = enclosing_scan_root(f, call) else {
            return false;
        };
        let mut i = scope_root;
        let end = tree.end[scope_root as usize];
        while i < end {
            if tree.k(i) == K::DotQualified {
                if let Some((recv, sel)) = psi::qualified_parts(f, i) {
                    let dr = psi::deparenthesize(f, recv);
                    if tree.k(dr) == K::NameRef && matches!(cx.sem.resolve_value(dr, f.text(dr)), Val::Local(Local::Var(d)) if d == decl) {
                        if tree.k(sel) == K::Call && psi::callee_name(f, sel) == Some(b"addAction") {
                            if let Some(arg0) = psi::value_args(f, sel).next().and_then(|a| psi::arg_expression(f, a)) {
                                if let Some(s) = eval_string_const(cx, arg0, 0) {
                                    actions.push(s);
                                    i = tree.end[i as usize];
                                    continue;
                                }
                            }
                            return false;
                        }
                    }
                }
            }
            // If `decl` escapes as an argument to another call before or after `registerReceiver` (except `registerReceiver*` itself), be conservative.
            if tree.k(i) == K::NameRef && matches!(cx.sem.resolve_value(i, f.text(i)), Val::Local(Local::Var(d)) if d == decl) {
                let p = tree.parent_of(i);
                let is_recv = p.is_some_and(|p| tree.k(p) == K::DotQualified && tree.first_child(p) == Some(i));
                let is_reg_arg = p.is_some_and(|p| {
                    tree.k(p) == K::ValueArgument && tree.parent_of(p).and_then(|l| tree.parent_of(l)) == Some(call)
                });
                if !is_recv && !is_reg_arg && i != e {
                    return false;
                }
            }
            i += 1;
        }
    }
    !actions.is_empty() && actions.iter().all(|a| is_protected_broadcast(a.as_bytes()))
}

fn find_receiver_construction_class(cx: &mut Typed, expr: u32, before: u32) -> Option<String> {
    let f = cx.f;
    let mut cur = psi::deparenthesize(f, expr);
    for _ in 0..8 {
        match f.tree.k(cur) {
            K::Call => {
                let t = cx.sem.type_of(cur);
                let fq = ty::fq_of(&t)?;
                return cx.is_subclass_of(fq, BROADCAST_RECEIVER).then(|| fq.to_string());
            }
            K::DotQualified => {
                let sel = f.tree.last_child(cur)?;
                if f.tree.k(sel) == K::Call {
                    let t = cx.sem.type_of(cur);
                    let fq = ty::fq_of(&t)?;
                    return cx.is_subclass_of(fq, BROADCAST_RECEIVER).then(|| fq.to_string());
                }
                return None;
            }
            K::NameRef => {
                let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(cur, f.text(cur)) else {
                    return None;
                };
                cur = find_last_local_assignment(f, decl, before)?;
                cur = psi::deparenthesize(f, cur);
            }
            _ => return None,
        }
    }
    None
}

fn is_anonymous_receiver_unprotected(cx: &mut Typed, obj_lit: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let Some(scope_root) = enclosing_scan_root(f, obj_lit) else {
        return false;
    };
    let mut tracked_exprs = HashSet::new();
    tracked_exprs.insert(obj_lit);
    let mut tracked_vars = Vec::new();
    let mut i = scope_root;
    let end = tree.end[scope_root as usize];
    while i < end {
        let k = tree.k(i);
        match k {
            K::Property => {
                if let Some(init) = psi::initializer(f, i) {
                    if is_anon_tracked(cx, init, &tracked_exprs, &tracked_vars) {
                        tracked_vars.push(i);
                    }
                }
            }
            K::Binary if f.op_kind(i) == T::Eq => {
                if let (Some(lhs), Some(rhs)) = (tree.first_child(i), tree.last_child(i)) {
                    if is_anon_tracked(cx, rhs, &tracked_exprs, &tracked_vars) {
                        let dlhs = psi::deparenthesize(f, lhs);
                        if tree.k(dlhs) == K::NameRef {
                            if let Val::Local(Local::Var(d)) = cx.sem.resolve_value(dlhs, f.text(dlhs)) {
                                tracked_vars.push(d);
                            }
                        }
                    }
                }
            }
            K::Call => {
                if psi::callee_name(f, i).and_then(|b| std::str::from_utf8(b).ok()).is_some_and(|n| REGISTER_RECEIVER_METHODS.contains(&n)) {
                    for arg in psi::value_args(f, i) {
                        if let Some(ae) = psi::arg_expression(f, arg) {
                            if is_anon_tracked(cx, ae, &tracked_exprs, &tracked_vars) {
                                if let Ok(callees) = cx.callees(i) {
                                    if callees.iter().all(|c| cx.is_subclass_of(&c.sig.owner, CONTEXT))
                                        && !callees.is_empty()
                                        && !is_runtime_receiver_protected(cx, i, &callees[0])
                                    {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        i += 1;
    }
    false
}

fn is_anon_tracked(cx: &mut Typed, e: u32, exprs: &HashSet<u32>, vars: &[u32]) -> bool {
    let f = cx.f;
    let d = psi::deparenthesize(f, e);
    if exprs.contains(&d) {
        return true;
    }
    if f.tree.k(d) == K::NameRef {
        if let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(d, f.text(d)) {
            return vars.contains(&decl);
        }
    }
    false
}

fn find_last_local_assignment(f: &KtFile, var_decl: u32, before_node: u32) -> Option<u32> {
    let tree = f.tree;
    let name = f.name(var_decl)?;
    let block = psi::strict_parent(f, before_node, K::Block)?;
    let mut last = if tree.k(var_decl) == K::Property {
        psi::initializer(f, var_decl)
    } else {
        None
    };
    for n in block..before_node {
        if tree.k(n) == K::Binary && f.op_kind(n) == T::Eq {
            if let (Some(lhs), Some(rhs)) = (tree.first_child(n), tree.last_child(n)) {
                let dlhs = psi::deparenthesize(f, lhs);
                if tree.k(dlhs) == K::NameRef && f.text(dlhs) == name {
                    last = Some(rhs);
                }
            }
        }
    }
    last
}

fn call_root_expr(f: &KtFile, call: u32) -> u32 {
    let mut cur = call;
    if let Some(p) = f.tree.parent_of(cur) {
        if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(cur) {
            cur = p;
        }
    }
    cur
}

fn enclosing_scan_root(f: &KtFile, node: u32) -> Option<u32> {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Fun | K::SecondaryConstructor => {
                return psi::body_expression(f, p);
            }
            K::PropertyAccessor => {
                return tree.child(p, K::Block).or_else(|| psi::body_expression(f, p));
            }
            K::ClassInitializer => {
                return tree.child(p, K::Block);
            }
            K::Property if !tree.parent_of(p).is_some_and(|pp| tree.k(pp) == K::Block) => {
                if let Some(init) = psi::initializer(f, p) {
                    if node >= init && node < tree.end[init as usize] {
                        return Some(init);
                    }
                }
            }
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    None
}

fn enclosing_uclass_info(cx: &mut Typed, node: u32) -> (Option<String>, Option<u32>) {
    let f = cx.f;
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::ObjectLiteral => return (None, Some(p)),
            K::ObjectDeclaration => {
                if let Some(lit) = tree.parent_of(p).filter(|&x| tree.k(x) == K::ObjectLiteral) {
                    return (None, Some(lit));
                }
                return (cx.sem.class_fq_of_node(p), None);
            }
            K::Class => return (cx.sem.class_fq_of_node(p), None),
            _ => cur = tree.parent_of(p),
        }
    }
    (None, None)
}

struct Checker {
    tracked_vars: Vec<u32>,
    tracked_it_lambdas: Vec<u32>,
    tracked_exprs: HashSet<u32>,
    this_tracked: bool,
    launched: bool,
    returned: bool,
    check_protected_broadcast: bool,
    incident_class: Option<String>,
    primary_off: u32,
    depth: u8,
}

impl Checker {
    fn new(_cx: &Typed, check_protected_broadcast: bool, incident_class: Option<String>, primary_off: u32) -> Self {
        Self {
            tracked_vars: Vec::new(),
            tracked_it_lambdas: Vec::new(),
            tracked_exprs: HashSet::new(),
            this_tracked: false,
            launched: false,
            returned: false,
            check_protected_broadcast,
            incident_class,
            primary_off,
            depth: 0,
        }
    }

    fn scan(&mut self, cx: &mut Typed, root: u32) {
        self.scan_from(cx, root, root);
    }

    fn scan_from(&mut self, cx: &mut Typed, root: u32, start_at: u32) {
        let f = cx.f;
        let tree = f.tree;
        let end = tree.end[root as usize];
        let mut i = start_at;
        while i < end {
            let k = tree.k(i);
            match k {
                K::ObjectLiteral | K::Class | K::ObjectDeclaration | K::Fun => {
                    if i != root {
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::Property => {
                    if let Some(init) = psi::initializer(f, i) {
                        self.scan_from(cx, init, init);
                        if self.is_tracked(cx, init) && tree.child(i, K::PropertyDelegate).is_none() {
                            if !self.tracked_vars.contains(&i) {
                                self.tracked_vars.push(i);
                            }
                        }
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::Binary if f.op_kind(i) == T::Eq => {
                    if let (Some(lhs), Some(rhs)) = (tree.first_child(i), tree.last_child(i)) {
                        self.scan_from(cx, rhs, rhs);
                        let dlhs = psi::deparenthesize(f, lhs);
                        if tree.k(dlhs) == K::NameRef {
                            if let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(dlhs, f.text(dlhs)) {
                                if self.is_tracked(cx, rhs) {
                                    if !self.tracked_vars.contains(&decl) {
                                        self.tracked_vars.push(decl);
                                    }
                                } else {
                                    self.tracked_vars.retain(|&d| d != decl);
                                }
                            }
                        }
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::Return => {
                    if let Some(val) = tree.children(i).find(|&c| psi::is_expression(tree.k(c))) {
                        self.scan_from(cx, val, val);
                        if self.is_tracked(cx, val) {
                            self.returned = true;
                        }
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::DotQualified | K::SafeQualified => {
                    if let Some((recv, sel)) = psi::qualified_parts(f, i) {
                        self.scan_from(cx, recv, recv);
                        if tree.k(sel) == K::Call {
                            if self.is_tracked(cx, recv) {
                                if let Some(name) = psi::callee_name(f, sel) {
                                    if matches!(name, b"apply" | b"run" | b"also" | b"let")
                                        && is_kotlin_scope_fn(cx, sel)
                                    {
                                        if let Some((lambda, body, param)) = scope_lambda_parts(f, sel, 0) {
                                            self.scan_scope_lambda(cx, i, name, lambda, body, param);
                                            i = tree.end[i as usize];
                                            continue;
                                        }
                                    }
                                }
                                // If receiver is tracked, check returnsSelf (Intent method chaining).
                                if self.returns_self(cx, i, sel) {
                                    self.tracked_exprs.insert(i);
                                }
                            }
                            self.handle_call_args(cx, sel);
                            i = tree.end[i as usize];
                            continue;
                        }
                    }
                }
                K::Call => {
                    let parent_is_qual = tree.parent_of(i).is_some_and(|p| {
                        matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(i)
                    });
                    if !parent_is_qual {
                        self.handle_call_args(cx, i);
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn scan_scope_lambda(
        &mut self,
        cx: &mut Typed,
        call_expr: u32,
        name: &[u8],
        lambda: u32,
        body: u32,
        param: Option<u32>,
    ) {
        if matches!(name, b"apply" | b"run" | b"with") {
            let prev = self.this_tracked;
            self.this_tracked = true;
            self.scan_from(cx, body, body);
            let last_tracked = matches!(name, b"run" | b"with")
                && cx.f.tree.last_child(body).is_some_and(|e| self.is_tracked(cx, e));
            self.this_tracked = prev;
            if name == b"apply" || last_tracked {
                self.tracked_exprs.insert(call_expr);
            }
        } else {
            if let Some(p) = param {
                if !self.tracked_vars.contains(&p) {
                    self.tracked_vars.push(p);
                }
            } else if !self.tracked_it_lambdas.contains(&lambda) {
                self.tracked_it_lambdas.push(lambda);
            }
            self.scan_from(cx, body, body);
            let last_tracked = name == b"let"
                && cx.f.tree.last_child(body).is_some_and(|e| self.is_tracked(cx, e));
            if name == b"also" || last_tracked {
                self.tracked_exprs.insert(call_expr);
            }
        }
    }

    fn is_tracked(&mut self, cx: &mut Typed, e: u32) -> bool {
        let f = cx.f;
        let tree = f.tree;
        let d = psi::deparenthesize(f, e);
        if self.tracked_exprs.contains(&d) {
            return true;
        }
        match tree.k(d) {
            K::Postfix if f.op_kind(d) == T::ExclExcl => {
                tree.first_child(d).is_some_and(|c| self.is_tracked(cx, c))
            }
            K::This => self.this_tracked && tree.child(d, K::LabelQualifier).is_none(),
            K::NameRef => match cx.sem.resolve_value(d, f.text(d)) {
                Val::Local(Local::Var(decl)) => self.tracked_vars.contains(&decl),
                Val::Local(Local::It(lam)) => self.tracked_it_lambdas.contains(&lam),
                _ => false,
            },
            K::DotQualified | K::SafeQualified => {
                if let Some((recv, sel)) = psi::qualified_parts(f, d) {
                    if tree.k(sel) == K::Call && self.is_tracked(cx, recv) && self.returns_self(cx, d, sel) {
                        return true;
                    }
                }
                false
            }
            K::If => {
                let then_b = tree.child(d, K::Then);
                let else_b = tree.child(d, K::Else);
                then_b.and_then(|b| last_expr_of_branch(f, b)).is_some_and(|x| self.is_tracked(cx, x))
                    || else_b.and_then(|b| last_expr_of_branch(f, b)).is_some_and(|x| self.is_tracked(cx, x))
            }
            _ => false,
        }
    }

    fn returns_self(&mut self, cx: &mut Typed, qual: u32, call: u32) -> bool {
        let f = cx.f;
        let Some(name_b) = psi::callee_name(f, call) else {
            return false;
        };
        let Ok(name) = std::str::from_utf8(name_b) else {
            return false;
        };
        if INTENT_METHODS_RETURNS_INTENT_BUT_NOT_SELF.contains(&name) {
            return false;
        }
        // Check if the call returns `android.content.Intent` and its receiver is `android.content.Intent`.
        if let Ok(callees) = cx.callees(call) {
            return callees.iter().all(|c| {
                c.sig.member
                    && cx.is_subclass_of(&c.sig.owner, INTENT)
                    && ty::fq_of(&c.sig.ret) == Some(INTENT)
            }) && ty::fq_of(&cx.sem.type_of(qual)) == Some(INTENT);
        }
        if is_qualified_on_synthetic_intent(cx, call) {
            let intent_ty = ty::cls(INTENT);
            let (mems, _) = cx.sem.members(&intent_ty, name);
            return !mems.is_empty() && mems.iter().all(|m| m.sig.kind == SigKind::Fun && ty::fq_of(&m.sig.ret) == Some(INTENT));
        }
        false
    }

    fn handle_call_args(&mut self, cx: &mut Typed, call: u32) {
        let f = cx.f;
        let tree = f.tree;
        if psi::callee_name(f, call) == Some(b"with") && is_kotlin_scope_fn(cx, call) {
            if let Some(arg0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) {
                self.scan_from(cx, arg0, arg0);
                if self.is_tracked(cx, arg0) {
                    if let Some((lambda, body, param)) = scope_lambda_parts(f, call, 1) {
                        self.scan_scope_lambda(cx, call_root_expr(f, call), b"with", lambda, body, param);
                        return;
                    }
                }
            }
        }
        for arg in psi::value_args(f, call) {
            if let Some(ae) = psi::arg_expression(f, arg) {
                self.scan_from(cx, ae, ae);
            }
        }
        for la in tree.children(call).filter(|&c| tree.k(c) == K::LambdaArgument) {
            self.scan_from(cx, la, la);
        }
        let args: Vec<(u32, u32)> = psi::value_args(f, call)
            .filter_map(|a| psi::arg_expression(f, a).map(|ae| (a, ae)))
            .collect();
        let tracked_args: Vec<(usize, u32)> = args
            .iter()
            .enumerate()
            .filter_map(|(idx, &(_, ae))| self.is_tracked(cx, ae).then_some((idx, ae)))
            .collect();
        if tracked_args.is_empty() {
            return;
        }
        if is_intent_launched_by_system(cx, call) {
            if !self.check_protected_broadcast || !self.in_protected_broadcast_branch(cx, call) {
                self.launched = true;
            }
            return;
        }
        if self.depth > MAX_CALL_DEPTH {
            return;
        }
        let Ok(callees) = cx.callees(call) else {
            return;
        };
        if callees.len() != 1 {
            return;
        }
        let callee = &callees[0];
        let Some(fn_id) = callee.sig.decl else {
            return;
        };
        if cx.sem.w.files[fn_id.0 as usize].file != cx.sem.fs.file {
            return;
        }
        let fn_node = cx.sem.w.decl(fn_id).node;
        if fn_node >= tree.len() || tree.k(fn_node) != K::Fun {
            return;
        }
        let Some(fn_body) = psi::body_expression(f, fn_node) else {
            return;
        };
        let Some(arg_map) = cx.arguments(call, callee) else {
            return;
        };
        for &(_, ae) in &tracked_args {
            let Some(&(_, param_idx)) = arg_map.iter().find(|&&(expr, _)| expr == ae) else {
                continue;
            };
            let Some(param_node) = psi::value_params(f, fn_node).nth(param_idx) else {
                continue;
            };
            let mut sub = Checker::new(cx, false, self.incident_class.clone(), self.primary_off);
            sub.depth = self.depth + 1;
            sub.tracked_vars.push(param_node);
            sub.scan(cx, fn_body);
            if sub.launched {
                self.launched = true;
                return;
            }
            let expr_body_returned = psi::body_block(f, fn_node).is_none() && sub.is_tracked(cx, fn_body);
            if sub.returned || expr_body_returned {
                self.tracked_exprs.insert(call_root_expr(f, call));
            }
        }
    }

    fn in_protected_broadcast_branch(&mut self, cx: &mut Typed, call: u32) -> bool {
        self.in_protected_if_branch(cx, call) || self.in_protected_when_branch(cx, call)
    }

    fn in_protected_if_branch(&mut self, cx: &mut Typed, call: u32) -> bool {
        let f = cx.f;
        let tree = f.tree;
        let mut cur = tree.parent_of(call);
        let mut child = call;
        while let Some(p) = cur {
            if tree.k(p) == K::If {
                if tree.child(p, K::Then) == Some(child) {
                    if let Some(cond) = tree.first_child(p) {
                        if let Some((lhs, rhs)) = extract_equals_pair(f, cond) {
                            if (self.is_tracked_intent_action(cx, lhs) && is_protected_action_expr(cx, rhs))
                                || (self.is_tracked_intent_action(cx, rhs) && is_protected_action_expr(cx, lhs))
                            {
                                return true;
                            }
                        }
                    }
                }
            }
            child = p;
            cur = tree.parent_of(p);
        }
        false
    }

    fn in_protected_when_branch(&mut self, cx: &mut Typed, call: u32) -> bool {
        let f = cx.f;
        let tree = f.tree;
        let mut cur = tree.parent_of(call);
        while let Some(p) = cur {
            if tree.k(p) == K::WhenEntry {
                if let Some(when_node) = tree.parent_of(p).filter(|&w| tree.k(w) == K::When) {
                    let is_else = f.own_token(p, T::Else).is_some();
                    if !is_else {
                        if let Some(subject) = tree.first_child(when_node).filter(|&s| tree.k(s) != K::WhenEntry).and_then(|s| {
                            if tree.k(s) == K::Property { psi::initializer(f, s) } else { Some(s) }
                        }) {
                            if self.is_tracked_intent_action(cx, subject) {
                                // Check first condition expression in WhenEntry.
                                if let Some(cond_expr) = tree
                                    .children(p)
                                    .find(|&c| tree.k(c) == K::WhenConditionExpr)
                                    .and_then(|c| tree.first_child(c))
                                {
                                    if is_protected_action_expr(cx, cond_expr) {
                                        return true;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            cur = tree.parent_of(p);
        }
        false
    }

    fn is_tracked_intent_action(&mut self, cx: &mut Typed, expr: u32) -> bool {
        let f = cx.f;
        let tree = f.tree;
        let mut cur = psi::deparenthesize(f, expr);
        for _ in 0..6 {
            if tree.k(cur) == K::NameRef {
                if let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(cur, f.text(cur)) {
                    if let Some(rhs) = find_last_local_assignment(f, decl, cur) {
                        cur = psi::deparenthesize(f, rhs);
                        continue;
                    }
                }
                return false;
            }
            if matches!(tree.k(cur), K::DotQualified | K::SafeQualified) {
                let Some((recv, sel)) = psi::qualified_parts(f, cur) else {
                    return false;
                };
                if tree.k(sel) == K::Call {
                    if psi::callee_name(f, sel) == Some(b"getAction") && self.is_tracked(cx, recv) {
                        return true;
                    }
                    // Skip returning-context calls on action if any? No, getAction() is direct.
                    return false;
                }
                if tree.k(sel) == K::NameRef && f.text(sel) == b"action" && self.is_tracked(cx, recv) {
                    return cx.getter(sel).is_some_and(|c| &*c.sig.name == "getAction");
                }
                return false;
            }
            return false;
        }
        false
    }
}

fn last_expr_of_branch(f: &KtFile, branch: u32) -> Option<u32> {
    if f.tree.k(branch) == K::Block {
        f.tree.last_child(branch)
    } else {
        Some(branch)
    }
}

fn extract_equals_pair(f: &KtFile, cond: u32) -> Option<(u32, u32)> {
    let e = psi::deparenthesize(f, cond);
    match f.tree.k(e) {
        K::Binary if f.op_kind(e) == T::EqEq => {
            let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
            Some((kids.next()?, kids.next()?))
        }
        K::DotQualified => {
            let (recv, sel) = psi::qualified_parts(f, e)?;
            if f.tree.k(sel) == K::Call && psi::callee_name(f, sel) == Some(b"equals") {
                let arg0 = psi::value_args(f, sel).next().and_then(|a| psi::arg_expression(f, a))?;
                return Some((recv, arg0));
            }
            None
        }
        _ => None,
    }
}

fn is_protected_action_expr(cx: &mut Typed, expr: u32) -> bool {
    eval_string_const(cx, expr, 0).is_some_and(|s| is_protected_broadcast(s.as_bytes()))
}

fn is_intent_launched_by_system(cx: &mut Typed, call: u32) -> bool {
    cx.for_all_callees(call, |cx, c| {
        let sig = &c.sig;
        if sig.kind != SigKind::Fun {
            return Some(false);
        }
        let owner = &*sig.owner;
        if owner == CONTEXT || owner == CONTEXT_COMPAT {
            return Some(true);
        }
        if cx.is_subclass_of(owner, CONTEXT) {
            let ctx_ty = ty::cls(CONTEXT);
            let (mems, _) = cx.sem.members(&ctx_ty, &sig.name);
            if mems.iter().any(|m| m.sig.kind == SigKind::Fun && m.sig.flags & crate::sem::stub::flag::PRIVATE == 0) {
                return Some(true);
            }
        }
        let name = &*sig.name;
        if ACTIVITY_INTENT_LAUNCH_METHODS.contains(&name)
            && (cx.is_subclass_of(owner, ACTIVITY) || owner == ACTIVITY_COMPAT)
        {
            return Some(true);
        }
        if name == "peekService" && cx.is_subclass_of(owner, BROADCAST_RECEIVER) {
            return Some(true);
        }
        if PENDING_INTENT_LAUNCH_METHODS.contains(&name) && owner == PENDING_INTENT {
            return Some(true);
        }
        Some(false)
    }) == Some(true)
}

/// lint's `BroadcastReceiverUtils.isProtectedBroadcast`.
fn is_protected_broadcast(action: &[u8]) -> bool {
    PROTECTED_BROADCASTS.binary_search_by(|known| known.as_bytes().cmp(action)).is_ok()
}

/// The actions only the system can send, as lint lists them (copied from the platform's
/// manifests), sorted.
static PROTECTED_BROADCASTS: &[&str] = &[
    "EventConditionProvider.EVALUATE",
    "NotificationHistoryDatabase.CLEANUP",
    "NotificationManagerService.TIMEOUT",
    "ScheduleConditionProvider.EVALUATE",
    "SnoozeHelper.EVALUATE",
    "action.cne.started",
    "android.accounts.LOGIN_ACCOUNTS_CHANGED",
    "android.accounts.action.ACCOUNT_REMOVED",
    "android.accounts.action.VISIBLE_ACCOUNTS_CHANGED",
    "android.app.action.ACTION_PASSWORD_CHANGED",
    "android.app.action.ACTION_PASSWORD_EXPIRING",
    "android.app.action.ACTION_PASSWORD_FAILED",
    "android.app.action.ACTION_PASSWORD_SUCCEEDED",
    "android.app.action.AFFILIATED_PROFILE_TRANSFER_OWNERSHIP_COMPLETE",
    "android.app.action.APPLICATION_DELEGATION_SCOPES_CHANGED",
    "android.app.action.APP_BLOCK_STATE_CHANGED",
    "android.app.action.AUTOMATIC_ZEN_RULE_STATUS_CHANGED",
    "android.app.action.BUGREPORT_FAILED",
    "android.app.action.BUGREPORT_SHARE",
    "android.app.action.BUGREPORT_SHARING_DECLINED",
    "android.app.action.CHOOSE_PRIVATE_KEY_ALIAS",
    "android.app.action.CLOSE_NOTIFICATION_HANDLER_PANEL",
    "android.app.action.COMPLIANCE_ACKNOWLEDGEMENT_REQUIRED",
    "android.app.action.CONSOLIDATED_NOTIFICATION_POLICY_CHANGED",
    "android.app.action.DEVICE_ADMIN_DISABLED",
    "android.app.action.DEVICE_ADMIN_DISABLE_REQUESTED",
    "android.app.action.DEVICE_ADMIN_ENABLED",
    "android.app.action.DEVICE_OWNER_CHANGED",
    "android.app.action.DEVICE_POLICY_CONSTANTS_CHANGED",
    "android.app.action.DEVICE_POLICY_MANAGER_STATE_CHANGED",
    "android.app.action.DEVICE_POLICY_RESOURCE_UPDATED",
    "android.app.action.ENTER_CAR_MODE",
    "android.app.action.ENTER_CAR_MODE_PRIORITIZED",
    "android.app.action.ENTER_DESK_MODE",
    "android.app.action.EXIT_CAR_MODE",
    "android.app.action.EXIT_CAR_MODE_PRIORITIZED",
    "android.app.action.EXIT_DESK_MODE",
    "android.app.action.INTERRUPTION_FILTER_CHANGED",
    "android.app.action.INTERRUPTION_FILTER_CHANGED_INTERNAL",
    "android.app.action.KEYGUARD_PRIVATE_NOTIFICATIONS_CHANGED",
    "android.app.action.LOCK_TASK_ENTERING",
    "android.app.action.LOCK_TASK_EXITING",
    "android.app.action.LOST_MODE_LOCATION_UPDATE",
    "android.app.action.MANAGED_PROFILE_PROVISIONED",
    "android.app.action.MANAGED_USER_CREATED",
    "android.app.action.NETWORK_LOGS_AVAILABLE",
    "android.app.action.NEXT_ALARM_CLOCK_CHANGED",
    "android.app.action.NOTIFICATION_CHANNEL_BLOCK_STATE_CHANGED",
    "android.app.action.NOTIFICATION_CHANNEL_GROUP_BLOCK_STATE_CHANGED",
    "android.app.action.NOTIFICATION_LISTENER_ENABLED_CHANGED",
    "android.app.action.NOTIFICATION_POLICY_ACCESS_GRANTED_CHANGED",
    "android.app.action.NOTIFICATION_POLICY_CHANGED",
    "android.app.action.NOTIFY_PENDING_SYSTEM_UPDATE",
    "android.app.action.PROFILE_OWNER_CHANGED",
    "android.app.action.PROVISIONING_COMPLETED",
    "android.app.action.RESET_PROTECTION_POLICY_CHANGED",
    "android.app.action.SCHEDULE_EXACT_ALARM_PERMISSION_STATE_CHANGED",
    "android.app.action.SECURITY_LOGS_AVAILABLE",
    "android.app.action.SHOW_DEVICE_MONITORING_DIALOG",
    "android.app.action.SHOW_NEW_USER_DISCLAIMER",
    "android.app.action.STATSD_STARTED",
    "android.app.action.SYSTEM_UPDATE_POLICY_CHANGED",
    "android.app.action.TRANSFER_OWNERSHIP_COMPLETE",
    "android.app.action.USER_ADDED",
    "android.app.action.USER_REMOVED",
    "android.app.action.USER_STARTED",
    "android.app.action.USER_STOPPED",
    "android.app.action.USER_SWITCHED",
    "android.app.admin.action.DEVICE_FINANCING_STATE_CHANGED",
    "android.app.admin.action.DEVICE_POLICY_CHANGED",
    "android.app.admin.action.DEVICE_POLICY_SET_RESULT",
    "android.app.backup.intent.CLEAR",
    "android.app.backup.intent.INIT",
    "android.appwidget.action.APPWIDGET_DELETED",
    "android.appwidget.action.APPWIDGET_DISABLED",
    "android.appwidget.action.APPWIDGET_ENABLED",
    "android.appwidget.action.APPWIDGET_ENABLE_AND_UPDATE",
    "android.appwidget.action.APPWIDGET_HOST_RESTORED",
    "android.appwidget.action.APPWIDGET_RESTORED",
    "android.appwidget.action.APPWIDGET_UPDATE_OPTIONS",
    "android.bluetooth.a2dp-sink.profile.action.AUDIO_CONFIG_CHANGED",
    "android.bluetooth.a2dp-sink.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.a2dp-sink.profile.action.PLAYING_STATE_CHANGED",
    "android.bluetooth.a2dp.profile.action.ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.a2dp.profile.action.CODEC_CONFIG_CHANGED",
    "android.bluetooth.a2dp.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.a2dp.profile.action.PLAYING_STATE_CHANGED",
    "android.bluetooth.action.AUTO_ON_STATE_CHANGED",
    "android.bluetooth.action.CSIS_CONNECTION_STATE_CHANGED",
    "android.bluetooth.action.CSIS_DEVICE_AVAILABLE",
    "android.bluetooth.action.CSIS_SET_MEMBER_AVAILABLE",
    "android.bluetooth.action.HAP_CONNECTION_STATE_CHANGED",
    "android.bluetooth.action.LE_AUDIO_ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.action.LE_AUDIO_CONF_CHANGED",
    "android.bluetooth.action.LE_AUDIO_CONNECTION_STATE_CHANGED",
    "android.bluetooth.action.LE_AUDIO_GROUP_NODE_STATUS_CHANGED",
    "android.bluetooth.action.LE_AUDIO_GROUP_STATUS_CHANGED",
    "android.bluetooth.action.TETHERING_STATE_CHANGED",
    "android.bluetooth.adapter.action.BLE_ACL_CONNECTED",
    "android.bluetooth.adapter.action.BLE_ACL_DISCONNECTED",
    "android.bluetooth.adapter.action.BLE_STATE_CHANGED",
    "android.bluetooth.adapter.action.BLUETOOTH_ADDRESS_CHANGED",
    "android.bluetooth.adapter.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.adapter.action.DISCOVERY_FINISHED",
    "android.bluetooth.adapter.action.DISCOVERY_STARTED",
    "android.bluetooth.adapter.action.LOCAL_NAME_CHANGED",
    "android.bluetooth.adapter.action.SCAN_MODE_CHANGED",
    "android.bluetooth.adapter.action.STATE_CHANGED",
    "android.bluetooth.avrcp-controller.profile.action.BROWSE_CONNECTION_STATE_CHANGED",
    "android.bluetooth.avrcp-controller.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.avrcp-controller.profile.action.FOLDER_LIST",
    "android.bluetooth.avrcp-controller.profile.action.TRACK_EVENT",
    "android.bluetooth.device.action.ACL_CONNECTED",
    "android.bluetooth.device.action.ACL_DISCONNECTED",
    "android.bluetooth.device.action.ACL_DISCONNECT_REQUESTED",
    "android.bluetooth.device.action.ALIAS_CHANGED",
    "android.bluetooth.device.action.BATTERY_LEVEL_CHANGED",
    "android.bluetooth.device.action.BOND_STATE_CHANGED",
    "android.bluetooth.device.action.CLASS_CHANGED",
    "android.bluetooth.device.action.CONNECTION_ACCESS_CANCEL",
    "android.bluetooth.device.action.CONNECTION_ACCESS_REPLY",
    "android.bluetooth.device.action.CONNECTION_ACCESS_REQUEST",
    "android.bluetooth.device.action.FOUND",
    "android.bluetooth.device.action.KEY_MISSING",
    "android.bluetooth.device.action.MAS_INSTANCE",
    "android.bluetooth.device.action.NAME_CHANGED",
    "android.bluetooth.device.action.NAME_FAILED",
    "android.bluetooth.device.action.PAIRING_CANCEL",
    "android.bluetooth.device.action.PAIRING_REQUEST",
    "android.bluetooth.device.action.REMOTE_ISSUE_OCCURRED",
    "android.bluetooth.device.action.SDP_RECORD",
    "android.bluetooth.device.action.UUID",
    "android.bluetooth.devicepicker.action.DEVICE_SELECTED",
    "android.bluetooth.devicepicker.action.LAUNCH",
    "android.bluetooth.headset.action.HF_INDICATORS_VALUE_CHANGED",
    "android.bluetooth.headset.action.VENDOR_SPECIFIC_HEADSET_EVENT",
    "android.bluetooth.headset.profile.action.ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.headset.profile.action.AUDIO_STATE_CHANGED",
    "android.bluetooth.headset.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.AG_CALL_CHANGED",
    "android.bluetooth.headsetclient.profile.action.AG_EVENT",
    "android.bluetooth.headsetclient.profile.action.AUDIO_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.LAST_VTAG",
    "android.bluetooth.headsetclient.profile.action.NETWORK_SERVICE_STATE_CHANGED",
    "android.bluetooth.headsetclient.profile.action.RESULT",
    "android.bluetooth.hearingaid.profile.action.ACTIVE_DEVICE_CHANGED",
    "android.bluetooth.hearingaid.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.hearingaid.profile.action.PLAYING_STATE_CHANGED",
    "android.bluetooth.hiddevice.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.input.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.input.profile.action.HANDSHAKE",
    "android.bluetooth.input.profile.action.IDLE_TIME_CHANGED",
    "android.bluetooth.input.profile.action.PROTOCOL_MODE_CHANGED",
    "android.bluetooth.input.profile.action.REPORT",
    "android.bluetooth.input.profile.action.VIRTUAL_UNPLUG_STATUS",
    "android.bluetooth.intent.DISCOVERABLE_TIMEOUT",
    "android.bluetooth.map.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.mapmce.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_DELETED_STATUS_CHANGED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_DELIVERED_SUCCESSFULLY",
    "android.bluetooth.mapmce.profile.action.MESSAGE_READ_STATUS_CHANGED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_RECEIVED",
    "android.bluetooth.mapmce.profile.action.MESSAGE_SENT_SUCCESSFULLY",
    "android.bluetooth.pan.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.pbap.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.pbapclient.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.sap.profile.action.CONNECTION_STATE_CHANGED",
    "android.bluetooth.volume-control.profile.action.CONNECTION_STATE_CHANGED",
    "android.btopp.intent.action.ACCEPT",
    "android.btopp.intent.action.CONFIRM",
    "android.btopp.intent.action.DECLINE",
    "android.btopp.intent.action.HIDE",
    "android.btopp.intent.action.HIDE_COMPLETE",
    "android.btopp.intent.action.INCOMING_FILE_NOTIFICATION",
    "android.btopp.intent.action.LIST",
    "android.btopp.intent.action.OPEN",
    "android.btopp.intent.action.OPEN_INBOUND",
    "android.btopp.intent.action.OPEN_OUTBOUND",
    "android.btopp.intent.action.RETRY",
    "android.btopp.intent.action.STOP_HANDOVER_TRANSFER",
    "android.btopp.intent.action.TRANSFER_COMPLETE",
    "android.btopp.intent.action.USER_CONFIRMATION_TIMEOUT",
    "android.btopp.intent.action.WHITELIST_DEVICE",
    "android.companion.virtual.action.VIRTUAL_DEVICE_REMOVED",
    "android.content.action.PERMISSION_RESPONSE_RECEIVED",
    "android.content.action.REQUEST_PERMISSION",
    "android.content.jobscheduler.JOB_DEADLINE_EXPIRED",
    "android.content.jobscheduler.JOB_DELAY_EXPIRED",
    "android.content.pm.action.SESSION_COMMITTED",
    "android.content.pm.action.SESSION_UPDATED",
    "android.content.syncmanager.SYNC_ALARM",
    "android.hardware.display.action.WIFI_DISPLAY_STATUS_CHANGED",
    "android.hardware.hdmi.action.ON_ACTIVE_SOURCE_RECOVERED_DISMISS_UI",
    "android.hardware.hdmi.action.OSD_MESSAGE",
    "android.hardware.usb.action.USB_ACCESSORY_ATTACHED",
    "android.hardware.usb.action.USB_ACCESSORY_DETACHED",
    "android.hardware.usb.action.USB_ACCESSORY_HANDSHAKE",
    "android.hardware.usb.action.USB_DEVICE_ATTACHED",
    "android.hardware.usb.action.USB_DEVICE_DETACHED",
    "android.hardware.usb.action.USB_PORT_CHANGED",
    "android.hardware.usb.action.USB_PORT_COMPLIANCE_CHANGED",
    "android.hardware.usb.action.USB_STATE",
    "android.intent.action.ACTION_DEFAULT_DATA_SUBSCRIPTION_CHANGED",
    "android.intent.action.ACTION_DEFAULT_VOICE_SUBSCRIPTION_CHANGED",
    "android.intent.action.ACTION_IDLE_MAINTENANCE_END",
    "android.intent.action.ACTION_IDLE_MAINTENANCE_START",
    "android.intent.action.ACTION_MANAGED_ROAMING_IND",
    "android.intent.action.ACTION_MDN_STATE_CHANGED",
    "android.intent.action.ACTION_POWER_CONNECTED",
    "android.intent.action.ACTION_POWER_DISCONNECTED",
    "android.intent.action.ACTION_PREFERRED_ACTIVITY_CHANGED",
    "android.intent.action.ACTION_SET_RADIO_CAPABILITY_DONE",
    "android.intent.action.ACTION_SET_RADIO_CAPABILITY_FAILED",
    "android.intent.action.ACTION_SHUTDOWN",
    "android.intent.action.ACTION_UNSOL_RESPONSE_OEM_HOOK_RAW",
    "android.intent.action.ADVANCED_SETTINGS",
    "android.intent.action.AIRPLANE_MODE",
    "android.intent.action.ANR",
    "android.intent.action.ANY_DATA_STATE",
    "android.intent.action.APPLICATION_LOCALE_CHANGED",
    "android.intent.action.APPLICATION_RESTRICTIONS_CHANGED",
    "android.intent.action.BATTERY_CHANGED",
    "android.intent.action.BATTERY_LEVEL_CHANGED",
    "android.intent.action.BATTERY_LOW",
    "android.intent.action.BATTERY_OKAY",
    "android.intent.action.BOOT_COMPLETED",
    "android.intent.action.CALL",
    "android.intent.action.CALL_PRIVILEGED",
    "android.intent.action.CANCEL_ENABLE_ROLLBACK",
    "android.intent.action.CHARGING",
    "android.intent.action.CONFIGURATION_CHANGED",
    "android.intent.action.CONTENT_CHANGED",
    "android.intent.action.DATA_SMS_RECEIVED",
    "android.intent.action.DATA_STALL_DETECTED",
    "android.intent.action.DATE_CHANGED",
    "android.intent.action.DEVICE_CUSTOMIZATION_READY",
    "android.intent.action.DEVICE_LOCKED_CHANGED",
    "android.intent.action.DEVICE_STORAGE_FULL",
    "android.intent.action.DEVICE_STORAGE_LOW",
    "android.intent.action.DEVICE_STORAGE_NOT_FULL",
    "android.intent.action.DEVICE_STORAGE_OK",
    "android.intent.action.DISCHARGING",
    "android.intent.action.DISTRACTING_PACKAGES_CHANGED",
    "android.intent.action.DOCK_ACTIVE",
    "android.intent.action.DOCK_EVENT",
    "android.intent.action.DOCK_IDLE",
    "android.intent.action.DOMAINS_NEED_VERIFICATION",
    "android.intent.action.DREAMING_STARTED",
    "android.intent.action.DREAMING_STOPPED",
    "android.intent.action.DROPBOX_ENTRY_ADDED",
    "android.intent.action.DYNAMIC_SENSOR_CHANGED",
    "android.intent.action.EMERGENCY_CALLBACK_MODE_CHANGED",
    "android.intent.action.EMERGENCY_CALL_STATE_CHANGED",
    "android.intent.action.EXTERNAL_APPLICATIONS_AVAILABLE",
    "android.intent.action.EXTERNAL_APPLICATIONS_UNAVAILABLE",
    "android.intent.action.GET_RESTRICTION_ENTRIES",
    "android.intent.action.GLOBAL_BUTTON",
    "android.intent.action.HDMI_PLUGGED",
    "android.intent.action.HEADSET_PLUG",
    "android.intent.action.INCIDENT_REPORT_READY",
    "android.intent.action.INPUT_METHOD_CHANGED",
    "android.intent.action.INTENT_FILTER_NEEDS_VERIFICATION",
    "android.intent.action.LOCALE_CHANGED",
    "android.intent.action.LOCKED_BOOT_COMPLETED",
    "android.intent.action.MAIN_USER_LOCKSCREEN_KNOWLEDGE_FACTOR_CHANGED",
    "android.intent.action.MANAGED_PROFILE_ADDED",
    "android.intent.action.MANAGED_PROFILE_AVAILABLE",
    "android.intent.action.MANAGED_PROFILE_REMOVED",
    "android.intent.action.MANAGED_PROFILE_UNAVAILABLE",
    "android.intent.action.MANAGED_PROFILE_UNLOCKED",
    "android.intent.action.MASTER_CLEAR_NOTIFICATION",
    "android.intent.action.MEDIA_BAD_REMOVAL",
    "android.intent.action.MEDIA_CHECKING",
    "android.intent.action.MEDIA_EJECT",
    "android.intent.action.MEDIA_MOUNTED",
    "android.intent.action.MEDIA_NOFS",
    "android.intent.action.MEDIA_REMOVED",
    "android.intent.action.MEDIA_RESOURCE_GRANTED",
    "android.intent.action.MEDIA_SHARED",
    "android.intent.action.MEDIA_UNMOUNTABLE",
    "android.intent.action.MEDIA_UNMOUNTED",
    "android.intent.action.MEDIA_UNSHARED",
    "android.intent.action.MY_PACKAGE_REPLACED",
    "android.intent.action.MY_PACKAGE_SUSPENDED",
    "android.intent.action.MY_PACKAGE_UNSUSPENDED",
    "android.intent.action.NEW_OUTGOING_CALL",
    "android.intent.action.OVERLAY_ADDED",
    "android.intent.action.OVERLAY_CHANGED",
    "android.intent.action.OVERLAY_PRIORITY_CHANGED",
    "android.intent.action.OVERLAY_REMOVED",
    "android.intent.action.PACKAGES_SUSPENDED",
    "android.intent.action.PACKAGES_SUSPENSION_CHANGED",
    "android.intent.action.PACKAGES_UNSUSPENDED",
    "android.intent.action.PACKAGE_ADDED",
    "android.intent.action.PACKAGE_CHANGED",
    "android.intent.action.PACKAGE_DATA_CLEARED",
    "android.intent.action.PACKAGE_ENABLE_ROLLBACK",
    "android.intent.action.PACKAGE_FIRST_LAUNCH",
    "android.intent.action.PACKAGE_FULLY_LOADED",
    "android.intent.action.PACKAGE_FULLY_REMOVED",
    "android.intent.action.PACKAGE_INSTALL",
    "android.intent.action.PACKAGE_NEEDS_INTEGRITY_VERIFICATION",
    "android.intent.action.PACKAGE_NEEDS_VERIFICATION",
    "android.intent.action.PACKAGE_REMOVED",
    "android.intent.action.PACKAGE_REMOVED_INTERNAL",
    "android.intent.action.PACKAGE_REPLACED",
    "android.intent.action.PACKAGE_RESTARTED",
    "android.intent.action.PACKAGE_UNSTOPPED",
    "android.intent.action.PACKAGE_UNSUSPENDED_MANUALLY",
    "android.intent.action.PACKAGE_VERIFIED",
    "android.intent.action.PENDING_INCIDENT_REPORTS_CHANGED",
    "android.intent.action.PHONE_STATE",
    "android.intent.action.PRECISE_CALL_STATE",
    "android.intent.action.PRE_BOOT_COMPLETED",
    "android.intent.action.PROFILE_ACCESSIBLE",
    "android.intent.action.PROFILE_ADDED",
    "android.intent.action.PROFILE_AVAILABLE",
    "android.intent.action.PROFILE_INACCESSIBLE",
    "android.intent.action.PROFILE_REMOVED",
    "android.intent.action.PROFILE_UNAVAILABLE",
    "android.intent.action.PROXY_CHANGE",
    "android.intent.action.QUERY_PACKAGE_RESTART",
    "android.intent.action.RADIO_TECHNOLOGY",
    "android.intent.action.REBOOT",
    "android.intent.action.ROLLBACK_COMMITTED",
    "android.intent.action.SCREEN_OFF",
    "android.intent.action.SCREEN_ON",
    "android.intent.action.SERVICE_STATE",
    "android.intent.action.SHOW_FOREGROUND_SERVICE_MANAGER",
    "android.intent.action.SIG_STR",
    "android.intent.action.SIM_STATE_CHANGED",
    "android.intent.action.SPLIT_CONFIGURATION_CHANGED",
    "android.intent.action.SUBSCRIPTION_INFO_RECORD_ADDED",
    "android.intent.action.SUBSCRIPTION_PHONE_STATE",
    "android.intent.action.SUB_DEFAULT_CHANGED",
    "android.intent.action.THERMAL_EVENT",
    "android.intent.action.TIMEZONE_CHANGED",
    "android.intent.action.TIME_SET",
    "android.intent.action.TIME_TICK",
    "android.intent.action.TWILIGHT_CHANGED",
    "android.intent.action.UID_REMOVED",
    "android.intent.action.UNARCHIVE_PACKAGE",
    "android.intent.action.USER_ACTIVITY_NOTIFICATION",
    "android.intent.action.USER_ADDED",
    "android.intent.action.USER_BACKGROUND",
    "android.intent.action.USER_FOREGROUND",
    "android.intent.action.USER_INFO_CHANGED",
    "android.intent.action.USER_INITIALIZE",
    "android.intent.action.USER_PRESENT",
    "android.intent.action.USER_REMOVED",
    "android.intent.action.USER_STARTED",
    "android.intent.action.USER_STARTING",
    "android.intent.action.USER_STOPPED",
    "android.intent.action.USER_STOPPING",
    "android.intent.action.USER_SWITCHED",
    "android.intent.action.USER_UNLOCKED",
    "android.intent.action.WALLPAPER_CHANGED",
    "android.intent.action.internal_sim_state_changed",
    "android.internal.policy.action.BURN_IN_PROTECTION",
    "android.location.MODE_CHANGED",
    "android.location.PROVIDERS_CHANGED",
    "android.location.action.GNSS_CAPABILITIES_CHANGED",
    "android.media.ACTION_SCO_AUDIO_STATE_UPDATED",
    "android.media.AUDIO_BECOMING_NOISY",
    "android.media.INTERNAL_RINGER_MODE_CHANGED_ACTION",
    "android.media.MASTER_BALANCE_CHANGED_ACTION",
    "android.media.MASTER_MONO_CHANGED_ACTION",
    "android.media.MASTER_MUTE_CHANGED_ACTION",
    "android.media.MASTER_VOLUME_CHANGED_ACTION",
    "android.media.RINGER_MODE_CHANGED",
    "android.media.SCO_AUDIO_STATE_CHANGED",
    "android.media.STREAM_DEVICES_CHANGED_ACTION",
    "android.media.STREAM_MUTE_CHANGED_ACTION",
    "android.media.VIBRATE_SETTING_CHANGED",
    "android.media.VOLUME_CHANGED_ACTION",
    "android.media.action.HDMI_AUDIO_PLUG",
    "android.media.action.MICROPHONE_MUTE_CHANGED",
    "android.media.action.SPEAKERPHONE_STATE_CHANGED",
    "android.media.tv.action.CHANNEL_BROWSABLE_REQUESTED",
    "android.media.tv.action.PARENTAL_CONTROLS_ENABLED_CHANGED",
    "android.media.tv.action.PREVIEW_PROGRAM_ADDED_TO_WATCH_NEXT",
    "android.media.tv.action.PREVIEW_PROGRAM_BROWSABLE_DISABLED",
    "android.media.tv.action.WATCH_NEXT_PROGRAM_BROWSABLE_DISABLED",
    "android.net.ConnectivityService.action.PKT_CNT_SAMPLE_INTERVAL_ELAPSED",
    "android.net.action.CLEAR_DNS_CACHE",
    "android.net.conn.BACKGROUND_DATA_SETTING_CHANGED",
    "android.net.conn.CAPTIVE_PORTAL",
    "android.net.conn.CAPTIVE_PORTAL_TEST_COMPLETED",
    "android.net.conn.CONNECTIVITY_CHANGE",
    "android.net.conn.CONNECTIVITY_CHANGE_IMMEDIATE",
    "android.net.conn.CONNECTIVITY_CHANGE_SUPL",
    "android.net.conn.DATA_ACTIVITY_CHANGE",
    "android.net.conn.INET_CONDITION_ACTION",
    "android.net.conn.NETWORK_CONDITIONS_MEASURED",
    "android.net.conn.RESTRICT_BACKGROUND_CHANGED",
    "android.net.conn.TETHER_STATE_CHANGED",
    "android.net.nsd.STATE_CHANGED",
    "android.net.proxy.PAC_REFRESH",
    "android.net.scoring.SCORER_CHANGED",
    "android.net.scoring.SCORE_NETWORKS",
    "android.net.sip.SIP_SERVICE_UP",
    "android.net.sip.action.SIP_CALL_OPTION_CHANGED",
    "android.net.sip.action.SIP_INCOMING_CALL",
    "android.net.sip.action.SIP_REMOVE_PROFILE",
    "android.net.sip.action.SIP_SERVICE_UP",
    "android.net.sip.action.START_SIP",
    "android.net.wifi.CONFIGURED_NETWORKS_CHANGE",
    "android.net.wifi.LINK_CONFIGURATION_CHANGED",
    "android.net.wifi.PASSPOINT_ICON_RECEIVED",
    "android.net.wifi.RSSI_CHANGED",
    "android.net.wifi.SCAN_RESULTS",
    "android.net.wifi.STATE_CHANGE",
    "android.net.wifi.WIFI_AP_STATE_CHANGED",
    "android.net.wifi.WIFI_CREDENTIAL_CHANGED",
    "android.net.wifi.WIFI_STATE_CHANGED",
    "android.net.wifi.action.NETWORK_SETTINGS_RESET",
    "android.net.wifi.action.PASSPOINT_DEAUTH_IMMINENT",
    "android.net.wifi.action.PASSPOINT_ICON",
    "android.net.wifi.action.PASSPOINT_LAUNCH_OSU_VIEW",
    "android.net.wifi.action.PASSPOINT_OSU_PROVIDERS_LIST",
    "android.net.wifi.action.PASSPOINT_SUBSCRIPTION_REMEDIATION",
    "android.net.wifi.action.REFRESH_USER_PROVISIONING",
    "android.net.wifi.action.WIFI_NETWORK_SUGGESTION_POST_CONNECTION",
    "android.net.wifi.action.WIFI_SCAN_AVAILABILITY_CHANGED",
    "android.net.wifi.aware.action.WIFI_AWARE_RESOURCE_CHANGED",
    "android.net.wifi.aware.action.WIFI_AWARE_STATE_CHANGED",
    "android.net.wifi.p2p.CONNECTION_STATE_CHANGE",
    "android.net.wifi.p2p.DISCOVERY_STATE_CHANGE",
    "android.net.wifi.p2p.PEERS_CHANGED",
    "android.net.wifi.p2p.STATE_CHANGED",
    "android.net.wifi.p2p.THIS_DEVICE_CHANGED",
    "android.net.wifi.p2p.action.WIFI_P2P_PERSISTENT_GROUPS_CHANGED",
    "android.net.wifi.rtt.action.WIFI_RTT_STATE_CHANGED",
    "android.net.wifi.supplicant.CONNECTION_CHANGE",
    "android.net.wifi.supplicant.STATE_CHANGE",
    "android.nfc.action.ADAPTER_STATE_CHANGED",
    "android.nfc.action.PREFERRED_PAYMENT_CHANGED",
    "android.nfc.action.REQUIRE_UNLOCK_FOR_NFC",
    "android.nfc.action.TRANSACTION_DETECTED",
    "android.nfc.handover.intent.action.HANDOVER_SEND",
    "android.nfc.handover.intent.action.HANDOVER_SEND_MULTIPLE",
    "android.nfc.handover.intent.action.HANDOVER_STARTED",
    "android.nfc.handover.intent.action.TRANSFER_DONE",
    "android.nfc.handover.intent.action.TRANSFER_PROGRESS",
    "android.os.UpdateLock.UPDATE_LOCK_CHANGED",
    "android.os.action.ACTION_EFFECTS_SUPPRESSOR_CHANGED",
    "android.os.action.CHARGING",
    "android.os.action.DEVICE_IDLE_MODE_CHANGED",
    "android.os.action.DISCHARGING",
    "android.os.action.ENHANCED_DISCHARGE_PREDICTION_CHANGED",
    "android.os.action.LIGHT_DEVICE_IDLE_MODE_CHANGED",
    "android.os.action.LOW_POWER_STANDBY_ENABLED_CHANGED",
    "android.os.action.LOW_POWER_STANDBY_POLICY_CHANGED",
    "android.os.action.LOW_POWER_STANDBY_PORTS_CHANGED",
    "android.os.action.POWER_SAVE_MODE_CHANGED",
    "android.os.action.POWER_SAVE_MODE_CHANGED_INTERNAL",
    "android.os.action.POWER_SAVE_TEMP_WHITELIST_CHANGED",
    "android.os.action.POWER_SAVE_WHITELIST_CHANGED",
    "android.os.action.SCREEN_BRIGHTNESS_BOOST_CHANGED",
    "android.os.action.SETTING_RESTORED",
    "android.os.action.USER_RESTRICTIONS_CHANGED",
    "android.os.storage.action.DISK_SCANNED",
    "android.os.storage.action.VOLUME_STATE_CHANGED",
    "android.permission.CLEAR_APP_GRANTED_URI_PERMISSIONS",
    "android.permission.GET_APP_GRANTED_URI_PERMISSIONS",
    "android.provider.Telephony.MMS_DOWNLOADED",
    "android.provider.Telephony.SECRET_CODE",
    "android.provider.Telephony.SIM_FULL",
    "android.provider.Telephony.SMS_CB_RECEIVED",
    "android.provider.Telephony.SMS_DELIVER",
    "android.provider.Telephony.SMS_RECEIVED",
    "android.provider.Telephony.SMS_REJECTED",
    "android.provider.Telephony.SMS_SERVICE_CATEGORY_PROGRAM_DATA_RECEIVED",
    "android.provider.Telephony.WAP_PUSH_DELIVER",
    "android.provider.Telephony.WAP_PUSH_RECEIVED",
    "android.provider.action.DEFAULT_SMS_PACKAGE_CHANGED",
    "android.provider.action.DEFAULT_SMS_PACKAGE_CHANGED_INTERNAL",
    "android.provider.action.SMS_EMERGENCY_CB_RECEIVED",
    "android.provider.action.SMS_MMS_DB_CREATED",
    "android.provider.action.SMS_MMS_DB_LOST",
    "android.safetycenter.action.REFRESH_SAFETY_SOURCES",
    "android.safetycenter.action.SAFETY_CENTER_ENABLED_CHANGED",
    "android.scheduling.action.REBOOT_READY",
    "android.se.omapi.action.SECURE_ELEMENT_STATE_CHANGED",
    "android.search.action.SEARCHABLES_CHANGED",
    "android.security.STORAGE_CHANGED",
    "android.security.action.KEYCHAIN_CHANGED",
    "android.security.action.KEY_ACCESS_CHANGED",
    "android.security.action.TRUST_STORE_CHANGED",
    "android.server.notification.action.DISABLE_NAS",
    "android.server.notification.action.ENABLE_NAS",
    "android.server.notification.action.LEARNMORE_NAS",
    "android.service.autofill.action.DELAYED_FILL",
    "android.settings.action.GRAYSCALE_CHANGED",
    "android.telecom.action.CURRENT_TTY_MODE_CHANGED",
    "android.telecom.action.DEFAULT_DIALER_CHANGED",
    "android.telecom.action.NUISANCE_CALL_STATUS_CHANGED",
    "android.telecom.action.PHONE_ACCOUNT_REGISTERED",
    "android.telecom.action.PHONE_ACCOUNT_UNREGISTERED",
    "android.telecom.action.POST_CALL",
    "android.telecom.action.SHOW_MISSED_CALLS_NOTIFICATION",
    "android.telephony.action.ANOMALY_REPORTED",
    "android.telephony.action.CARRIER_CONFIG_CHANGED",
    "android.telephony.action.CARRIER_SIGNAL_DEFAULT_NETWORK_AVAILABLE",
    "android.telephony.action.CARRIER_SIGNAL_PCO_VALUE",
    "android.telephony.action.CARRIER_SIGNAL_REDIRECTED",
    "android.telephony.action.CARRIER_SIGNAL_REQUEST_NETWORK_FAILED",
    "android.telephony.action.CARRIER_SIGNAL_RESET",
    "android.telephony.action.DEFAULT_SMS_SUBSCRIPTION_CHANGED",
    "android.telephony.action.DEFAULT_SUBSCRIPTION_CHANGED",
    "android.telephony.action.MULTI_SIM_CONFIG_CHANGED",
    "android.telephony.action.NETWORK_COUNTRY_CHANGED",
    "android.telephony.action.PRIMARY_SUBSCRIPTION_LIST_CHANGED",
    "android.telephony.action.SECRET_CODE",
    "android.telephony.action.SERVICE_PROVIDERS_UPDATED",
    "android.telephony.action.SHOW_NOTICE_ECM_BLOCK_OTHERS",
    "android.telephony.action.SHOW_VOICEMAIL_NOTIFICATION",
    "android.telephony.action.SIM_APPLICATION_STATE_CHANGED",
    "android.telephony.action.SIM_CARD_STATE_CHANGED",
    "android.telephony.action.SIM_SLOT_STATUS_CHANGED",
    "android.telephony.action.SUBSCRIPTION_CARRIER_IDENTITY_CHANGED",
    "android.telephony.action.SUBSCRIPTION_PLANS_CHANGED",
    "android.telephony.action.SUBSCRIPTION_SPECIFIC_CARRIER_IDENTITY_CHANGED",
    "android.telephony.action.TOGGLE_PROVISION",
    "android.telephony.euicc.action.OTA_STATUS_CHANGED",
    "android.telephony.ims.action.RCS_SINGLE_REGISTRATION_CAPABILITY_UPDATE",
    "android.telephony.ims.action.WFC_IMS_REGISTRATION_ERROR",
    "com.android.bluetooth.BluetoothMapContentObserver.action.MESSAGE_DELIVERY",
    "com.android.bluetooth.BluetoothMapContentObserver.action.MESSAGE_SENT",
    "com.android.bluetooth.btservice.action.ALARM_WAKEUP",
    "com.android.bluetooth.gatt.REFRESH_BATCHED_SCAN",
    "com.android.bluetooth.map.USER_CONFIRM_TIMEOUT",
    "com.android.bluetooth.pbap.authcancelled",
    "com.android.bluetooth.pbap.authchall",
    "com.android.bluetooth.pbap.authresponse",
    "com.android.bluetooth.pbap.userconfirmtimeout",
    "com.android.bluetooth.sap.USER_CONFIRM_TIMEOUT",
    "com.android.bluetooth.sap.action.DISCONNECT_ACTION",
    "com.android.cellbroadcastreceiver.GET_LATEST_CB_AREA_INFO",
    "com.android.content.pm.action.CAN_INTERACT_ACROSS_PROFILES_CHANGED",
    "com.android.ims.ACTION_PRESENCE_CHANGED",
    "com.android.ims.ACTION_PUBLISH_STATUS_CHANGED",
    "com.android.ims.ACTION_RCS_SERVICE_AVAILABLE",
    "com.android.ims.ACTION_RCS_SERVICE_DIED",
    "com.android.ims.ACTION_RCS_SERVICE_UNAVAILABLE",
    "com.android.ims.IMS_INCOMING_CALL",
    "com.android.ims.IMS_SERVICE_DOWN",
    "com.android.ims.IMS_SERVICE_UP",
    "com.android.ims.internal.uce.UCE_SERVICE_DOWN",
    "com.android.ims.internal.uce.UCE_SERVICE_UP",
    "com.android.imsconnection.DISCONNECTED",
    "com.android.intent.action.IMS_CONFIG_CHANGED",
    "com.android.intent.action.IMS_FEATURE_CHANGED",
    "com.android.intent.isim_refresh",
    "com.android.internal.action.EUICC_FACTORY_RESET",
    "com.android.internal.action.EUICC_REMOVE_INVISIBLE_SUBSCRIPTIONS",
    "com.android.internal.intent.action.BUGREPORT_REQUESTED",
    "com.android.internal.intent.action.FLASH_NOTIFICATION_START_PREVIEW",
    "com.android.internal.intent.action.FLASH_NOTIFICATION_STOP_PREVIEW",
    "com.android.internal.location.ALARM_TIMEOUT",
    "com.android.internal.location.ALARM_WAKEUP",
    "com.android.internal.provider.action.VOICEMAIL_SMS_RECEIVED",
    "com.android.internal.stk.alpha_notify",
    "com.android.internal.stk.command",
    "com.android.internal.stk.icc_status_change",
    "com.android.internal.stk.session_end",
    "com.android.internal.telephony.ACTION_CARRIER_CERTIFICATE_DOWNLOAD",
    "com.android.internal.telephony.ACTION_LINE1_NUMBER_ERROR_DETECTED",
    "com.android.internal.telephony.ACTION_TEST_OVERRIDE_CARRIER_ID",
    "com.android.internal.telephony.ACTION_VOWIFI_ENABLED",
    "com.android.internal.telephony.CARRIER_SIGNAL_DEFAULT_NETWORK_AVAILABLE",
    "com.android.internal.telephony.CARRIER_SIGNAL_PCO_VALUE",
    "com.android.internal.telephony.CARRIER_SIGNAL_REDIRECTED",
    "com.android.internal.telephony.CARRIER_SIGNAL_REQUEST_NETWORK_FAILED",
    "com.android.internal.telephony.CARRIER_SIGNAL_RESET",
    "com.android.internal.telephony.CARRIER_VVM_PACKAGE_INSTALLED",
    "com.android.internal.telephony.OPEN_DEFAULT_SMS_APP",
    "com.android.internal.telephony.PROVISION",
    "com.android.internal.telephony.action.COUNTRY_OVERRIDE",
    "com.android.internal.telephony.carrier_key_download_alarm",
    "com.android.internal.telephony.cat.SMS_DELIVERY_ACTION",
    "com.android.internal.telephony.cat.SMS_SENT_ACTION",
    "com.android.internal.telephony.data-restart-trysetup",
    "com.android.internal.telephony.data-stall",
    "com.android.internal.telephony.data.ACTION_RETRY",
    "com.android.internal.telephony.provisioning_apn_alarm",
    "com.android.nfc.action.LLCP_DOWN",
    "com.android.nfc.action.LLCP_UP",
    "com.android.nfc.cardemulation.action.CLOSE_TAP_DIALOG",
    "com.android.nfc.handover.action.ALLOW_CONNECT",
    "com.android.nfc.handover.action.CANCEL_HANDOVER_TRANSFER",
    "com.android.nfc.handover.action.DENY_CONNECT",
    "com.android.nfc.handover.action.TIMEOUT_CONNECT",
    "com.android.nfc_extras.action.AID_SELECTED",
    "com.android.nfc_extras.action.RF_FIELD_OFF_DETECTED",
    "com.android.nfc_extras.action.RF_FIELD_ON_DETECTED",
    "com.android.phone.SIP_ADD_PHONE",
    "com.android.phone.settings.CARRIER_PROVISIONING",
    "com.android.phone.settings.TRIGGER_CARRIER_PROVISIONING",
    "com.android.phone.vvm.ACTION_VISUAL_VOICEMAIL_SERVICE_EVENT",
    "com.android.phone.vvm.omtp.sms.REQUEST_SENT",
    "com.android.server.ACTION_EXPIRED_PASSWORD_NOTIFICATION",
    "com.android.server.ACTION_PROFILE_OFF_DEADLINE",
    "com.android.server.ACTION_TRIGGER_IDLE",
    "com.android.server.ACTION_TURN_PROFILE_ON_NOTIFICATION",
    "com.android.server.Wifi.action.TOGGLE_PNO",
    "com.android.server.WifiManager.action.DELAYED_DRIVER_STOP",
    "com.android.server.WifiManager.action.DEVICE_IDLE",
    "com.android.server.WifiManager.action.START_PNO",
    "com.android.server.WifiManager.action.START_SCAN",
    "com.android.server.action.NETWORK_STATS_POLL",
    "com.android.server.action.NETWORK_STATS_UPDATED",
    "com.android.server.action.REMOTE_BUGREPORT_SHARING_ACCEPTED",
    "com.android.server.action.REMOTE_BUGREPORT_SHARING_DECLINED",
    "com.android.server.action.RESET_TWILIGHT_AUTO",
    "com.android.server.action.UPDATE_TWILIGHT_STATE",
    "com.android.server.adb.WIRELESS_DEBUG_PAIRED_DEVICES",
    "com.android.server.adb.WIRELESS_DEBUG_PAIRING_RESULT",
    "com.android.server.adb.WIRELESS_DEBUG_STATUS",
    "com.android.server.am.DELETE_DUMPHEAP",
    "com.android.server.audio.action.CHECK_MUSIC_ACTIVE",
    "com.android.server.biometrics.face.ACTION_LOCKOUT_RESET",
    "com.android.server.biometrics.fingerprint.ACTION_LOCKOUT_RESET",
    "com.android.server.connectivity.tethering.PROVISIONING_RECHECK_ALARM",
    "com.android.server.connectivityservice.CONNECTED_TO_PROVISIONING_NETWORK_ACTION",
    "com.android.server.device_idle.STEP_IDLE_STATE",
    "com.android.server.device_idle.STEP_LIGHT_IDLE_STATE",
    "com.android.server.fingerprint.ACTION_LOCKOUT_RESET",
    "com.android.server.jobscheduler.FORCE_IDLE",
    "com.android.server.jobscheduler.GARAGE_MODE_OFF",
    "com.android.server.jobscheduler.GARAGE_MODE_ON",
    "com.android.server.jobscheduler.UNFORCE_IDLE",
    "com.android.server.net.action.SNOOZE_RAPID",
    "com.android.server.net.action.SNOOZE_WARNING",
    "com.android.server.notification.CountdownConditionProvider",
    "com.android.server.notification.TimeToLiveHelper",
    "com.android.server.pm.DISABLE_QUIET_MODE_AFTER_UNLOCK",
    "com.android.server.retaildemo.ACTION_RESET_DEMO",
    "com.android.server.stats.action.TRIGGER_COLLECTION",
    "com.android.server.telecom.intent.action.CALLS_ADD_ENTRY",
    "com.android.server.timedetector.NetworkTimeUpdateService.action.POLL",
    "com.android.server.usb.ACTION_OPEN_IN_APPS",
    "com.android.server.wifi.ACTION_SHOW_SET_RANDOMIZATION_DETAILS",
    "com.android.server.wifi.ConnectToNetworkNotification.CONNECT_TO_NETWORK",
    "com.android.server.wifi.ConnectToNetworkNotification.PICK_NETWORK_AFTER_FAILURE",
    "com.android.server.wifi.ConnectToNetworkNotification.PICK_WIFI_NETWORK",
    "com.android.server.wifi.ConnectToNetworkNotification.USER_DISMISSED_NOTIFICATION",
    "com.android.server.wifi.action.CarrierNetwork.USER_ALLOWED_CARRIER",
    "com.android.server.wifi.action.CarrierNetwork.USER_DISALLOWED_CARRIER",
    "com.android.server.wifi.action.CarrierNetwork.USER_DISMISSED",
    "com.android.server.wifi.action.NetworkSuggestion.USER_ALLOWED_APP",
    "com.android.server.wifi.action.NetworkSuggestion.USER_DISALLOWED_APP",
    "com.android.server.wifi.action.NetworkSuggestion.USER_DISMISSED",
    "com.android.server.wifi.wakeup.DISMISS_NOTIFICATION",
    "com.android.server.wifi.wakeup.OPEN_WIFI_PREFERENCES",
    "com.android.server.wifi.wakeup.OPEN_WIFI_SETTINGS",
    "com.android.server.wifi.wakeup.TURN_OFF_WIFI_WAKE",
    "com.android.server.wm.ACTION_REVOKE_SYSTEM_ALERT_WINDOW_PERMISSION",
    "com.android.settings.bluetooth.ACTION_DISMISS_PAIRING",
    "com.android.settings.location.MODE_CHANGING",
    "com.android.settings.network.DELETE_SUBSCRIPTION",
    "com.android.settings.network.SWITCH_TO_SUBSCRIPTION",
    "com.android.settings.wifi.action.NETWORK_REQUEST",
    "com.android.sync.SYNC_CONN_STATUS_CHANGED",
    "intent.action.ACTION_RF_BAND_INFO",
    "wifi_scan_available",
];

#[cfg(test)]
mod tests {
    use super::{KNOWN_NORMAL_PERMISSIONS, PROTECTED_BROADCASTS};

    #[test]
    fn binary_search_lists_are_sorted() {
        assert!(KNOWN_NORMAL_PERMISSIONS.windows(2).all(|w| w[0] < w[1]));
        assert!(PROTECTED_BROADCASTS.windows(2).all(|w| w[0] < w[1]));
    }
}
