//! lint's `ShortcutUsageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ShortcutUsageDetector.kt`.
//! Issues:
//! - ReportShortcutUsage: Report shortcut usage (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static REPORT_SHORTCUT_USAGE: RuleMeta = RuleMeta {
    id: "ReportShortcutUsage",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REPORT_SHORTCUT_USAGE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
