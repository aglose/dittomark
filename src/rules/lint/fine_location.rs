//! lint's `FineLocationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FineLocationDetector.kt`.
//! Issues:
//! - CoarseFineLocation: Cannot use ACCESS_FINE_LOCATION without ACCESS_COARSE_LOCATION (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static COARSE_FINE_LOCATION: RuleMeta = RuleMeta {
    id: "CoarseFineLocation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&COARSE_FINE_LOCATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
