//! lint's `ServiceCastDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ServiceCastDetector.kt`.
//! Issues:
//! - ServiceCast: Wrong system service casts (kotlin-syntactic)
//! - WifiManagerLeak: WifiManager Leak (kotlin-semantic)
//! - WifiManagerPotentialLeak: WifiManager Potential Leak (kotlin-semantic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SERVICE_CAST: RuleMeta = RuleMeta {
    id: "ServiceCast",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WIFI_MANAGER_LEAK: RuleMeta = RuleMeta {
    id: "WifiManagerLeak",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WIFI_MANAGER_POTENTIAL_LEAK: RuleMeta = RuleMeta {
    id: "WifiManagerPotentialLeak",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SERVICE_CAST, &WIFI_MANAGER_LEAK, &WIFI_MANAGER_POTENTIAL_LEAK];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
