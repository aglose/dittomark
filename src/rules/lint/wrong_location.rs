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

/// Issues of this detector that lintel does not report, with the reason for each.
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
        // lint looks at the document element only (`visitDocument`).
        if f.root() == Some(e) {
            // `getElementLocation(root)`: the whole element when it fits on one line (so the
            // `<`), otherwise only its tag name.
            let el = f.elem(e);
            let at = if f.line_of(el.start) == f.line_of(el.close_end) { el.start } else { el.name_start };
            out.report(&WRONG_FOLDER, e, at, "This file should be placed in a `values`/ folder, not a `layout`/ folder");
        }
    }
}
