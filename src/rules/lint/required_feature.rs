//! lint's `RequiredFeatureDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RequiredFeatureDetector.kt`.
//! Issues:
//! - UnnecessaryRequiredFeature: Potentially unnecessary required feature (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNNECESSARY_REQUIRED_FEATURE: RuleMeta = RuleMeta {
    id: "UnnecessaryRequiredFeature",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNNECESSARY_REQUIRED_FEATURE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
