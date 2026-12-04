//! lint's `ProguardConsumerRulesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProguardConsumerRulesDetector.kt`.
//! Issues:
//! - GlobalOptionInConsumerRules: Library has global options in consumer rules (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static GLOBAL_OPTION_IN_CONSUMER_RULES: RuleMeta = RuleMeta {
    id: "GlobalOptionInConsumerRules",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&GLOBAL_OPTION_IN_CONSUMER_RULES];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
