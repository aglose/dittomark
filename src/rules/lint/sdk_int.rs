//! lint's `SdkIntDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdkIntDetector.kt`.
//! Issues:
//! - AnnotateVersionCheck: Annotate SDK_INT checks (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ANNOTATE_VERSION_CHECK: RuleMeta = RuleMeta {
    id: "AnnotateVersionCheck",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ANNOTATE_VERSION_CHECK];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
