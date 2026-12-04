//! lint's `CredentialManagerMisuseDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerMisuseDetector.kt`.
//! Issues:
//! - CredentialManagerMisuse: Misuse of Credential Manager API (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CREDENTIAL_MANAGER_MISUSE: RuleMeta = RuleMeta {
    id: "CredentialManagerMisuse",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CREDENTIAL_MANAGER_MISUSE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
