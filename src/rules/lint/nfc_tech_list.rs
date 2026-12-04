//! lint's `NfcTechListDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NfcTechListDetector.java`.
//! Issues:
//! - NfcTechWhitespace: Whitespace in NFC tech lists (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static NFC_TECH_WHITESPACE: RuleMeta = RuleMeta {
    id: "NfcTechWhitespace",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NFC_TECH_WHITESPACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
