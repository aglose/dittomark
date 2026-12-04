//! lint's `SignatureOrSystemDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SignatureOrSystemDetector.java`.
//! Issues:
//! - SignatureOrSystemPermissions: Declaring signatureOrSystem permissions (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SIGNATURE_OR_SYSTEM_PERMISSIONS: RuleMeta = RuleMeta {
    id: "SignatureOrSystemPermissions",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SIGNATURE_OR_SYSTEM_PERMISSIONS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
