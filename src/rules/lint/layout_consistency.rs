//! lint's `LayoutConsistencyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LayoutConsistencyDetector.java`.
//! Issues:
//! - InconsistentLayout: Inconsistent Layouts (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INCONSISTENT_LAYOUT: RuleMeta = RuleMeta {
    id: "InconsistentLayout",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INCONSISTENT_LAYOUT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
