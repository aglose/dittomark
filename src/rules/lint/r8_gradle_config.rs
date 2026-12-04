//! lint's `R8GradleConfigDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/R8GradleConfigDetector.kt`.
//! Issues:
//! - NotShrinkingResources: Use resource shrinking to optimize your resources (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static NOT_SHRINKING_RESOURCES: RuleMeta = RuleMeta {
    id: "NotShrinkingResources",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOT_SHRINKING_RESOURCES];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
