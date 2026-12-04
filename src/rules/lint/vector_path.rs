//! lint's `VectorPathDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/VectorPathDetector.java`.
//! Issues:
//! - VectorPath: Long vector paths (xml-local)
//! - InvalidVectorPath: Invalid vector paths (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static VECTOR_PATH: RuleMeta = RuleMeta {
    id: "VectorPath",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static INVALID_VECTOR_PATH: RuleMeta = RuleMeta {
    id: "InvalidVectorPath",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VECTOR_PATH, &INVALID_VECTOR_PATH];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
