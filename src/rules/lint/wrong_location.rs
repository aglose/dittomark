//! lint's `WrongLocationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongLocationDetector.kt`.
//! Issues: WrongFolder.
//!
//! A file in a `layout` folder whose document element is `<resources>`: a values file (a layout
//! alias, say) put in the wrong place.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WRONG_FOLDER: RuleMeta = RuleMeta {
    id: "WrongFolder",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_FOLDER];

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
        &["resources"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // lint looks at the document element only (`visitDocument`), and compares its tag name
        // as written: `<x:resources>` (which the engine sends here by its local name) is not one.
        if f.root() == Some(e) && f.name(e) == b"resources" {
            // `getElementLocation(root)`: the `<` when the whole element fits on one line,
            // otherwise its tag name.
            out.report_element(&WRONG_FOLDER, f, e, "This file should be placed in a `values`/ folder, not a `layout`/ folder");
        }
    }
}
