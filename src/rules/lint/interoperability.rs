//! lint's `InteroperabilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InteroperabilityDetector.kt`.
//! Issues:
//! - KotlinPropertyAccess: Kotlin Property Access (kotlin-semantic, off by default)
//! - LambdaLast: Lambda Parameters Last (kotlin-semantic, off by default)
//! - NoHardKeywords: No Hard Kotlin Keywords (kotlin-syntactic, off by default)
//! - UnknownNullness: Unknown nullness (kotlin-syntactic, off by default)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static KOTLIN_PROPERTY_ACCESS: RuleMeta = RuleMeta {
    id: "KotlinPropertyAccess",
    origin: Origin::Lint,
    set: "Interoperability:Kotlin Interoperability",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static LAMBDA_LAST: RuleMeta = RuleMeta {
    id: "LambdaLast",
    origin: Origin::Lint,
    set: "Interoperability:Kotlin Interoperability",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static NO_HARD_KEYWORDS: RuleMeta = RuleMeta {
    id: "NoHardKeywords",
    origin: Origin::Lint,
    set: "Interoperability:Kotlin Interoperability",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNKNOWN_NULLNESS: RuleMeta = RuleMeta {
    id: "UnknownNullness",
    origin: Origin::Lint,
    set: "Interoperability:Kotlin Interoperability",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&KOTLIN_PROPERTY_ACCESS, &LAMBDA_LAST, &NO_HARD_KEYWORDS, &UNKNOWN_NULLNESS];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
