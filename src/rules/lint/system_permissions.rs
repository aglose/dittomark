//! lint's `SystemPermissionsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SystemPermissionsDetector.java`.
//! Issues:
//! - ProtectedPermissions: Using system app permission (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PROTECTED_PERMISSIONS: RuleMeta = RuleMeta {
    id: "ProtectedPermissions",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROTECTED_PERMISSIONS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
