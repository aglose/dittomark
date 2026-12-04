//! lint's `IntentDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IntentDetector.kt`.
//! Issues:
//! - IntentReset: Suspicious mix of setType and setData (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INTENT_RESET: RuleMeta = RuleMeta {
    id: "IntentReset",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INTENT_RESET];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
