//! lint's `RegisterReceiverFlagDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RegisterReceiverFlagDetector.kt`.
//! Issues:
//! - UnspecifiedRegisterReceiverFlag: Missing registerReceiver() exported flag (kotlin-semantic)
//!
//! A check of the second pass (`types`): `Context.registerReceiver(...)` calls (including on
//! subclasses like `Activity` and implicit `this`) where `targetSdkVersion >= 33`, the
//! `BroadcastReceiver` argument is not `null`, and neither `RECEIVER_EXPORTED` nor
//! `RECEIVER_NOT_EXPORTED` is passed in the flags argument.
//!
//! Inspects direct `IntentFilter(...)` constructions (filtering out Android's protected system
//! broadcasts) and uninspectable parameter `IntentFilter` references (reported as `Warning`).
//! Local `IntentFilter` variables whose `addAction` calls require data flow stay silent so
//! greenlight never over-reports on protected system broadcasts.

use super::types::{Callee, Typed};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::{ty, Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static UNSPECIFIED_REGISTER_RECEIVER_FLAG: RuleMeta = RuleMeta {
    id: "UnspecifiedRegisterReceiverFlag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSPECIFIED_REGISTER_RECEIVER_FLAG];

pub static UNPORTED: &[(&str, &str)] = &[];

const RECEIVER_EXPORTED: i64 = 0x2;
const RECEIVER_NOT_EXPORTED: i64 = 0x4;

#[derive(Default)]
pub struct Check {
    target_sdk: Option<u32>,
}

fn strip_parens(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        if let Some(inner) = f.tree.first_child(e) {
            e = inner;
        } else {
            break;
        }
    }
    e
}

fn is_context(cx: &mut Typed, fq: &str) -> bool {
    if fq == "android.content.Context" {
        return true;
    }
    cx.sem.lin(fq).items.iter().any(|t| ty::fq_of(t) == Some("android.content.Context"))
}

fn eval_flags(f: &KtFile, e: u32) -> Option<i64> {
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::IntConst => {
            let s = f.text_str(e).trim().replace('_', "");
            let s = s.trim_end_matches(['L', 'l', 'U', 'u']);
            if let Some(hex) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                i64::from_str_radix(hex, 16).ok()
            } else {
                s.parse::<i64>().ok()
            }
        }
        K::DotQualified => {
            let sel = f.tree.last_child(e)?;
            match f.text_str(sel).trim_matches('`') {
                "RECEIVER_EXPORTED" => Some(RECEIVER_EXPORTED),
                "RECEIVER_NOT_EXPORTED" => Some(RECEIVER_NOT_EXPORTED),
                "RECEIVER_VISIBLE_TO_INSTANT_APPS" => Some(0x1),
                _ => None,
            }
        }
        K::NameRef => match f.text_str(e).trim_matches('`') {
            "RECEIVER_EXPORTED" => Some(RECEIVER_EXPORTED),
            "RECEIVER_NOT_EXPORTED" => Some(RECEIVER_NOT_EXPORTED),
            "RECEIVER_VISIBLE_TO_INSTANT_APPS" => Some(0x1),
            _ => None,
        },
        K::Binary => {
            let op = f.tree.child(e, K::OperationRef)?;
            let lhs = f.tree.first_child(e)?;
            let rhs = f.tree.last_child(e)?;
            if rhs == lhs || rhs == op {
                return None;
            }
            let a = eval_flags(f, lhs)?;
            let b = eval_flags(f, rhs)?;
            match f.text(op) {
                b"or" => Some(a | b),
                b"and" => Some(a & b),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Known Android protected system broadcast action constants (`Intent.ACTION_*`) and values.
fn is_protected_intent_const(name: &str) -> bool {
    matches!(
        name,
        "ACTION_AIRPLANE_MODE_CHANGED"
            | "ACTION_APPLICATION_RESTRICTIONS_CHANGED"
            | "ACTION_BATTERY_CHANGED"
            | "ACTION_BATTERY_LOW"
            | "ACTION_BATTERY_OKAY"
            | "ACTION_BOOT_COMPLETED"
            | "ACTION_CAMERA_BUTTON"
            | "ACTION_CONFIGURATION_CHANGED"
            | "ACTION_DATE_CHANGED"
            | "ACTION_DEVICE_STORAGE_LOW"
            | "ACTION_DEVICE_STORAGE_OK"
            | "ACTION_DOCK_EVENT"
            | "ACTION_DREAMING_STARTED"
            | "ACTION_DREAMING_STOPPED"
            | "ACTION_EXTERNAL_APPLICATIONS_AVAILABLE"
            | "ACTION_EXTERNAL_APPLICATIONS_UNAVAILABLE"
            | "ACTION_HEADSET_PLUG"
            | "ACTION_INPUT_METHOD_CHANGED"
            | "ACTION_LOCALE_CHANGED"
            | "ACTION_LOCKED_BOOT_COMPLETED"
            | "ACTION_MANAGED_PROFILE_ADDED"
            | "ACTION_MANAGED_PROFILE_AVAILABLE"
            | "ACTION_MANAGED_PROFILE_REMOVED"
            | "ACTION_MANAGED_PROFILE_UNAVAILABLE"
            | "ACTION_MANAGED_PROFILE_UNLOCKED"
            | "ACTION_MEDIA_BAD_REMOVAL"
            | "ACTION_MEDIA_BUTTON"
            | "ACTION_MEDIA_CHECKING"
            | "ACTION_MEDIA_EJECT"
            | "ACTION_MEDIA_MOUNTED"
            | "ACTION_MEDIA_NOFS"
            | "ACTION_MEDIA_REMOVED"
            | "ACTION_MEDIA_SCANNER_FINISHED"
            | "ACTION_MEDIA_SCANNER_SCAN_FILE"
            | "ACTION_MEDIA_SCANNER_STARTED"
            | "ACTION_MEDIA_SHARED"
            | "ACTION_MEDIA_UNMOUNTABLE"
            | "ACTION_MEDIA_UNMOUNTED"
            | "ACTION_MY_PACKAGE_REPLACED"
            | "ACTION_MY_PACKAGE_SUSPENDED"
            | "ACTION_MY_PACKAGE_UNSUSPENDED"
            | "ACTION_NEW_OUTGOING_CALL"
            | "ACTION_PACKAGES_SUSPENDED"
            | "ACTION_PACKAGES_UNSUSPENDED"
            | "ACTION_PACKAGE_ADDED"
            | "ACTION_PACKAGE_CHANGED"
            | "ACTION_PACKAGE_DATA_CLEARED"
            | "ACTION_PACKAGE_FIRST_LAUNCH"
            | "ACTION_PACKAGE_FULLY_REMOVED"
            | "ACTION_PACKAGE_INSTALL"
            | "ACTION_PACKAGE_NEEDS_VERIFICATION"
            | "ACTION_PACKAGE_REMOVED"
            | "ACTION_PACKAGE_REPLACED"
            | "ACTION_PACKAGE_RESTARTED"
            | "ACTION_PACKAGE_VERIFIED"
            | "ACTION_POWER_CONNECTED"
            | "ACTION_POWER_DISCONNECTED"
            | "ACTION_PROVIDER_CHANGED"
            | "ACTION_REBOOT"
            | "ACTION_SCREEN_OFF"
            | "ACTION_SCREEN_ON"
            | "ACTION_SHUTDOWN"
            | "ACTION_TIMEZONE_CHANGED"
            | "ACTION_TIME_CHANGED"
            | "ACTION_TIME_TICK"
            | "ACTION_UID_REMOVED"
            | "ACTION_UMS_CONNECTED"
            | "ACTION_UMS_DISCONNECTED"
            | "ACTION_USER_BACKGROUND"
            | "ACTION_USER_FOREGROUND"
            | "ACTION_USER_INITIALIZE"
            | "ACTION_USER_PRESENT"
            | "ACTION_USER_UNLOCKED"
    )
}

#[derive(Clone, PartialEq, Eq)]
enum FilterResult {
    Protected,
    Unprotected(String),
    Uninspectable,
}

fn inspect_filter(cx: &mut Typed, filter_expr: u32) -> Option<FilterResult> {
    let f = cx.f;
    let e = strip_parens(f, filter_expr);
    match f.tree.k(e) {
        K::Call => {
            let callee = f.tree.first_child(e).filter(|&c| f.tree.k(c) == K::NameRef)?;
            if f.text(callee) != b"IntentFilter" {
                return None;
            }
            let first = psi::value_args(f, e).next()?;
            let arg = strip_parens(f, psi::arg_expression(f, first)?);
            match f.tree.k(arg) {
                K::StringTemplate => {
                    let s = psi::plain_string(f, arg)?;
                    let action = std::str::from_utf8(s).ok()?;
                    if action.starts_with("android.intent.action.") || action.starts_with("android.os.action.") {
                        return None; // Stay silent on system-prefixed literals.
                    }
                    Some(FilterResult::Unprotected(action.to_string()))
                }
                K::DotQualified => {
                    let sel = f.tree.last_child(arg)?;
                    let name = f.text_str(sel).trim_matches('`');
                    if is_protected_intent_const(name) {
                        Some(FilterResult::Protected)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        K::NameRef => {
            // Only treat as uninspectable if it resolves to a function parameter (no local
            // construction / `addAction` in this function body for lint to inspect).
            let name = f.text(e);
            if let Val::Local(Local::Var(node)) = cx.sem.resolve_value(e, name) {
                if f.tree.k(node) == K::ValueParameter {
                    return Some(FilterResult::Uninspectable);
                }
            }
            None
        }
        _ => None,
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Report {
    warning_only: bool,
    message: String,
}

fn check_callee(cx: &mut Typed, call: u32, callee: &Callee) -> Option<Option<Report>> {
    let sig = &callee.sig;
    if sig.kind != SigKind::Fun || !sig.member {
        return Some(None);
    }
    if !is_context(cx, &sig.owner) {
        return Some(None);
    }
    let args = cx.arguments(call, callee)?;
    let mut recv_expr = None;
    let mut filter_expr = None;
    let mut flags_expr = None;
    for (expr, idx) in args {
        let p = sig.params.get(idx)?;
        match ty::fq_of(&p.ty) {
            Some("android.content.BroadcastReceiver") => recv_expr = Some(expr),
            Some("android.content.IntentFilter") => filter_expr = Some(expr),
            Some("kotlin.Int" | "java.lang.Integer") => flags_expr = Some(expr),
            _ => {}
        }
    }
    let recv_expr = recv_expr?;
    let filter_expr = filter_expr?;
    let f = cx.f;
    // Sticky broadcast (`registerReceiver(null, filter)`) does not require a flag.
    if f.tree.k(strip_parens(f, recv_expr)) == K::Null {
        return Some(None);
    }
    // Check flags if the overload has an int flags parameter.
    if let Some(fe) = flags_expr {
        let flags = eval_flags(f, fe)?;
        if flags & (RECEIVER_EXPORTED | RECEIVER_NOT_EXPORTED) != 0 {
            return Some(None);
        }
    }
    let recv_text = f.text_str(recv_expr).trim();
    match inspect_filter(cx, filter_expr)? {
        FilterResult::Protected => Some(None),
        FilterResult::Unprotected(action) => Some(Some(Report {
            warning_only: false,
            message: format!(
                "`{recv_text}` is missing `RECEIVER_EXPORTED` or `RECEIVER_NOT_EXPORTED` flag for unprotected broadcasts registered for {action}"
            ),
        })),
        FilterResult::Uninspectable => Some(Some(Report {
            warning_only: true,
            message: format!(
                "`{recv_text}` is missing `RECEIVER_EXPORTED` or `RECEIVER_NOT_EXPORTED` flag for unprotected broadcasts registered for an IntentFilter that cannot be inspected by lint"
            ),
        })),
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.target_sdk = cfg.target_sdk();
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let Some(target_sdk) = self.target_sdk else { return };
        if target_sdk < 33 {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        if !matches!(
            f.text(callee_node),
            b"registerReceiver" | b"registerReceiverAsUser" | b"registerReceiverForAllUsers"
        ) {
            return;
        }
        let Some(Some(report)) = cx.for_all_callees(call, |cx, callee| check_callee(cx, call, callee)) else {
            return;
        };
        let mut at = call;
        while let Some(p) = tree.parent_of(at) {
            if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
                at = p;
            } else {
                break;
            }
        }
        let sev = if report.warning_only || target_sdk < 34 {
            Some(Severity::Warning)
        } else {
            None
        };
        out.report_with(&UNSPECIFIED_REGISTER_RECEIVER_FLAG, call, f.span(at).0, sev, report.message);
    }
}
