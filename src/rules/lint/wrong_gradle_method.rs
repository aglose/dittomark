//! lint's `WrongGradleMethodDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongGradleMethodDetector.kt`.
//! Issues:
//! - WrongGradleMethod: Wrong Gradle method invoked (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WRONG_GRADLE_METHOD: RuleMeta = RuleMeta {
    id: "WrongGradleMethod",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_GRADLE_METHOD];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
