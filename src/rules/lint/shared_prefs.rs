//! lint's `SharedPrefsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SharedPrefsDetector.kt`.
//! Issues:
//! - MutatingSharedPrefs: Mutating an Immutable SharedPrefs Set (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MUTATING_SHARED_PREFS: RuleMeta = RuleMeta {
    id: "MutatingSharedPrefs",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MUTATING_SHARED_PREFS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
