//! lint's `PackageManagerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PackageManagerDetector.kt`.
//! Issues:
//! - PackageManagerCheckPermission: Using a permission instead of a package name (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PACKAGE_MANAGER_CHECK_PERMISSION: RuleMeta = RuleMeta {
    id: "PackageManagerCheckPermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PACKAGE_MANAGER_CHECK_PERMISSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
