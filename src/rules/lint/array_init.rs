//! lint's `ArrayInitDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ArrayInitDetector.kt`.
//! Issues:
//! - UnnecessaryArrayInit: Unnecessary array initialization (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNNECESSARY_ARRAY_INIT: RuleMeta = RuleMeta {
    id: "UnnecessaryArrayInit",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNNECESSARY_ARRAY_INIT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
