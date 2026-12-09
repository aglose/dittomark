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
        // Matched, as lint matches `getApplicableElements()`, by the element's DOM local name:
        // `<x:Fragment>` comes here too.
        &["Fragment", "RequestFocus", "Include", "Merge"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // `context.getNameLocation(element)`: the tag name, after the `<`. The message has the
        // tag name as written, prefix included (`<x:Fragment>` "should be" `<x:Fragment>`).
        let tag = f.name_str(e);
        // `Character.toLowerCase(tag.charAt(0)) + tag.substring(1)`: the first character (of a
        // prefix, if there is one) in lower case.
        let mut chars = tag.chars();
        let first = chars.next().unwrap_or(' ');
        let mut lower = first.to_lowercase();
        let first = match (lower.next(), lower.next()) {
            (Some(c), None) => c,
            _ => first,
        };
        let mut correct = String::with_capacity(tag.len());
        correct.push(first);
        correct.push_str(chars.as_str());
        out.report(&WRONG_CASE, e, f.elem(e).name_start, format!("Invalid tag `<{tag}>`; should be `<{correct}>`"));
    }
}
