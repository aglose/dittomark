//! lint's `IgnoreWithoutReasonDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IgnoreWithoutReasonDetector.kt`.
//! Issues:
//! - IgnoreWithoutReason: @Ignore without Reason (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static IGNORE_WITHOUT_REASON: RuleMeta = RuleMeta {
    id: "IgnoreWithoutReason",
    origin: Origin::Lint,
    set: "Testing",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&IGNORE_WITHOUT_REASON];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
