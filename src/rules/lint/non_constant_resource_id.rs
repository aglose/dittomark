//! lint's `NonConstantResourceIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NonConstantResourceIdDetector.kt`.
//! Issues:
//! - NonConstantResourceId: Checks use of resource IDs in places requiring constants (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static NON_CONSTANT_RESOURCE_ID: RuleMeta = RuleMeta {
    id: "NonConstantResourceId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NON_CONSTANT_RESOURCE_ID];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
