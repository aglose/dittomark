//! lint's `DateFormatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DateFormatDetector.kt`.
//! Issues:
//! - SimpleDateFormat: Implied locale in date format (kotlin-syntactic)
//! - WeekBasedYear: Week Based Year (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SIMPLE_DATE_FORMAT: RuleMeta = RuleMeta {
    id: "SimpleDateFormat",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WEEK_BASED_YEAR: RuleMeta = RuleMeta {
    id: "WeekBasedYear",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SIMPLE_DATE_FORMAT, &WEEK_BASED_YEAR];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
