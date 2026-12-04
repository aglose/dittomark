//! lint's `ResourcePrefixDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ResourcePrefixDetector.java`.
//! Issues:
//! - ResourceName: Resource with Wrong Prefix (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static RESOURCE_NAME: RuleMeta = RuleMeta {
    id: "ResourceName",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RESOURCE_NAME];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
