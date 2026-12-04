//! lint's `AlwaysShowActionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AlwaysShowActionDetector.java`.
//! Issues:
//! - AlwaysShowAction: Usage of showAsAction=always (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ALWAYS_SHOW_ACTION: RuleMeta = RuleMeta {
    id: "AlwaysShowAction",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ALWAYS_SHOW_ACTION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
