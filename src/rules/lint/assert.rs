//! lint's `AssertDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AssertDetector.kt`.
//! Issues:
//! - ExpensiveAssertion: Expensive Assertions (kotlin-semantic, off by default)
//! - AssertionSideEffect: Assertions with Side Effects (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static EXPENSIVE_ASSERTION: RuleMeta = RuleMeta {
    id: "ExpensiveAssertion",
    origin: Origin::Lint,
    set: "Performance",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ASSERTION_SIDE_EFFECT: RuleMeta = RuleMeta {
    id: "AssertionSideEffect",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXPENSIVE_ASSERTION, &ASSERTION_SIDE_EFFECT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
