//! lint's `WearSplashScreenDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearSplashScreenDetector.kt`.
//! Issues:
//! - WearSplashScreen: Wear: Use SplashScreen library (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WEAR_SPLASH_SCREEN: RuleMeta = RuleMeta {
    id: "WearSplashScreen",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_SPLASH_SCREEN];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
