//! lint's `SplashScreenDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SplashScreenDetector.kt`.
//! Issues:
//! - CustomSplashScreen: Application-defined Launch Screen (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CUSTOM_SPLASH_SCREEN: RuleMeta = RuleMeta {
    id: "CustomSplashScreen",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_SPLASH_SCREEN];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
