//! lint's `ForegroundServicePermissionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ForegroundServicePermissionDetector.kt`.
//! Issues:
//! - ForegroundServicePermission: Missing permissions required by foregroundServiceType (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static FOREGROUND_SERVICE_PERMISSION: RuleMeta = RuleMeta {
    id: "ForegroundServicePermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FOREGROUND_SERVICE_PERMISSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
