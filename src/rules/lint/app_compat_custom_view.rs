//! lint's `AppCompatCustomViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppCompatCustomViewDetector.kt`.
//! Issues:
//! - AppCompatCustomView: Appcompat Custom Widgets (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static APP_COMPAT_CUSTOM_VIEW: RuleMeta = RuleMeta {
    id: "AppCompatCustomView",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_COMPAT_CUSTOM_VIEW];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
