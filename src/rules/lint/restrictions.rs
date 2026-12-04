//! lint's `RestrictionsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RestrictionsDetector.kt`.
//! Issues:
//! - ValidRestrictions: Invalid Restrictions Descriptor (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static VALID_RESTRICTIONS: RuleMeta = RuleMeta {
    id: "ValidRestrictions",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VALID_RESTRICTIONS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
