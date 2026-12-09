//! lint's `SignatureOrSystemDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SignatureOrSystemDetector.java`.
//! Issues:
//! - SignatureOrSystemPermissions: Declaring signatureOrSystem permissions (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SIGNATURE_OR_SYSTEM_PERMISSIONS: RuleMeta = RuleMeta {
    id: "SignatureOrSystemPermissions",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SIGNATURE_OR_SYSTEM_PERMISSIONS];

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
        &["protectionLevel"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // lint asks for the attribute by its local name and never looks at its namespace or at the
        // element it is on; the DOM's value (references decoded) is compared whole, so
        // `signatureOrSystem|privileged` passes.
        if f.value(a).as_ref() == b"signatureOrSystem" {
            out.report_attr(&SIGNATURE_OR_SYSTEM_PERMISSIONS, e, a, "`protectionLevel` should probably not be set to `signatureOrSystem`");
        }
    }
}
