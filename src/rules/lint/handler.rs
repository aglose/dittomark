//! lint's `HandlerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HandlerDetector.java`.
//! Issues:
//! - HandlerLeak: Handler reference leaks (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static HANDLER_LEAK: RuleMeta = RuleMeta {
    id: "HandlerLeak",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&HANDLER_LEAK];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
