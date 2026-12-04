//! lint's `PropertyFileDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PropertyFileDetector.kt`.
//! Issues:
//! - PropertyEscape: Incorrect property escapes (gradle)
//! - UsingHttp: Using HTTP instead of HTTPS (gradle)
//! - ProxyPassword: Proxy Password in Cleartext (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static PROPERTY_ESCAPE: RuleMeta = RuleMeta {
    id: "PropertyEscape",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static USING_HTTP: RuleMeta = RuleMeta {
    id: "UsingHttp",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PROXY_PASSWORD: RuleMeta = RuleMeta {
    id: "ProxyPassword",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PROPERTY_ESCAPE, &USING_HTTP, &PROXY_PASSWORD];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
