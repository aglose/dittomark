//! lint's `MissingIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingIdDetector.java`.
//! Issues:
//! - MissingId: Fragments should specify an id or tag (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MISSING_ID: RuleMeta = RuleMeta {
    id: "MissingId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_ID];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["fragment"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // Only `android:id` and `android:tag` count: a `tools:id`, or one without a namespace,
        // is not what the framework reads.
        if f.attrs(e).iter().any(|a| f.is_android(a) && matches!(f.local(a), b"id" | b"tag")) {
            return;
        }
        out.report(&MISSING_ID, e, f.elem(e).name_start, "This `<fragment>` tag should specify an id or a tag to preserve state across activity restarts");
    }
}
