//! lint's `UncaughtExceptionHandlerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UncaughtExceptionHandlerDetector.kt`.
//! Issues:
//! - DefaultUncaughtExceptionDelegation: Missing default uncaught exception handler delegation (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static DEFAULT_UNCAUGHT_EXCEPTION_DELEGATION: RuleMeta = RuleMeta {
    id: "DefaultUncaughtExceptionDelegation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEFAULT_UNCAUGHT_EXCEPTION_DELEGATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
