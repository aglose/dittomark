//! lint's `PackageVisibilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PackageVisibilityDetector.kt`.
//! Issues:
//! - QueryAllPackagesPermission: Using the QUERY_ALL_PACKAGES permission (xml-local)
//! - QueryPermissionsNeeded: Using APIs affected by query permissions (not ported)
//!
//! lint reports the permission only if the main project's `targetSdkVersion` is at least 30
//! (`targetSdkAtLeast(30)`): the place is noted as a fact and `finish` decides with
//! `security::main_target_sdk`, which says how the level is found.

use super::security::main_target_sdk;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static QUERY_ALL_PACKAGES_PERMISSION: RuleMeta = RuleMeta {
    id: "QueryAllPackagesPermission",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&QUERY_ALL_PACKAGES_PERMISSION];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "QueryPermissionsNeeded",
    "needs the resolved owner of the call (a member of android.content.pm.PackageManager or android.content.Intent, or of a subclass; the receiver is usually `packageManager` or an implicit `this`) and the merged manifest, library manifests included, to see whether it has `<queries>`",
)];

/// `<uses-permission android:name="android.permission.QUERY_ALL_PACKAGES">`, at the attribute.
const QUERY_ALL_PACKAGES: u16 = 1;

/// The API level that introduced package visibility restrictions (Android 11).
const INITIAL_API: i64 = 30;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-permission"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
        if *f.value(a) == *b"android.permission.QUERY_ALL_PACKAGES" {
            // `context.getLocation(permission)`: the attribute.
            out.fact(QUERY_ALL_PACKAGES, e, a.name_start, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(QUERY_ALL_PACKAGES) {
            if main_target_sdk(p, fact.file).is_some_and(|target| target >= INITIAL_API) {
                out.report(
                    &QUERY_ALL_PACKAGES_PERMISSION,
                    fact,
                    "A `<queries>` declaration should generally be used instead of QUERY_ALL_PACKAGES; see https://g.co/dev/packagevisibility for details",
                );
            }
        }
    }
}
