//! lint's `CipherGetInstanceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CipherGetInstanceDetector.kt`.
//! Issues:
//! - DeprecatedProvider: Using BC Provider (kotlin-syntactic)
//! - GetInstance: Cipher.getInstance with ECB (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static DEPRECATED_PROVIDER: RuleMeta = RuleMeta {
    id: "DeprecatedProvider",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GET_INSTANCE: RuleMeta = RuleMeta {
    id: "GetInstance",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEPRECATED_PROVIDER, &GET_INSTANCE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
