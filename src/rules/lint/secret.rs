//! lint's `SecretDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SecretDetector.kt`.
//! Issues:
//! - SecretInSource: Secret in source code (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SECRET_IN_SOURCE: RuleMeta = RuleMeta {
    id: "SecretInSource",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SECRET_IN_SOURCE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
