//! lint's `WatchFaceFormatDeclaresHasNoCodeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceFormatDeclaresHasNoCodeDetector.kt`.
//! Issues:
//! - WatchFaceFormatDeclaresHasNoCode: The hasCode attribute should be set to false (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WATCH_FACE_FORMAT_DECLARES_HAS_NO_CODE: RuleMeta = RuleMeta {
    id: "WatchFaceFormatDeclaresHasNoCode",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_FORMAT_DECLARES_HAS_NO_CODE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
