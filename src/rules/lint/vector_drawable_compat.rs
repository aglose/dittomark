//! lint's `VectorDrawableCompatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/VectorDrawableCompatDetector.kt`.
//! Issues:
//! - VectorDrawableCompat: Using VectorDrawableCompat (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static VECTOR_DRAWABLE_COMPAT: RuleMeta = RuleMeta {
    id: "VectorDrawableCompat",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VECTOR_DRAWABLE_COMPAT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
