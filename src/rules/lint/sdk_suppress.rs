//! lint's `SdkSuppressDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdkSuppressDetector.kt`.
//! Issues:
//! - UseSdkSuppress: Using @SdkSuppress instead of @RequiresApi (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static USE_SDK_SUPPRESS: RuleMeta = RuleMeta {
    id: "UseSdkSuppress",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USE_SDK_SUPPRESS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
