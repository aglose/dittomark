//! lint's `UnsafeBroadcastReceiverDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeBroadcastReceiverDetector.java`.
//! Issues:
//! - UnsafeProtectedBroadcastReceiver: Unsafe Protected BroadcastReceiver (xml-cross)
//! - UnprotectedSMSBroadcastReceiver: Unprotected SMS BroadcastReceiver (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNSAFE_PROTECTED_BROADCAST_RECEIVER: RuleMeta = RuleMeta {
    id: "UnsafeProtectedBroadcastReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNPROTECTED_SMS_BROADCAST_RECEIVER: RuleMeta = RuleMeta {
    id: "UnprotectedSMSBroadcastReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSAFE_PROTECTED_BROADCAST_RECEIVER, &UNPROTECTED_SMS_BROADCAST_RECEIVER];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
