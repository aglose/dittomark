//! lint's `RelativeClassAttributeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RelativeClassAttributeDetector.kt`.
//! Issues:
//! - RelativeClassResolution: Relative class names resolve to applicationId, not namespace (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static RELATIVE_CLASS_RESOLUTION: RuleMeta = RuleMeta {
    id: "RelativeClassResolution",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RELATIVE_CLASS_RESOLUTION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
