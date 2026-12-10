//! lint's `AlarmDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AlarmDetector.kt`.
//! Issues:
//! - ExactAlarm: Invalid Usage of Exact Alarms (xml-local)
//! - ScheduleExactAlarm: Scheduling Exact Alarms Without Required Permission (kotlin-semantic)
//! - ShortAlarm: Short or Frequent Alarm (kotlin-syntactic)
//!
//! Ported: `ExactAlarm`, the manifest half. lint reports a `<uses-permission>` of
//! `USE_EXACT_ALARM` under the constraint `targetSdkLessThan(33)`, which it evaluates against the
//! main project's `targetSdkVersion`; the place is noted as a fact and `finish` decides with
//! `security::main_target_sdk` (where greenlight cannot tell the level, a module whose levels come
//! from a convention plugin, nothing is reported).

use super::foreground_service_permission::{depends_on, target_of, CLI};
use super::permission::{callee_requires_permission, handles_security_exception, Held};
use super::security::main_target_sdk;
use super::types::{compute_gradle_manifest, Typed};
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static EXACT_ALARM: RuleMeta = RuleMeta {
    id: "ExactAlarm",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SCHEDULE_EXACT_ALARM: RuleMeta = RuleMeta {
    id: "ScheduleExactAlarm",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SHORT_ALARM: RuleMeta = RuleMeta {
    id: "ShortAlarm",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXACT_ALARM, &SCHEDULE_EXACT_ALARM, &SHORT_ALARM];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `<uses-permission android:name="android.permission.USE_EXACT_ALARM">`: at the value, `n` is
/// the attribute name's line (`getValueLocation` keeps it when the value starts on a later one).
const USE_EXACT_ALARM: u16 = 1;
/// Call requiring `SCHEDULE_EXACT_ALARM` without `SecurityException` handling.
const EXACT_ALARM_CALL: u16 = 2;
/// Call to `canScheduleExactAlarms()`.
const CHECKS_EXACT_ALARM: u16 = 3;

const PERM_SCHEDULE_EXACT: &str = "android.permission.SCHEDULE_EXACT_ALARM";
const PERM_USE_EXACT: &str = "android.permission.USE_EXACT_ALARM";
const PERMISSION_ANNS: &[&str] = &[
    "androidx.annotation.RequiresPermission",
    "android.support.annotation.RequiresPermission",
];
const MSG_SCHEDULE_EXACT: &str =
    "When scheduling exact alarms, apps should explicitly call `AlarmManager#canScheduleExactAlarms` or handle `SecurityException`s";

#[derive(Default)]
pub struct Check;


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

fn eval_long_const(f: &KtFile, e: u32) -> Option<i64> {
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
        K::Prefix => {
            let text = f.text_str(e).trim();
            let inner = f.tree.last_child(e)?;
            let v = eval_long_const(f, inner)?;
            if text.starts_with('-') { v.checked_neg() } else if text.starts_with('+') { Some(v) } else { None }
        }
        K::Binary => {
            let kids: Vec<u32> = f.tree.children(e).collect();
            if kids.len() != 3 {
                return None;
            }
            let a = eval_long_const(f, kids[0])?;
            let b = eval_long_const(f, kids[2])?;
            match f.text_str(kids[1]).trim() {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "*" => a.checked_mul(b),
                "/" if b != 0 => a.checked_div(b),
                _ => None,
            }
        }
        _ => None,
    }
}

fn is_alarm_manager(cx: &mut Typed, owner: &str) -> bool {
    owner == "android.app.AlarmManager"
        || cx.sem.lin(owner).items.iter().any(|t| ty::fq_of(t) == Some("android.app.AlarmManager"))
}

fn call_location_offset(f: &KtFile, call: u32) -> u32 {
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

fn enclosing_method(f: &KtFile, mut node: u32) -> Option<u32> {
    while let Some(p) = f.tree.parent_of(node) {
        if matches!(f.tree.k(p), K::Fun | K::SecondaryConstructor) {
            return Some(p);
        }
        node = p;
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[PERMISSION_ANNS]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let name = f.text_str(callee_node).trim_matches('`');
        if name == "canScheduleExactAlarms" {
            out.fact(CHECKS_EXACT_ALARM, call, f.span(call).0, b"", b"", b"", 0);
            return;
        }
        if name == "setRepeating" {
            if let Some(arg_list) = tree.child(call, K::ValueArgumentList) {
                let args: Vec<u32> = tree
                    .children(arg_list)
                    .filter(|&c| tree.k(c) == K::ValueArgument)
                    .filter_map(|a| tree.children(a).filter(|&c| tree.k(c) != K::ValueArgumentName).last())
                    .collect();
                if args.len() == 4
                    && cx.for_all_callees(call, |cx, callee| Some(is_alarm_manager(cx, &callee.sig.owner))) == Some(true)
                {
                    if let Some(trigger) = eval_long_const(f, args[1]) {
                        if trigger < 5000 {
                            out.report(
                                &SHORT_ALARM,
                                args[1],
                                f.span(args[1]).0,
                                "Value will be forced up to 5000 as of Android 5.1; don't rely on this to be exact",
                            );
                        }
                    }
                    if let Some(interval) = eval_long_const(f, args[2]) {
                        if interval < 60000 {
                            out.report(
                                &SHORT_ALARM,
                                args[2],
                                f.span(args[2]).0,
                                "Value will be forced up to 60000 as of Android 5.1; don't rely on this to be exact",
                            );
                        }
                    }
                }
            }
        }
        if cx.may_be_annotated(name, PERMISSION_ANNS)
            && cx.for_all_callees(call, |cx, callee| callee_requires_permission(cx, callee, PERM_SCHEDULE_EXACT)) == Some(true)
        {
            let method = enclosing_method(f, call);
            if handles_security_exception(cx, call, method) == Some(false) {
                out.fact(EXACT_ALARM_CALL, call, call_location_offset(f, call), b"", b"", b"", 0);
            }
        }
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-permission"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // `getAttributeNodeNS(ANDROID_URI, ATTR_NAME)`, compared by its DOM value.
        let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
        if *f.value(a) == *b"android.permission.USE_EXACT_ALARM" {
            let (line, _) = f.value_line_col(a);
            out.fact(USE_EXACT_ALARM, e, a.value_start, b"", b"", b"", line as u64);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(USE_EXACT_ALARM) {
            // `targetSdkLessThan(33)`; -1 ("unknown") is less.
            if !main_target_sdk(p, fact.file).is_some_and(|target| target < 33) || out.suppressed_at(&EXACT_ALARM, fact) {
                continue;
            }
            out.report_at(&EXACT_ALARM, fact.file, fact.n as u32, fact.col, "`USE_EXACT_ALARM` can only be used when targeting API level 33 or higher");
        }

        if !out.is_enabled(&SCHEDULE_EXACT_ALARM) {
            return;
        }
        let calls = p.own(EXACT_ALARM_CALL);
        if calls.is_empty() {
            return;
        }
        let checks = p.own(CHECKS_EXACT_ALARM);

        if p.modules.is_empty() {
            if p.android_library || p.has_java() || !target_of(p, CLI).is_some_and(|t| t >= 31) || !checks.is_empty() {
                return;
            }
            let Ok(src) = std::fs::read(p.root.join("AndroidManifest.xml")) else { return };
            let held = Held::read(&src);
            if held.has(PERM_SCHEDULE_EXACT) && !held.has(PERM_USE_EXACT) {
                for c in calls {
                    out.report(&SCHEDULE_EXACT_ALARM, c, MSG_SCHEDULE_EXACT);
                }
            }
            return;
        }

        let Some(model) = p.model.as_deref() else { return };
        for (idx, mi) in p.module_info.iter().enumerate() {
            if mi.kind != ModuleKind::Application {
                continue;
            }
            let m = idx as u32;
            if !target_of(p, m).is_some_and(|t| t >= 31) {
                continue;
            }
            let java_in_scope = p.has_java_in_module(m)
                || (0..p.module_info.len() as u32).any(|d| d != m && depends_on(p, m, d) && p.has_java_in_module(d));
            if java_in_scope {
                continue;
            }
            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && depends_on(p, m, fm))
            };
            if checks.iter().any(|c| in_scope(c.file)) {
                continue;
            }
            let Some(dir) = p.modules.get(idx) else { continue };
            let Some(gm) = compute_gradle_manifest(&p.root, model, dir) else { continue };
            if gm.held.has(PERM_SCHEDULE_EXACT) && !gm.held.has(PERM_USE_EXACT) {
                for c in calls {
                    if in_scope(c.file) {
                        out.report(&SCHEDULE_EXACT_ALARM, c, MSG_SCHEDULE_EXACT);
                    }
                }
            }
        }
    }
}
