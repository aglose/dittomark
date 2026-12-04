//! lint's `CredentialManagerDigitalAssetLinkDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerDigitalAssetLinkDetector.kt`.
//! Issues:
//! - CredManMissingDal: Missing Digital Asset Link for Credential Manager (xml-cross)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CRED_MAN_MISSING_DAL: RuleMeta = RuleMeta {
    id: "CredManMissingDal",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CRED_MAN_MISSING_DAL];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
