//! lint's `ProviderPermissionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProviderPermissionDetector.kt`.
//! Issues:
//! - ProviderReadPermissionOnly: Provider with readPermission only and implemented write APIs (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PROVIDER_READ_PERMISSION_ONLY: RuleMeta = RuleMeta {
    id: "ProviderReadPermissionOnly",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROVIDER_READ_PERMISSION_ONLY];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
