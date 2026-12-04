//! lint's `FirebaseMessagingDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FirebaseMessagingDetector.java`.
//! Issues:
//! - MissingFirebaseInstanceTokenRefresh: Missing Firebase Messaging Callback (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static MISSING_FIREBASE_INSTANCE_TOKEN_REFRESH: RuleMeta = RuleMeta {
    id: "MissingFirebaseInstanceTokenRefresh",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_FIREBASE_INSTANCE_TOKEN_REFRESH];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
