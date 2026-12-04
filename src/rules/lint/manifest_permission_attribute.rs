//! lint's `ManifestPermissionAttributeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ManifestPermissionAttributeDetector.java`.
//! Issues:
//! - InvalidPermission: Invalid Permission Attribute (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_PERMISSION: RuleMeta = RuleMeta {
    id: "InvalidPermission",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_PERMISSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
