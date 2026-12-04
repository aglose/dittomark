//! lint's `FullBackupContentDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FullBackupContentDetector.kt`.
//! Issues:
//! - FullBackupContent: Valid Full Backup Content File (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static FULL_BACKUP_CONTENT: RuleMeta = RuleMeta {
    id: "FullBackupContent",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FULL_BACKUP_CONTENT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
