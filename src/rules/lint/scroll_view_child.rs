//! lint's `ScrollViewChildDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ScrollViewChildDetector.kt`.
//! Issues:
//! - ScrollViewSize: ScrollView size validation (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SCROLL_VIEW_SIZE: RuleMeta = RuleMeta {
    id: "ScrollViewSize",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SCROLL_VIEW_SIZE];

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
        &["ScrollView", "HorizontalScrollView"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let attribute: &str = if f.name(e) == b"HorizontalScrollView" { "layout_width" } else { "layout_height" };
        for child in f.children(e) {
            // lint's quirk: a child without the attribute ends the check of the whole scroll view
            // (`?: return` inside the loop), so children after it are not looked at.
            let Some(size) = f.android(child, attribute.as_bytes()) else { return };
            let value = f.attr_value(size);
            if (value == b"fill_parent" || value == b"match_parent") && !f.children(child).any(|c| f.name(c) == b"WebView") {
                out.report_attr(&SCROLL_VIEW_SIZE, child, size, format!("This {} should use `android:{attribute}=\"wrap_content\"`", f.name_str(child)));
            }
        }
    }
}
