//! lint's `AppBundleLocaleChangesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppBundleLocaleChangesDetector.kt`.
//! Issues:
//! - AppBundleLocaleChanges: App Bundle handling of runtime locale changes (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static APP_BUNDLE_LOCALE_CHANGES: RuleMeta = RuleMeta {
    id: "AppBundleLocaleChanges",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_BUNDLE_LOCALE_CHANGES];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
