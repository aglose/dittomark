//! lint's `InvalidImeActionIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InvalidImeActionIdDetector.java`.
//! Issues:
//! - InvalidImeActionId: Invalid imeActionId declaration (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_IME_ACTION_ID: RuleMeta = RuleMeta {
    id: "InvalidImeActionId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_IME_ACTION_ID];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
