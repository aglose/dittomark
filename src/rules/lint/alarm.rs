//! lint's `AlarmDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AlarmDetector.kt`.
//! Issues:
//! - ExactAlarm: Invalid Usage of Exact Alarms (xml-local)
//! - ScheduleExactAlarm: Scheduling Exact Alarms Without Required Permission (kotlin-semantic)
//! - ShortAlarm: Short or Frequent Alarm (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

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

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
