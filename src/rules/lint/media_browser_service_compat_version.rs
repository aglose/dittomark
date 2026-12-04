//! lint's `MediaBrowserServiceCompatVersionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MediaBrowserServiceCompatVersionDetector.kt`.
//! Issues:
//! - IncompatibleMediaBrowserServiceCompatVersion: Obsolete version of MediaBrowserServiceCompat (kotlin-syntactic)
//!
//! Not ported. lint reports a class extending `android.support.v4.media.MediaBrowserServiceCompat`
//! (through the class hierarchy) when the build variant's resolved `com.android.support:support-v4`
//! dependency is older than 24.0.0, at that dependency's location in the build file: it needs the
//! Gradle build model's resolved dependencies, which dittomark does not have.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("IncompatibleMediaBrowserServiceCompatVersion", "needs the Gradle model's resolved support-v4 dependency version and the class hierarchy (extends MediaBrowserServiceCompat)"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
