//! lint's `NfcTechListDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NfcTechListDetector.java`.
//! Issues:
//! - NfcTechWhitespace: Whitespace in NFC tech lists (xml-local)
//!
//! A `<tech>` in a `<tech-list>` of a `res/xml` file whose only child node is a text node whose
//! value (decoded) has white space (`String.trim`'s: anything up to U+0020) at either end. A
//! comment, a CDATA section or an element beside the text makes it more than one node: nothing
//! is reported.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NFC_TECH_WHITESPACE: RuleMeta = RuleMeta {
    id: "NfcTechWhitespace",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NFC_TECH_WHITESPACE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Xml]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["tech"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let Some(parent) = f.parent(e) else { return };
        let el = f.elem(e);
        if f.name(parent) != b"tech-list" || el.has_child_elems {
            return;
        }
        // Exactly one child node, and a text node: no comment inside, one text node, not CDATA.
        if f.doc.comments.iter().any(|&(s, _)| s > el.open_end && s < el.content_end) {
            return;
        }
        let mut nodes = f.text_nodes(e);
        let Some(node) = nodes.next() else { return };
        if node.cdata || nodes.next().is_some() {
            return;
        }
        let value = f.node_value(&node);
        let (Some(&first), Some(&last)) = (value.first(), value.last()) else { return };
        if first <= b' ' || last <= b' ' {
            let pos = f.text_location(&node);
            out.report_line_col(&NFC_TECH_WHITESPACE, e, pos.line, pos.col, "There should not be any whitespace inside `<tech>` elements");
        }
    }
}
