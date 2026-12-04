//! lint's `SecureRandomDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SecureRandomDetector.kt`.
//! Issues:
//! - SecureRandom: Using a fixed seed with SecureRandom (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SECURE_RANDOM: RuleMeta = RuleMeta {
    id: "SecureRandom",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SECURE_RANDOM];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
