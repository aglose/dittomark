//! lint's `HighSensorSamplingRateDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HighSensorSamplingRateDetector.kt`.
//! Issues:
//! - HighSamplingRate: High sensor sampling rate (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static HIGH_SAMPLING_RATE: RuleMeta = RuleMeta {
    id: "HighSamplingRate",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&HIGH_SAMPLING_RATE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
