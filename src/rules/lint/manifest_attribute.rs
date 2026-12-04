//! lint's `ManifestAttributeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ManifestAttributeDetector.kt`.
//! Issues:
//! - InvalidManifestAttribute: Invalid manifest attribute (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_MANIFEST_ATTRIBUTE: RuleMeta = RuleMeta {
    id: "InvalidManifestAttribute",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_MANIFEST_ATTRIBUTE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
