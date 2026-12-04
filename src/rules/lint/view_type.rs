//! lint's `ViewTypeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ViewTypeDetector.kt`.
//! Issues:
//! - FindViewByIdCast: Add Explicit Cast (kotlin-syntactic)
//! - WrongViewCast: Mismatched view type (kotlin-semantic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static FIND_VIEW_BY_ID_CAST: RuleMeta = RuleMeta {
    id: "FindViewByIdCast",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WRONG_VIEW_CAST: RuleMeta = RuleMeta {
    id: "WrongViewCast",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FIND_VIEW_BY_ID_CAST, &WRONG_VIEW_CAST];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
