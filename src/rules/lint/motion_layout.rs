//! lint's `MotionLayoutDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MotionLayoutDetector.kt`.
//! Issues:
//! - MotionLayoutInvalidSceneFileReference: layoutDescription must specify a scene file (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE: RuleMeta = RuleMeta {
    id: "MotionLayoutInvalidSceneFileReference",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MOTION_LAYOUT_INVALID_SCENE_FILE_REFERENCE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
