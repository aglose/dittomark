//! lint's `ItemDecoratorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ItemDecoratorDetector.java`.
//! Issues:
//! - DuplicateDivider: Unnecessary Divider Copy (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static DUPLICATE_DIVIDER: RuleMeta = RuleMeta {
    id: "DuplicateDivider",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DUPLICATE_DIVIDER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
