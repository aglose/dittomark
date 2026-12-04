//! lint's `SharedPrefsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SharedPrefsDetector.kt`.
//! Issues:
//! - MutatingSharedPrefs: Mutating an Immutable SharedPrefs Set (kotlin-syntactic)
//!
//! Not ported. lint reports `add*`, `remove*`, `retainAll` or `clear` called on the set a
//! `getStringSet` call returns, when that call resolves to a member of
//! `android.content.SharedPreferences`, following the value through the surrounding method with
//! its `DataFlowAnalyzer` (variables, scope functions, chained calls). The receiver almost always
//! comes from a call (`getSharedPreferences(…)`, `PreferenceManager.getDefaultSharedPreferences(…)`)
//! whose return type needs resolution, and the data flow is lint's own analysis over resolved
//! references.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("MutatingSharedPrefs", "needs the receiver's type (getStringSet as a member of android.content.SharedPreferences, usually from a call's return type) and lint's DataFlowAnalyzer over resolved references"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
