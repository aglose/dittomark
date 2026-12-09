//! lint's `UseCompoundDrawableDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UseCompoundDrawableDetector.kt`.
//! Issues:
//! - UseCompoundDrawables: Node can be replaced by a TextView with compound drawables (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static USE_COMPOUND_DRAWABLES: RuleMeta = RuleMeta {
    id: "UseCompoundDrawables",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USE_COMPOUND_DRAWABLES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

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
        &["LinearLayout"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // Exactly two children: an ImageView and a TextView, in either order.
        let mut children = f.children(e);
        let (Some(first), Some(second), None) = (children.next(), children.next(), children.next()) else { return };
        let image = match (f.name(first), f.name(second)) {
            (b"ImageView", b"TextView") => first,
            (b"TextView", b"ImageView") => second,
            _ => return,
        };
        // A weight, a click target or a scale type cannot be had from a compound drawable; a
        // background on the layout would be lost.
        if f.android(image, b"layout_weight").is_some()
            || f.android(image, b"clickable").is_some()
            || f.android(image, b"focusable").is_some()
            || f.android_str(image, b"scaleType").is_some_and(|v| !v.is_empty())
            || f.android(e, b"background").is_some()
        {
            return;
        }
        out.report(&USE_COMPOUND_DRAWABLES, e, element_location(f, e), "This tag and its children can be replaced by one `<TextView/>` and a compound drawable");
    }
}
