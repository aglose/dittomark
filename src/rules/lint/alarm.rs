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
//! `security::main_target_sdk` (where dittomark cannot tell the level, a module whose levels come
//! from a convention plugin, nothing is reported).

use super::security::main_target_sdk;
use super::types::Typed;
use crate::sem::ty;
use crate::rules::prelude::*;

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

pub static ISSUES: &[&RuleMeta] = &[&EXACT_ALARM, &SHORT_ALARM];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "ScheduleExactAlarm",
        "needs the `@RequiresPermission` annotations of library methods (`AlarmManager.setExact` and the like) resolved from the call, the merged manifest, and whether a call is inside a `try` that catches `SecurityException` by type",
    ),

];

/// `<uses-permission android:name="android.permission.USE_EXACT_ALARM">`: at the value, `n` is
/// the attribute name's line (`getValueLocation` keeps it when the value starts on a later one).
const USE_EXACT_ALARM: u16 = 1;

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
        if f.text_str(callee_node).trim_matches('`') != "setRepeating" {
            return;
        }
        let Some(arg_list) = tree.child(call, K::ValueArgumentList) else { return };
        let args: Vec<u32> = tree
            .children(arg_list)
            .filter(|&c| tree.k(c) == K::ValueArgument)
            .filter_map(|a| tree.children(a).filter(|&c| tree.k(c) != K::ValueArgumentName).last())
            .collect();
        if args.len() != 4 {
            return;
        }
        let Some(true) = cx.for_all_callees(call, |cx, callee| Some(is_alarm_manager(cx, &callee.sig.owner))) else {
            return;
        };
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

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(USE_EXACT_ALARM) {
            // `targetSdkLessThan(33)`; -1 ("unknown") is less.
            if !main_target_sdk(p, fact.file).is_some_and(|target| target < 33) || out.suppressed_at(&EXACT_ALARM, fact) {
                continue;
            }
            out.report_at(&EXACT_ALARM, fact.file, fact.n as u32, fact.col, "`USE_EXACT_ALARM` can only be used when targeting API level 33 or higher");
        }
    }
}
