//! lint's `MotionSceneDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MotionSceneDetector.kt`.
//! Issues:
//! - MotionSceneFileValidationError: Validation errors in MotionScene files (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MOTION_SCENE_FILE_VALIDATION_ERROR: RuleMeta = RuleMeta {
    id: "MotionSceneFileValidationError",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MOTION_SCENE_FILE_VALIDATION_ERROR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
