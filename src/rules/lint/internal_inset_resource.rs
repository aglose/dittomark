//! lint's `InternalInsetResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InternalInsetResourceDetector.kt`.
//! Issues:
//! - InternalInsetResource: Using internal inset dimension resource (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INTERNAL_INSET_RESOURCE: RuleMeta = RuleMeta {
    id: "InternalInsetResource",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INTERNAL_INSET_RESOURCE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
