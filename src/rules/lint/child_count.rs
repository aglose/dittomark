//! lint's `ChildCountDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ChildCountDetector.kt`.
//! Issues:
//! - AdapterViewChildren: AdapterView cannot have children in XML (xml-local)
//! - ScrollViewCount: ScrollView can have only one child (xml-local)
//!
//! Children that are markers and not views (`<requestFocus>`, `<tag>`, `<aapt:attr>`, and data
//! binding's `<layout>`, `<data>`, `<variable>`, `<import>`) are not counted; `<include>` and
//! `<merge>` are.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ADAPTER_VIEW_CHILDREN: RuleMeta = RuleMeta {
    id: "AdapterViewChildren",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SCROLL_VIEW_COUNT: RuleMeta = RuleMeta {
    id: "ScrollViewCount",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ADAPTER_VIEW_CHILDREN, &SCROLL_VIEW_COUNT];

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
        &["ScrollView", "HorizontalScrollView", "ListView", "GridView", "android.support.v4.widget.NestedScrollView", "androidx.core.widget.NestedScrollView"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if !f.elem(e).has_child_elems {
            return;
        }
        // A scroll view may hold one view, an adapter view none.
        let adapter = matches!(f.name(e), b"ListView" | b"GridView");
        let allowed = if adapter { 0 } else { 1 };
        let mut count = 0;
        for child in f.children(e) {
            if !is_marker(f.name(child)) {
                count += 1;
                if count > allowed {
                    break;
                }
            }
        }
        if count <= allowed {
            return;
        }
        if adapter {
            out.report(&ADAPTER_VIEW_CHILDREN, e, f.elem(e).name_start, "A list/grid should have no children declared in XML");
        } else {
            out.report(&SCROLL_VIEW_COUNT, e, f.elem(e).name_start, "A scroll view can have only one child");
        }
    }
}

/// lint's `isLayoutMarkerTag(Element)`: it goes by the element's local name, so a prefix other
/// than `aapt:` on `attr` is the only one that matters.
fn is_marker(tag: &[u8]) -> bool {
    let (prefix, local) = match tag.iter().position(|&b| b == b':') {
        Some(i) => (&tag[..i], &tag[i + 1..]),
        None => (&tag[..0], tag),
    };
    matches!(local, b"requestFocus" | b"tag" | b"layout" | b"variable" | b"data" | b"import") || (local == b"attr" && prefix == b"aapt")
}
