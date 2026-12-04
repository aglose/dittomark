//! lint's `SelectedPhotoAccessDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SelectedPhotoAccessDetector.kt`.
//! Issues:
//! - SelectedPhotoAccess: Behavior change when requesting photo library access (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SELECTED_PHOTO_ACCESS: RuleMeta = RuleMeta {
    id: "SelectedPhotoAccess",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SELECTED_PHOTO_ACCESS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
