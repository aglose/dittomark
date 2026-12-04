//! lint's `C2dmDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/C2dmDetector.kt`.
//! Issues:
//! - UsingC2DM: Using C2DM (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static USING_C2_DM: RuleMeta = RuleMeta {
    id: "UsingC2DM",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USING_C2_DM];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
