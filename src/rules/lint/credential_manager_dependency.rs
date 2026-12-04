//! lint's `CredentialManagerDependencyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerDependencyDetector.kt`.
//! Issues:
//! - CredentialDependency: credentials-play-services-auth is Required (gradle)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CREDENTIAL_DEPENDENCY: RuleMeta = RuleMeta {
    id: "CredentialDependency",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CREDENTIAL_DEPENDENCY];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
