//! lint's `InstantAppDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InstantAppDetector.kt`.
//! Issues:
//! - InstantAppCall: Instant App call (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INSTANT_APP_CALL: RuleMeta = RuleMeta {
    id: "InstantAppCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INSTANT_APP_CALL];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
