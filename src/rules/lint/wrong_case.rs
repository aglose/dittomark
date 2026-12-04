//! lint's `WrongCaseDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongCaseDetector.java`.
//! Issues: WrongCase.
//!
//! The four layout tags that are not view classes, written with a capital: `<Fragment>`,
//! `<RequestFocus>`, `<Include>`, `<Merge>`. Only these exact spellings (`<FRAGMENT>` is some
//! view class as far as lint knows), and only in layout files.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WRONG_CASE: RuleMeta = RuleMeta {
    id: "WrongCase",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_CASE];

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
        &["Fragment", "RequestFocus", "Include", "Merge"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // `context.getNameLocation(element)`: the tag name, after the `<`.
        let tag = f.name_str(e);
        let mut correct = String::with_capacity(tag.len());
        correct.push(tag.as_bytes()[0].to_ascii_lowercase() as char);
        correct.push_str(&tag[1..]);
        out.report(&WRONG_CASE, e, f.elem(e).name_start, format!("Invalid tag `<{tag}>`; should be `<{correct}>`"));
    }
}
