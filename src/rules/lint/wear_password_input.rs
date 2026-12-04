//! lint's `WearPasswordInputDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearPasswordInputDetector.kt`.
//! Issues:
//! - WearPasswordInput: Wear: Using password input (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WEAR_PASSWORD_INPUT: RuleMeta = RuleMeta {
    id: "WearPasswordInput",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_PASSWORD_INPUT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
