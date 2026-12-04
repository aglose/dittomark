//! lint's `MediaBrowserServiceCompatVersionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MediaBrowserServiceCompatVersionDetector.kt`.
//! Issues:
//! - IncompatibleMediaBrowserServiceCompatVersion: Obsolete version of MediaBrowserServiceCompat (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION: RuleMeta = RuleMeta {
    id: "IncompatibleMediaBrowserServiceCompatVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
