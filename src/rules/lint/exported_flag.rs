//! lint's `ExportedFlagDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ExportedFlagDetector.kt`.
//! Issues:
//! - IntentFilterExportedReceiver: Unspecified android:exported in manifest (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static INTENT_FILTER_EXPORTED_RECEIVER: RuleMeta = RuleMeta {
    id: "IntentFilterExportedReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INTENT_FILTER_EXPORTED_RECEIVER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
