//! lint's `LocaleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/LocaleDetector.kt`.
//! Issues:
//! - ConstantLocale: Constant Locale (kotlin-syntactic)
//! - DefaultLocale: Implied default locale in case conversion (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CONSTANT_LOCALE: RuleMeta = RuleMeta {
    id: "ConstantLocale",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DEFAULT_LOCALE: RuleMeta = RuleMeta {
    id: "DefaultLocale",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CONSTANT_LOCALE, &DEFAULT_LOCALE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
