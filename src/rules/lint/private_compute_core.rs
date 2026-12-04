//! lint's `PrivateComputeCoreDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PrivateComputeCoreDetector.kt`.
//! Issues:
//! - PrivateComputePermission: Permission disallowed in private compute (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PRIVATE_COMPUTE_PERMISSION: RuleMeta = RuleMeta {
    id: "PrivateComputePermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PRIVATE_COMPUTE_PERMISSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
