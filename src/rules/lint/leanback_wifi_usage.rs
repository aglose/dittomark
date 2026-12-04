//! lint's `LeanbackWifiUsageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LeanbackWifiUsageDetector.kt`.
//! Issues:
//! - LeanbackUsesWifi: Using android.hardware.wifi on TV (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static LEANBACK_USES_WIFI: RuleMeta = RuleMeta {
    id: "LeanbackUsesWifi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&LEANBACK_USES_WIFI];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
