//! lint's `CustomViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CustomViewDetector.kt`.
//! Issues:
//! - CustomViewStyleable: Mismatched Styleable/Custom View Name (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CUSTOM_VIEW_STYLEABLE: RuleMeta = RuleMeta {
    id: "CustomViewStyleable",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_VIEW_STYLEABLE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
