//! lint's `TitleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TitleDetector.java`.
//! Issues:
//! - MenuTitle: Missing menu title (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MENU_TITLE: RuleMeta = RuleMeta {
    id: "MenuTitle",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MENU_TITLE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Menu]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["item"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.android(e, b"title").is_some() {
            return;
        }
        if f.android(e, b"visible").is_some_and(|a| super::hardcoded_values::value_is(f, a, b"false")) {
            return;
        }
        out.report(&MENU_TITLE, e, f.elem(e).name_start, "Menu items should specify a `title`");
    }
}
