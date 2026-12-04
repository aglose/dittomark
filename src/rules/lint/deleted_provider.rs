//! lint's `DeletedProviderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DeletedProviderDetector.kt`.
//! Issues:
//! - DeletedProvider: Using Deleted Provider (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static DELETED_PROVIDER: RuleMeta = RuleMeta {
    id: "DeletedProvider",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DELETED_PROVIDER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
