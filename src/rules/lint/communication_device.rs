//! lint's `CommunicationDeviceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CommunicationDeviceDetector.kt`.
//! Issues:
//! - SetAndClearCommunicationDevice: Clearing communication device (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SET_AND_CLEAR_COMMUNICATION_DEVICE: RuleMeta = RuleMeta {
    id: "SetAndClearCommunicationDevice",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SET_AND_CLEAR_COMMUNICATION_DEVICE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
