//! lint's `ProguardAndroidTxtDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProguardAndroidTxtDetector.kt`.
//! Issues:
//! - ProguardAndroidTxtUsage: Use proguard-android-optimize.txt to enable optimizations (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PROGUARD_ANDROID_TXT_USAGE: RuleMeta = RuleMeta {
    id: "ProguardAndroidTxtUsage",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROGUARD_ANDROID_TXT_USAGE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
