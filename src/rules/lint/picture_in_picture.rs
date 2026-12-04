//! lint's `PictureInPictureDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PictureInPictureDetector.kt`.
//! Issues:
//! - PictureInPictureIssue: Picture In Picture best practices not followed (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PICTURE_IN_PICTURE_ISSUE: RuleMeta = RuleMeta {
    id: "PictureInPictureIssue",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PICTURE_IN_PICTURE_ISSUE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
