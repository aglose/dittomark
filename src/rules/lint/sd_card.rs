//! lint's `SdCardDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdCardDetector.kt`.
//! Issues:
//! - SdCardPath: Hardcoded reference to /sdcard (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SD_CARD_PATH: RuleMeta = RuleMeta {
    id: "SdCardPath",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SD_CARD_PATH];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
