//! lint's `ManifestPermissionAttributeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ManifestPermissionAttributeDetector.java`.
//! Issues:
//! - InvalidPermission: Invalid Permission Attribute (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static INVALID_PERMISSION: RuleMeta = RuleMeta {
    id: "InvalidPermission",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INVALID_PERMISSION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["permission"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // lint asks for the attribute by its local name and never looks at its namespace:
        // `permission="…"` and `tools:permission="…"` are reported like `android:permission`.
        if matches!(f.name(e), b"activity" | b"application" | b"provider" | b"service" | b"receiver" | b"activity-alias" | b"path-permission") {
            return;
        }
        out.report_attr(&INVALID_PERMISSION, e, a, "Protecting an unsupported element with a permission is a no-op and potentially dangerous");
    }
}
