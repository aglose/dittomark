//! lint's `WrongImportDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongImportDetector.java`.
//! Issues:
//! - SuspiciousImport: 'import android.R' statement (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static SUSPICIOUS_IMPORT: RuleMeta = RuleMeta {
    id: "SuspiciousImport",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SUSPICIOUS_IMPORT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
