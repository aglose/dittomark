//! lint's `NonInternationalizedSmsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NonInternationalizedSmsDetector.java`.
//! Issues:
//! - UnlocalizedSms: SMS phone number missing country code (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static UNLOCALIZED_SMS: RuleMeta = RuleMeta {
    id: "UnlocalizedSms",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNLOCALIZED_SMS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
