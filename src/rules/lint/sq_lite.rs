//! lint's `SQLiteDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SQLiteDetector.java`.
//! Issues:
//! - SQLiteString: Using STRING instead of TEXT (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SQ_LITE_STRING: RuleMeta = RuleMeta {
    id: "SQLiteString",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SQ_LITE_STRING];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
