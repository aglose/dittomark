//! lint's `NetworkSecurityConfigDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NetworkSecurityConfigDetector.java`.
//! Issues:
//! - AcceptsUserCertificates: Allowing User Certificates (xml-local)
//! - InsecureBaseConfiguration: Insecure Base Configuration (xml-local)
//! - NetworkSecurityConfig: Valid Network Security Config File (xml-local)
//! - MissingBackupPin: Missing Backup Pin (xml-local)
//! - PinSetExpiry: Validate <pin-set> expiration attribute (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ACCEPTS_USER_CERTIFICATES: RuleMeta = RuleMeta {
    id: "AcceptsUserCertificates",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static INSECURE_BASE_CONFIGURATION: RuleMeta = RuleMeta {
    id: "InsecureBaseConfiguration",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static NETWORK_SECURITY_CONFIG: RuleMeta = RuleMeta {
    id: "NetworkSecurityConfig",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_BACKUP_PIN: RuleMeta = RuleMeta {
    id: "MissingBackupPin",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static PIN_SET_EXPIRY: RuleMeta = RuleMeta {
    id: "PinSetExpiry",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ACCEPTS_USER_CERTIFICATES, &INSECURE_BASE_CONFIGURATION, &NETWORK_SECURITY_CONFIG, &MISSING_BACKUP_PIN, &PIN_SET_EXPIRY];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
