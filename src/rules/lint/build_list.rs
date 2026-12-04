//! lint's `BuildListDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BuildListDetector.kt`.
//! Issues:
//! - BuildListAdds: Missing add call in buildList (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static BUILD_LIST_ADDS: RuleMeta = RuleMeta {
    id: "BuildListAdds",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BUILD_LIST_ADDS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
