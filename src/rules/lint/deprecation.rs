//! lint's `DeprecationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DeprecationDetector.kt`.
//! Issues:
//! - Deprecated: Using deprecated resources (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static DEPRECATED: RuleMeta = RuleMeta {
    id: "Deprecated",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEPRECATED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
