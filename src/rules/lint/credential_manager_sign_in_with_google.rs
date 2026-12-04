//! lint's `CredentialManagerSignInWithGoogleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerSignInWithGoogleDetector.kt`.
//! Issues:
//! - CredentialManagerSignInWithGoogle: Misuse of Sign in with Google API (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CREDENTIAL_MANAGER_SIGN_IN_WITH_GOOGLE: RuleMeta = RuleMeta {
    id: "CredentialManagerSignInWithGoogle",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CREDENTIAL_MANAGER_SIGN_IN_WITH_GOOGLE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
