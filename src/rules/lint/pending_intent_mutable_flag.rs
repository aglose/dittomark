//! lint's `PendingIntentMutableFlagDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PendingIntentMutableFlagDetector.kt`.
//! Issues:
//! - UnspecifiedImmutableFlag: Missing PendingIntent mutability flag (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNSPECIFIED_IMMUTABLE_FLAG: RuleMeta = RuleMeta {
    id: "UnspecifiedImmutableFlag",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSPECIFIED_IMMUTABLE_FLAG];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
