//! lint's `CutPasteDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CutPasteDetector.java`.
//! Issues:
//! - CutPasteId: Likely cut & paste mistakes (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CUT_PASTE_ID: RuleMeta = RuleMeta {
    id: "CutPasteId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUT_PASTE_ID];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
