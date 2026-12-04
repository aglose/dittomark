//! lint's `SecurityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SecurityDetector.java`.
//! Issues:
//! - ExportedContentProvider: Content provider does not require permission (xml-local)
//! - ExportedReceiver: Receiver does not require permission (xml-local)
//! - ExportedService: Exported service does not require permission (xml-local)
//! - GrantAllUris: Content provider shares everything (xml-local)
//! - SetWorldReadable: File.setReadable() used to make file world-readable (kotlin-syntactic)
//! - SetWorldWritable: File.setWritable() used to make file world-writable (kotlin-syntactic)
//! - WorldReadableFiles: openFileOutput() with MODE_WORLD_READABLE (kotlin-syntactic)
//! - WorldWriteableFiles: openFileOutput() with MODE_WORLD_WRITEABLE (kotlin-syntactic)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static EXPORTED_CONTENT_PROVIDER: RuleMeta = RuleMeta {
    id: "ExportedContentProvider",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static EXPORTED_RECEIVER: RuleMeta = RuleMeta {
    id: "ExportedReceiver",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static EXPORTED_SERVICE: RuleMeta = RuleMeta {
    id: "ExportedService",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRANT_ALL_URIS: RuleMeta = RuleMeta {
    id: "GrantAllUris",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SET_WORLD_READABLE: RuleMeta = RuleMeta {
    id: "SetWorldReadable",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SET_WORLD_WRITABLE: RuleMeta = RuleMeta {
    id: "SetWorldWritable",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WORLD_READABLE_FILES: RuleMeta = RuleMeta {
    id: "WorldReadableFiles",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WORLD_WRITEABLE_FILES: RuleMeta = RuleMeta {
    id: "WorldWriteableFiles",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXPORTED_CONTENT_PROVIDER, &EXPORTED_RECEIVER, &EXPORTED_SERVICE, &GRANT_ALL_URIS, &SET_WORLD_READABLE, &SET_WORLD_WRITABLE, &WORLD_READABLE_FILES, &WORLD_WRITEABLE_FILES];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
