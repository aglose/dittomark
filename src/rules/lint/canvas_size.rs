//! lint's `CanvasSizeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CanvasSizeDetector.kt`.
//! Issues:
//! - CanvasSize: Wrong Canvas Size (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CANVAS_SIZE: RuleMeta = RuleMeta {
    id: "CanvasSize",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CANVAS_SIZE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
