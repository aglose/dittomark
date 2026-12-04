//! lint's `X509TrustManagerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/X509TrustManagerDetector.java`.
//! Issues:
//! - CustomX509TrustManager: Implements custom TLS trust manager (kotlin-syntactic)
//! - TrustAllX509TrustManager: Insecure TLS/SSL trust manager (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CUSTOM_X509_TRUST_MANAGER: RuleMeta = RuleMeta {
    id: "CustomX509TrustManager",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TRUST_ALL_X509_TRUST_MANAGER: RuleMeta = RuleMeta {
    id: "TrustAllX509TrustManager",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_X509_TRUST_MANAGER, &TRUST_ALL_X509_TRUST_MANAGER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
