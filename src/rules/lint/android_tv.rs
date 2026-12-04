//! lint's `AndroidTvDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AndroidTvDetector.java`.
//! Issues:
//! - ImpliedTouchscreenHardware: Touchscreen not optional (xml-local)
//! - MissingTvBanner: TV Missing Banner (xml-local)
//! - MissingLeanbackLauncher: Missing Leanback Launcher Intent Filter (xml-local)
//! - MissingLeanbackSupport: Missing Leanback Support (xml-local)
//! - PermissionImpliesUnsupportedHardware: Permission Implies Unsupported Hardware (xml-local)
//! - UnsupportedTvHardware: Unsupported TV Hardware Feature (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static IMPLIED_TOUCHSCREEN_HARDWARE: RuleMeta = RuleMeta {
    id: "ImpliedTouchscreenHardware",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_TV_BANNER: RuleMeta = RuleMeta {
    id: "MissingTvBanner",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_LEANBACK_LAUNCHER: RuleMeta = RuleMeta {
    id: "MissingLeanbackLauncher",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_LEANBACK_SUPPORT: RuleMeta = RuleMeta {
    id: "MissingLeanbackSupport",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PERMISSION_IMPLIES_UNSUPPORTED_HARDWARE: RuleMeta = RuleMeta {
    id: "PermissionImpliesUnsupportedHardware",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNSUPPORTED_TV_HARDWARE: RuleMeta = RuleMeta {
    id: "UnsupportedTvHardware",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&IMPLIED_TOUCHSCREEN_HARDWARE, &MISSING_TV_BANNER, &MISSING_LEANBACK_LAUNCHER, &MISSING_LEANBACK_SUPPORT, &PERMISSION_IMPLIES_UNSUPPORTED_HARDWARE, &UNSUPPORTED_TV_HARDWARE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
