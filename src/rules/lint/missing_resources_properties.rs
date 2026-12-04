//! lint's `MissingResourcesPropertiesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingResourcesPropertiesDetector.kt`.
//! Issues:
//! - MissingResourcesProperties: Missing resources.properties file (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MISSING_RESOURCES_PROPERTIES: RuleMeta = RuleMeta {
    id: "MissingResourcesProperties",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_RESOURCES_PROPERTIES];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
