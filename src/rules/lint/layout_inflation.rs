//! lint's `LayoutInflationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LayoutInflationDetector.kt`.
//! Issues:
//! - InflateParams: Layout Inflation without a Parent (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INFLATE_PARAMS: RuleMeta = RuleMeta {
    id: "InflateParams",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INFLATE_PARAMS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
