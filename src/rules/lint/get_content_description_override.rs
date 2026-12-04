//! lint's `GetContentDescriptionOverrideDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GetContentDescriptionOverrideDetector.java`.
//! Issues:
//! - GetContentDescriptionOverride: Overriding getContentDescription() on a View (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static GET_CONTENT_DESCRIPTION_OVERRIDE: RuleMeta = RuleMeta {
    id: "GetContentDescriptionOverride",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&GET_CONTENT_DESCRIPTION_OVERRIDE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
