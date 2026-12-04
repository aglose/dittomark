//! lint's `StorageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StorageDetector.kt`.
//! Issues:
//! - UsableSpace: Using getUsableSpace() (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static USABLE_SPACE: RuleMeta = RuleMeta {
    id: "UsableSpace",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USABLE_SPACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
