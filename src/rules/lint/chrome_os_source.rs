//! lint's `ChromeOsSourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChromeOsSourceDetector.kt`.
//! Issues:
//! - ChromeOsOnConfigurationChanged: Poor performance with APIs inside onConfigurationChanged() (kotlin-syntactic)
//! - UnsupportedChromeOsCameraSystemFeature: Looking for Rear Camera only feature (kotlin-syntactic)
//! - SourceLockedOrientationActivity: Incompatible setRequestedOrientation value (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CHROME_OS_ON_CONFIGURATION_CHANGED: RuleMeta = RuleMeta {
    id: "ChromeOsOnConfigurationChanged",
    origin: Origin::Lint,
    set: "Correctness:Chrome OS",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSUPPORTED_CHROME_OS_CAMERA_SYSTEM_FEATURE: RuleMeta = RuleMeta {
    id: "UnsupportedChromeOsCameraSystemFeature",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SOURCE_LOCKED_ORIENTATION_ACTIVITY: RuleMeta = RuleMeta {
    id: "SourceLockedOrientationActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CHROME_OS_ON_CONFIGURATION_CHANGED, &UNSUPPORTED_CHROME_OS_CAMERA_SYSTEM_FEATURE, &SOURCE_LOCKED_ORIENTATION_ACTIVITY];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
