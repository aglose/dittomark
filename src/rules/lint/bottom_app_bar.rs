//! lint's `BottomAppBarDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BottomAppBarDetector.kt`.
//! Issues:
//! - BottomAppBar: BottomAppBar Problems (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static BOTTOM_APP_BAR: RuleMeta = RuleMeta {
    id: "BottomAppBar",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BOTTOM_APP_BAR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
