//! lint's `PackageVisibilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PackageVisibilityDetector.kt`.
//! Issues:
//! - QueryAllPackagesPermission: Using the QUERY_ALL_PACKAGES permission (xml-local)
//! - QueryPermissionsNeeded: Using APIs affected by query permissions (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static QUERY_ALL_PACKAGES_PERMISSION: RuleMeta = RuleMeta {
    id: "QueryAllPackagesPermission",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static QUERY_PERMISSIONS_NEEDED: RuleMeta = RuleMeta {
    id: "QueryPermissionsNeeded",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&QUERY_ALL_PACKAGES_PERMISSION, &QUERY_PERMISSIONS_NEEDED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
