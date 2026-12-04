//! lint's `TextConcatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TextConcatDetector.kt`.
//! Issues:
//! - TextConcatSpace: Missing space in text concatenation? (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static TEXT_CONCAT_SPACE: RuleMeta = RuleMeta {
    id: "TextConcatSpace",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TEXT_CONCAT_SPACE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
