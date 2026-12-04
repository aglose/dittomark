//! lint's `CommentDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CommentDetector.java`.
//! Issues:
//! - EasterEgg: Code contains easter egg (kotlin-syntactic, off by default)
//! - StopShip: Code contains STOPSHIP marker (kotlin-syntactic, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static EASTER_EGG: RuleMeta = RuleMeta {
    id: "EasterEgg",
    origin: Origin::Lint,
    set: "Security",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static STOP_SHIP: RuleMeta = RuleMeta {
    id: "StopShip",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EASTER_EGG, &STOP_SHIP];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
