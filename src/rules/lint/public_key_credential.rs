//! lint's `PublicKeyCredentialDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PublicKeyCredentialDetector.kt`.
//! Issues:
//! - PublicKeyCredential: Creating public key credential (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PUBLIC_KEY_CREDENTIAL: RuleMeta = RuleMeta {
    id: "PublicKeyCredential",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PUBLIC_KEY_CREDENTIAL];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
