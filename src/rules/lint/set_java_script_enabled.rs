//! lint's `SetJavaScriptEnabledDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SetJavaScriptEnabledDetector.java`.
//! Issues:
//! - SetJavaScriptEnabled: Using setJavaScriptEnabled (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SET_JAVA_SCRIPT_ENABLED: RuleMeta = RuleMeta {
    id: "SetJavaScriptEnabled",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SET_JAVA_SCRIPT_ENABLED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
