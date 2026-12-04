//! lint's `BatteryDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BatteryDetector.kt`.
//! Issues:
//! - BatteryLife: Battery Life Issues (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static BATTERY_LIFE: RuleMeta = RuleMeta {
    id: "BatteryLife",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BATTERY_LIFE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
