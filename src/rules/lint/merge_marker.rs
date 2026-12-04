//! lint's `MergeMarkerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MergeMarkerDetector.java`.
//! Issues:
//! - MergeMarker: Code contains merge marker (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MERGE_MARKER: RuleMeta = RuleMeta {
    id: "MergeMarker",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MERGE_MARKER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
