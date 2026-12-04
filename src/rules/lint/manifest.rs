//! lint's `ManifestDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ManifestDetector.kt`.
//! Issues:
//! - AppIndexingService: App Indexing Background Services (xml-local)
//! - MissingApplicationIcon: Missing application icon (xml-local)
//! - DataExtractionRules: Missing data extraction rules (xml-local)
//! - DeviceAdmin: Malformed Device Admin (xml-local)
//! - DuplicateActivity: Activity registered more than once (xml-local)
//! - DuplicateUsesFeature: Feature declared more than once (xml-local)
//! - GradleOverrides: Value overridden by Gradle build script (gradle)
//! - IllegalResourceRef: Name and version must be integer or string, not resource (xml-local)
//! - MipmapIcons: Use Mipmap Launcher Icons (xml-local)
//! - MockLocation: Using mock location provider in production (gradle)
//! - MultipleUsesSdk: Multiple <uses-sdk> elements in the manifest (xml-local)
//! - ManifestOrder: Incorrect order of elements in manifest (xml-local)
//! - RedundantLabel: Redundant label on activity (xml-local)
//! - MissingVersion: Missing application name/version (gradle)
//! - UniquePermission: Permission names are not unique (xml-local)
//! - WearableBindListener: Usage of Android Wear BIND_LISTENER is deprecated (xml-local)
//! - WrongManifestParent: Wrong manifest parent (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static APP_INDEXING_SERVICE: RuleMeta = RuleMeta {
    id: "AppIndexingService",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_APPLICATION_ICON: RuleMeta = RuleMeta {
    id: "MissingApplicationIcon",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DATA_EXTRACTION_RULES: RuleMeta = RuleMeta {
    id: "DataExtractionRules",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DEVICE_ADMIN: RuleMeta = RuleMeta {
    id: "DeviceAdmin",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DUPLICATE_ACTIVITY: RuleMeta = RuleMeta {
    id: "DuplicateActivity",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static DUPLICATE_USES_FEATURE: RuleMeta = RuleMeta {
    id: "DuplicateUsesFeature",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_OVERRIDES: RuleMeta = RuleMeta {
    id: "GradleOverrides",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ILLEGAL_RESOURCE_REF: RuleMeta = RuleMeta {
    id: "IllegalResourceRef",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MIPMAP_ICONS: RuleMeta = RuleMeta {
    id: "MipmapIcons",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MOCK_LOCATION: RuleMeta = RuleMeta {
    id: "MockLocation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MULTIPLE_USES_SDK: RuleMeta = RuleMeta {
    id: "MultipleUsesSdk",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static MANIFEST_ORDER: RuleMeta = RuleMeta {
    id: "ManifestOrder",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static REDUNDANT_LABEL: RuleMeta = RuleMeta {
    id: "RedundantLabel",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static MISSING_VERSION: RuleMeta = RuleMeta {
    id: "MissingVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNIQUE_PERMISSION: RuleMeta = RuleMeta {
    id: "UniquePermission",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WEARABLE_BIND_LISTENER: RuleMeta = RuleMeta {
    id: "WearableBindListener",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WRONG_MANIFEST_PARENT: RuleMeta = RuleMeta {
    id: "WrongManifestParent",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_INDEXING_SERVICE, &MISSING_APPLICATION_ICON, &DATA_EXTRACTION_RULES, &DEVICE_ADMIN, &DUPLICATE_ACTIVITY, &DUPLICATE_USES_FEATURE, &GRADLE_OVERRIDES, &ILLEGAL_RESOURCE_REF, &MIPMAP_ICONS, &MOCK_LOCATION, &MULTIPLE_USES_SDK, &MANIFEST_ORDER, &REDUNDANT_LABEL, &MISSING_VERSION, &UNIQUE_PERMISSION, &WEARABLE_BIND_LISTENER, &WRONG_MANIFEST_PARENT];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
