//! lint's `AddJavascriptInterfaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AddJavascriptInterfaceDetector.kt`.
//! Issues:
//! - AddJavascriptInterface: addJavascriptInterface Called (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ADD_JAVASCRIPT_INTERFACE: RuleMeta = RuleMeta {
    id: "AddJavascriptInterface",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ADD_JAVASCRIPT_INTERFACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
