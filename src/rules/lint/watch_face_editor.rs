//! lint's `WatchFaceEditorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceEditorDetector.kt`.
//! Issues:
//! - WatchFaceEditor: Watch face editor must use launchMode="standard" (xml-local, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WATCH_FACE_EDITOR: RuleMeta = RuleMeta {
    id: "WatchFaceEditor",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_EDITOR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
