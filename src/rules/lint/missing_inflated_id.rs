//! lint's `MissingInflatedIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingInflatedIdDetector.kt`.
//! Issues:
//! - MissingInflatedId: ID not found in inflated resource (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MISSING_INFLATED_ID: RuleMeta = RuleMeta {
    id: "MissingInflatedId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_INFLATED_ID];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
