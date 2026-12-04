//! lint's `AppLinksAutoVerifyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppLinksAutoVerifyDetector.kt`.
//! Issues:
//! - AppLinksAutoVerify: App Links Auto Verification Failure (xml-local, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static APP_LINKS_AUTO_VERIFY: RuleMeta = RuleMeta {
    id: "AppLinksAutoVerify",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_LINKS_AUTO_VERIFY];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
