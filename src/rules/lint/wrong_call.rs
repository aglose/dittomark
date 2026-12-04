//! lint's `WrongCallDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongCallDetector.java`.
//! Issues:
//! - WrongCall: Using wrong draw/layout method (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WRONG_CALL: RuleMeta = RuleMeta {
    id: "WrongCall",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_CALL];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
