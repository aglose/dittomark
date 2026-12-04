//! lint's `ViewHolderDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ViewHolderDetector.java`.
//! Issues:
//! - ViewHolder: View Holder Candidates (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static VIEW_HOLDER: RuleMeta = RuleMeta {
    id: "ViewHolder",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VIEW_HOLDER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
