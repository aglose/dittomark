//! lint's `AllowAllHostnameVerifierDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AllowAllHostnameVerifierDetector.java`.
//! Issues:
//! - AllowAllHostnameVerifier: Insecure HostnameVerifier (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ALLOW_ALL_HOSTNAME_VERIFIER: RuleMeta = RuleMeta {
    id: "AllowAllHostnameVerifier",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ALLOW_ALL_HOSTNAME_VERIFIER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
