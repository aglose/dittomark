//! lint's `ProguardConsumerRulesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ProguardConsumerRulesDetector.kt`.
//! Issues:
//! - GlobalOptionInConsumerRules: Library has global options in consumer rules (gradle)
//!
//! Not ported. The findings are about the consumer keep rules (`proguard.txt`) inside the
//! resolved AAR dependencies of the project (`LintModelAndroidLibrary.proguardRules`), files that are
//! not in the project's sources.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "GlobalOptionInConsumerRules",
        "absent from Android lint 8.9.0 (tools.lint-checks.jar); reads consumer keep rules shipped inside resolved AAR dependencies",
    ),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
