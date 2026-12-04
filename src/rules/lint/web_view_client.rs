//! lint's `WebViewClientDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WebViewClientDetector.kt`.
//! Issues:
//! - WebViewClientOnReceivedSslError: Proceeds with the HTTPS connection despite SSL errors (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static WEB_VIEW_CLIENT_ON_RECEIVED_SSL_ERROR: RuleMeta = RuleMeta {
    id: "WebViewClientOnReceivedSslError",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEB_VIEW_CLIENT_ON_RECEIVED_SSL_ERROR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
