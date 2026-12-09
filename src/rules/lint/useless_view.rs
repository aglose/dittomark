//! lint's `UselessViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UselessViewDetector.java`.
//! Issues:
//! - UselessLeaf: Unnecessary leaf layout (xml-local)
//! - UselessParent: Unnecessary parent layout (xml-local)
//!
//! Both are decided from the element, its attributes and its parent. `style` is the attribute
//! without a namespace, as in lint (`hasAttribute`); everything else is asked for in the Android
//! namespace, so a `tools:id` does not count as an id.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static USELESS_LEAF: RuleMeta = RuleMeta {
    id: "UselessLeaf",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static USELESS_PARENT: RuleMeta = RuleMeta {
    id: "UselessParent",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USELESS_LEAF, &USELESS_PARENT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The view groups lint looks at. Others (`ListView`, `TabHost`, `merge`, …) are left alone, both
/// as the layout that might go and as its parent.
const CONTAINERS: &[&str] = &[
    "AbsoluteLayout",
    "FrameLayout",
    "GridLayout",
    "GridView",
    "HorizontalScrollView",
    "ImageSwitcher",
    "LinearLayout",
    "RadioGroup",
    "RelativeLayout",
    "ScrollView",
    "SlidingDrawer",
    "StackView",
    "TableLayout",
    "TableRow",
    "TextSwitcher",
    "ViewAnimator",
    "ViewFlipper",
    "ViewSwitcher",
];

const PADDINGS: &[&[u8]] = &[b"padding", b"paddingLeft", b"paddingRight", b"paddingTop", b"paddingBottom", b"paddingStart", b"paddingEnd"];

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
        CONTAINERS
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // The root can never go.
        let Some(parent) = f.parent(e) else { return };
        if f.elem(e).has_child_elems {
            useless_parent(f, e, parent, out);
        } else {
            useless_leaf(f, e, parent, out);
        }
    }
}

/// `android:fitsSystemWindows="true"` on the parent: lint leaves its children alone.
fn fits_system_windows(f: &XmlFile, e: u32) -> bool {
    f.android_str(e, b"fitsSystemWindows") == Some(b"true")
}

/// Any attribute that is a data binding expression: the view may be driven from code.
fn has_data_binding(f: &XmlFile, e: u32) -> bool {
    f.attrs(e).iter().any(|a| {
        let v = f.attr_value(a);
        v.starts_with(b"@{") || v.starts_with(b"@={")
    })
}

fn useless_leaf(f: &XmlFile, e: u32, parent: u32, out: &mut Sink) {
    let mut plain = true;
    for a in f.attrs(e) {
        let name = f.attr_name(a);
        if name == b"style" || (f.is_android(a) && matches!(f.local(a), b"id" | b"background" | b"tag")) {
            plain = false;
            break;
        }
    }
    if !plain || has_data_binding(f, e) || fits_system_windows(f, parent) {
        return;
    }
    out.report(
        &USELESS_LEAF,
        e,
        f.elem(e).name_start,
        format!("This `{}` view is unnecessary (no children, no `background`, no `id`, no `style`)", f.name_str(e)),
    );
}

fn useless_parent(f: &XmlFile, e: u32, parent: u32, out: &mut Sink) {
    let parent_tag = f.name_str(parent);
    // A scroll view needs its one child, and what a `<merge>` holds goes into another layout.
    // Parents lint does not list (`TabHost`, `GestureOverlayView`, custom views) are left alone.
    if parent_tag == "ScrollView" || parent_tag == "HorizontalScrollView" || !CONTAINERS.contains(&parent_tag) {
        return;
    }
    // An only child: the parent's subtree is this element's subtree and nothing else.
    if f.elem(parent).end != f.elem(e).end || parent + 1 != e {
        return;
    }
    let node_bg = f.android(e, b"background").is_some();
    let parent_bg = f.android(parent, b"background").is_some();
    // Two backgrounds may both show (transparency, padding); a style may set anything.
    if (node_bg && parent_bg) || f.attr(e, b"style").is_some() || f.attr(parent, b"style").is_some() {
        return;
    }
    // Padding inside a parent's background is visible. lint's list has no `paddingHorizontal` or
    // `paddingVertical`, so those do not keep the layout.
    if parent_bg && f.attrs(e).iter().any(|a| f.is_android(a) && PADDINGS.contains(&f.local(a))) {
        return;
    }
    if fits_system_windows(f, parent) || has_data_binding(f, e) {
        return;
    }
    let has_id = f.android(e, b"id").is_some();
    let mut message = format!(
        "This `{}` layout or its `{}` parent is {}unnecessary",
        f.name_str(e),
        parent_tag,
        if has_id { "possibly " } else { "" }
    );
    if node_bg || parent_bg {
        message.push_str("; transfer the `background` attribute to the other view");
    }
    out.report(&USELESS_PARENT, e, f.elem(e).name_start, message);
}
