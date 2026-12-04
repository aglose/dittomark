//! lint's `WearBackNavigationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearBackNavigationDetector.kt`.
//! Issues:
//! - WearBackNavigation: Wear: Disabling Back navigation (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WEAR_BACK_NAVIGATION: RuleMeta = RuleMeta {
    id: "WearBackNavigation",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_BACK_NAVIGATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
