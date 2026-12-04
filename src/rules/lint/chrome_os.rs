//! lint's `ChromeOsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChromeOsDetector.java`.
//! Issues:
//! - NonResizeableActivity: Activity is set to be non-resizeable (xml-local)
//! - PermissionImpliesUnsupportedChromeOsHardware: Permission Implies Unsupported Chrome OS Hardware (xml-local)
//! - LockedOrientationActivity: Incompatible screenOrientation value (xml-local)
//! - UnsupportedChromeOsHardware: Unsupported Chrome OS Hardware Feature (xml-local, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static NON_RESIZEABLE_ACTIVITY: RuleMeta = RuleMeta {
    id: "NonResizeableActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PERMISSION_IMPLIES_UNSUPPORTED_CHROME_OS_HARDWARE: RuleMeta = RuleMeta {
    id: "PermissionImpliesUnsupportedChromeOsHardware",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static LOCKED_ORIENTATION_ACTIVITY: RuleMeta = RuleMeta {
    id: "LockedOrientationActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSUPPORTED_CHROME_OS_HARDWARE: RuleMeta = RuleMeta {
    id: "UnsupportedChromeOsHardware",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NON_RESIZEABLE_ACTIVITY, &PERMISSION_IMPLIES_UNSUPPORTED_CHROME_OS_HARDWARE, &LOCKED_ORIENTATION_ACTIVITY, &UNSUPPORTED_CHROME_OS_HARDWARE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
