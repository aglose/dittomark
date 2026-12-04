//! lint's `TranslucentViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TranslucentViewDetector.kt`.
//! Issues:
//! - TranslucentOrientation: Mixing screenOrientation and translucency (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static TRANSLUCENT_ORIENTATION: RuleMeta = RuleMeta {
    id: "TranslucentOrientation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TRANSLUCENT_ORIENTATION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
