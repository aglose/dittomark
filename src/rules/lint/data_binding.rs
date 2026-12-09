//! lint's `DataBindingDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DataBindingDetector.kt`.
//! Issues:
//! - XmlEscapeNeeded: Missing XML Escape (xml-local)
//!
//! lint looks for a `<` in the raw text of a data binding expression (`@{…}`, `@={…}`) or of a
//! `<variable type="…">`, from the attribute's name to its closing quote. In a file lint's parser
//! accepts that never happens (a literal `<` in an attribute value is not well-formed XML, and lint
//! analyses no such file; the engine skips those files too), so on lint's command line this issue
//! does not report. The check is still lint's, as written: it says the same, which is nothing.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static XML_ESCAPE_NEEDED: RuleMeta = RuleMeta {
    id: "XmlEscapeNeeded",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&XML_ESCAPE_NEEDED];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    // A `LayoutDetector`: layout folders only.
    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout]
    }

    fn attributes(&self) -> &'static [&'static str] {
        ALL
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // `attribute.value` (the DOM's), and the element's and attribute's qualified names.
        let value = f.value(a);
        let binding = value.starts_with(b"@{") || value.starts_with(b"@={");
        if !binding && !(f.name(e) == b"variable" && f.attr_name(a) == b"type") {
            return;
        }
        // `getNodeStartOffset` .. `getNodeEndOffset` of an attribute: its name to past its
        // closing quote.
        let end = (a.value_end as usize + 1).min(f.src.len());
        if f.src[a.name_start as usize..end].contains(&b'<') {
            out.report_value(&XML_ESCAPE_NEEDED, e, a, "`<` must be escaped (as `&lt;`) in attribute values");
        }
    }
}
