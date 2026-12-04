//! lint's `AppCompatResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppCompatResourceDetector.java`.
//! Issues:
//! - AppCompatResource: Menu namespace (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static APP_COMPAT_RESOURCE: RuleMeta = RuleMeta {
    id: "AppCompatResource",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_COMPAT_RESOURCE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
