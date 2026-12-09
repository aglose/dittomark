//! lint's `NestedScrollingWidgetDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NestedScrollingWidgetDetector.java`.
//! Issues:
//! - NestedScrolling: Nested scrolling widgets (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NESTED_SCROLLING: RuleMeta = RuleMeta {
    id: "NestedScrolling",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NESTED_SCROLLING];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Whether a tag is one of the scrolling widgets the detector visits, and if so whether it
/// scrolls vertically.
#[inline]
fn vertical(tag: &[u8]) -> Option<bool> {
    match tag {
        b"ScrollView" | b"ListView" | b"GridView" => Some(true),
        b"Gallery" | b"HorizontalScrollView" => Some(false),
        _ => None,
    }
}

/// Where lint's `getElementLocation(element)` points: at the element (its `<`) when the whole of
/// it, end tag included, is on one line, and otherwise at its tag name.
#[inline]
fn element_location(f: &XmlFile, e: u32) -> u32 {
    let el = f.elem(e);
    if f.line_of(el.start) == f.line_of(el.close_end) {
        el.start
    } else {
        el.name_start
    }
}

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
        &["ScrollView", "ListView", "GridView", "Gallery", "HorizontalScrollView"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let Some(is_vertical) = vertical(f.name(e)) else { return };
        // lint counts the scrolling widgets it is inside of, per direction, this one included
        // (incremented in visitElement, decremented in visitElementAfter): the same as counting
        // them on the way up. `outer` is the nearest one around this element that scrolls the
        // same way.
        let (mut verticals, mut horizontals) = if is_vertical { (1u32, 0u32) } else { (0, 1) };
        let mut outer = None;
        let mut up = f.parent(e);
        while let Some(p) = up {
            if let Some(v) = vertical(f.name(p)) {
                if v {
                    verticals += 1;
                } else {
                    horizontals += 1;
                }
                if v == is_vertical && outer.is_none() {
                    outer = Some(p);
                }
            }
            up = f.parent(p);
        }
        let Some(outer) = outer else { return };
        // lint's quirk: the wording goes by whether more than one *vertical* widget is open, not
        // by the direction of this element, so a Gallery in a HorizontalScrollView in a ListView
        // in a ScrollView is called "vertically scrolling".
        let direction = if verticals > 1 { "vertically" } else { "horizontally" };
        debug_assert!(verticals > 1 || horizontals > 1);
        out.report(
            &NESTED_SCROLLING,
            e,
            element_location(f, e),
            format!("The {direction} scrolling `{}` should not contain another {direction} scrolling widget (`{}`)", f.name_str(outer), f.name_str(e)),
        );
    }
}
