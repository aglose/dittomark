//! lint's `ChildInNonViewGroupDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChildInNonViewGroupDetector.kt`.
//! Issues:
//! - ChildInNonViewGroup: Only view groups can have children (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CHILD_IN_NON_VIEW_GROUP: RuleMeta = RuleMeta {
    id: "ChildInNonViewGroup",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CHILD_IN_NON_VIEW_GROUP];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
