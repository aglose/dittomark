//! lint's `PowerManagerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PowerManagerDetector.java`.
//! Issues:
//! - InvalidWakeLockTag: Invalid Wake Lock Tag (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INVALID_WAKE_LOCK_TAG: RuleMeta = RuleMeta {
    id: "InvalidWakeLockTag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_WAKE_LOCK_TAG];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
