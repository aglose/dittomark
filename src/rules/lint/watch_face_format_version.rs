//! lint's `WatchFaceFormatVersionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceFormatVersionDetector.kt`.
//! Issues:
//! - WatchFaceFormatInvalidVersion: The Watch Face Format version is invalid (xml-local)
//! - WatchFaceFormatMissingVersion: The Watch Face Format version is missing (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WATCH_FACE_FORMAT_INVALID_VERSION: RuleMeta = RuleMeta {
    id: "WatchFaceFormatInvalidVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WATCH_FACE_FORMAT_MISSING_VERSION: RuleMeta = RuleMeta {
    id: "WatchFaceFormatMissingVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_FORMAT_INVALID_VERSION, &WATCH_FACE_FORMAT_MISSING_VERSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
