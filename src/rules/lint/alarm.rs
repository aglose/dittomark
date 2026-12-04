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

pub static ISSUES: &[&RuleMeta] = &[&EXACT_ALARM];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "ScheduleExactAlarm",
        "needs the `@RequiresPermission` annotations of library methods (`AlarmManager.setExact` and the like) resolved from the call, the merged manifest, and whether a call is inside a `try` that catches `SecurityException` by type",
    ),
    (
        "ShortAlarm",
        "needs `setRepeating` resolved to a member of `android.app.AlarmManager` (the receiver is a value whose type the source does not spell) and lint's constant evaluator over the arguments",
    ),
];

/// `<uses-permission android:name="android.permission.USE_EXACT_ALARM">`: at the value, `n` is
/// the attribute name's line (`getValueLocation` keeps it when the value starts on a later one).
const USE_EXACT_ALARM: u16 = 1;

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
