//! lint's `LogDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LogDetector.kt`.
//! Issues:
//! - LogConditional: Unconditional Logging Calls (kotlin-syntactic, off by default)
//! - LongLogTag: Too Long Log Tags (kotlin-syntactic)
//! - LogTagMismatch: Mismatched Log Tags (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static LOG_CONDITIONAL: RuleMeta = RuleMeta {
    id: "LogConditional",
    origin: Origin::Lint,
    set: "Performance",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static LONG_LOG_TAG: RuleMeta = RuleMeta {
    id: "LongLogTag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOG_TAG_MISMATCH: RuleMeta = RuleMeta {
    id: "LogTagMismatch",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LOG_CONDITIONAL, &LONG_LOG_TAG, &LOG_TAG_MISMATCH];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
