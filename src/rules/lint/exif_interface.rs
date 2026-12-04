//! lint's `ExifInterfaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ExifInterfaceDetector.java`.
//! Issues:
//! - ExifInterface: Using android.media.ExifInterface (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static EXIF_INTERFACE: RuleMeta = RuleMeta {
    id: "ExifInterface",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXIF_INTERFACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
