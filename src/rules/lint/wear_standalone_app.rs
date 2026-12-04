//! lint's `WearStandaloneAppDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearStandaloneAppDetector.java`.
//! Issues:
//! - InvalidWearFeatureAttribute: Invalid attribute for Wear uses-feature (xml-local)
//! - WearStandaloneAppFlag: Invalid or missing Wear standalone app flag (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_WEAR_FEATURE_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "InvalidWearFeatureAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WEAR_STANDALONE_APP_FLAG: RuleMeta = RuleMeta {
    id: "WearStandaloneAppFlag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_WEAR_FEATURE_ATTRIBUTE, &WEAR_STANDALONE_APP_FLAG];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
