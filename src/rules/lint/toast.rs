//! lint's `ToastDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ToastDetector.kt`.
//! Issues:
//! - ShowToast: Toast created but not shown (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SHOW_TOAST: RuleMeta = RuleMeta {
    id: "ShowToast",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SHOW_TOAST];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
