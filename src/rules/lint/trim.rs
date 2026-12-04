//! lint's `TrimDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TrimDetector.kt`.
//! Issues:
//! - TrimLambda: Unnecessary lambda with trim() (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static TRIM_LAMBDA: RuleMeta = RuleMeta {
    id: "TrimLambda",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TRIM_LAMBDA];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
