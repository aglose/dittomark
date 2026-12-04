//! lint's `NotificationPermissionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NotificationPermissionDetector.kt`.
//! Issues:
//! - NotificationPermission: Notifications Without Permission (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static NOTIFICATION_PERMISSION: RuleMeta = RuleMeta {
    id: "NotificationPermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOTIFICATION_PERMISSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
