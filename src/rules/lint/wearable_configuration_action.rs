//! lint's `WearableConfigurationActionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearableConfigurationActionDetector.kt`.
//! Issues:
//! - WearableActionDuplicate: Duplicate watch face configuration activities found (xml-local, off by default)
//! - WearableConfigurationAction: Wear configuration action metadata must match an activity (xml-local, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WEARABLE_ACTION_DUPLICATE: RuleMeta = RuleMeta {
    id: "WearableActionDuplicate",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WEARABLE_CONFIGURATION_ACTION: RuleMeta = RuleMeta {
    id: "WearableConfigurationAction",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEARABLE_ACTION_DUPLICATE, &WEARABLE_CONFIGURATION_ACTION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
