//! lint's `IndentationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IndentationDetector.kt`.
//! Issues:
//! - SuspiciousIndentation: Suspicious indentation (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SUSPICIOUS_INDENTATION: RuleMeta = RuleMeta {
    id: "SuspiciousIndentation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SUSPICIOUS_INDENTATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
