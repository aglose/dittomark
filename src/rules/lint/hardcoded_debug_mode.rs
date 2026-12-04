//! lint's `HardcodedDebugModeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/HardcodedDebugModeDetector.java`.
//! Issues: HardcodedDebugMode.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUE: RuleMeta = RuleMeta {
    id: "HardcodedDebugMode",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ISSUE];

/// Issues of this detector that lintel does not report, with the reason for each.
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
        &["debuggable"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.is_android(a) {
            out.report_attr(&ISSUE, e, a, "Avoid hardcoding the debug mode; leaving it out allows debug and release builds to automatically assign one");
        }
    }
}
