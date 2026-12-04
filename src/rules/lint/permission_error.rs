//! lint's `PermissionErrorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PermissionErrorDetector.kt`.
//! Issues:
//! - CustomPermissionTypo: Permission appears to be a custom permission with a typo (xml-local)
//! - KnownPermissionError: Value specified for permission is a known error (xml-local)
//! - PermissionNamingConvention: Permission name does not follow recommended convention (xml-local, off by default)
//! - ReservedSystemPermission: Permission name is a reserved Android permission (xml-local)
//! - SystemPermissionTypo: Permission appears to be a standard permission with a typo (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static CUSTOM_PERMISSION_TYPO: RuleMeta = RuleMeta {
    id: "CustomPermissionTypo",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static KNOWN_PERMISSION_ERROR: RuleMeta = RuleMeta {
    id: "KnownPermissionError",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static PERMISSION_NAMING_CONVENTION: RuleMeta = RuleMeta {
    id: "PermissionNamingConvention",
    origin: Origin::Lint,
    set: "Security",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static RESERVED_SYSTEM_PERMISSION: RuleMeta = RuleMeta {
    id: "ReservedSystemPermission",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SYSTEM_PERMISSION_TYPO: RuleMeta = RuleMeta {
    id: "SystemPermissionTypo",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_PERMISSION_TYPO, &KNOWN_PERMISSION_ERROR, &PERMISSION_NAMING_CONVENTION, &RESERVED_SYSTEM_PERMISSION, &SYSTEM_PERMISSION_TYPO];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
