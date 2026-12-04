//! lint's `RegisterReceiverFlagDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RegisterReceiverFlagDetector.kt`.
//! Issues:
//! - UnspecifiedRegisterReceiverFlag: Missing registerReceiver() exported flag (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNSPECIFIED_REGISTER_RECEIVER_FLAG: RuleMeta = RuleMeta {
    id: "UnspecifiedRegisterReceiverFlag",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSPECIFIED_REGISTER_RECEIVER_FLAG];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
