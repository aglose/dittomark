//! lint's `TraceSectionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TraceSectionDetector.kt`.
//! Issues:
//! - UnclosedTrace: Incorrect trace section usage (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNCLOSED_TRACE: RuleMeta = RuleMeta {
    id: "UnclosedTrace",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNCLOSED_TRACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
