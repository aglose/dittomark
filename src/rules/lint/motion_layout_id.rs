//! lint's `MotionLayoutIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MotionLayoutIdDetector.kt`.
//! Issues:
//! - MotionLayoutMissingId: Views inside MotionLayout require an android:id (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MOTION_LAYOUT_MISSING_ID: RuleMeta = RuleMeta {
    id: "MotionLayoutMissingId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MOTION_LAYOUT_MISSING_ID];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
