//! lint's `FirebaseAnalyticsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FirebaseAnalyticsDetector.java`.
//! Issues:
//! - InvalidAnalyticsName: Invalid Analytics Name (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_ANALYTICS_NAME: RuleMeta = RuleMeta {
    id: "InvalidAnalyticsName",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_ANALYTICS_NAME];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
