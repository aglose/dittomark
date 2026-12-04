//! lint's `GestureBackNavDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GestureBackNavDetector.kt`.
//! Issues:
//! - GestureBackNavigation: Usage of KeyEvent.KEYCODE_BACK (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static GESTURE_BACK_NAVIGATION: RuleMeta = RuleMeta {
    id: "GestureBackNavigation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&GESTURE_BACK_NAVIGATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
