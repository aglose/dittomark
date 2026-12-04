//! lint's `MissingPrefixDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingPrefixDetector.kt`.
//! Issues: MissingPrefix.
//!
//! An attribute written without a namespace prefix (`text="…"` for `android:text="…"`), in the
//! resource files whose attributes are all framework ones, and in manifests.
//!
//! The detector's other branch, a namespace declared again on an inner element of a layout, is
//! reported by lint under `UnusedNamespace`; it is in `namespace.rs`, with that issue.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MISSING_PREFIX: RuleMeta = RuleMeta {
    id: "MissingPrefix",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_PREFIX];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // `Other` for `interpolator`, the one folder type of lint's list that has no kind of its
        // own; the folder name is checked below.
        &[XmlKind::Manifest, XmlKind::Layout, XmlKind::Menu, XmlKind::Drawable, XmlKind::Anim, XmlKind::Animator, XmlKind::Color, XmlKind::Other]
    }

    fn attributes(&self) -> &'static [&'static str] {
        ALL
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        // Only attributes in no namespace: no prefix. (`xmlns` itself, the default namespace
        // declaration, is in the namespace of namespace declarations.)
        let name = f.attr_name(a);
        if name.contains(&b':') || matches!(name, b"class" | b"style" | b"layout" | b"package" | b"coreApp" | b"split" | b"xmlns") {
            return;
        }
        match f.kind {
            // In a manifest lint knows no folder type, and so no custom views.
            XmlKind::Manifest => {}
            XmlKind::Layout => {
                // A data binding layout: its directives look like views but are not.
                if is_custom_view(f.name(e)) || f.name(0) == b"layout" {
                    return;
                }
            }
            XmlKind::Other => {
                if split_folder(f.folder()).0 != "interpolator" || is_custom_view(f.name(e)) {
                    return;
                }
            }
            _ => {
                if is_custom_view(f.name(e)) {
                    return;
                }
            }
        }
        if in_namespace(f, e) {
            // For example `<aapt:attr name="android:drawable">`.
            return;
        }
        out.report_attr(&MISSING_PREFIX, e, a, "Attribute is missing the Android namespace prefix");
    }
}

/// A custom view may have attributes of its own. `<view class="…">` is one; so is any tag with a
/// package that is not the framework's (the support libraries and androidx count as custom, but
/// ConstraintLayout and its Guideline, under either name, do not).
fn is_custom_view(tag: &[u8]) -> bool {
    if tag == b"view" {
        return true;
    }
    if !tag.contains(&b'.') {
        return false;
    }
    if matches!(
        tag,
        b"android.support.constraint.ConstraintLayout"
            | b"androidx.constraintlayout.widget.ConstraintLayout"
            | b"android.support.constraint.Guideline"
            | b"androidx.constraintlayout.widget.Guideline"
    ) {
        return false;
    }
    !tag.starts_with(b"android.") || tag.starts_with(b"android.support.")
}

/// Whether the element is in some namespace: its tag has a prefix, or a default namespace
/// (`xmlns="…"`, not empty) is declared on it or, nearest first, on an element around it.
fn in_namespace(f: &XmlFile, e: u32) -> bool {
    if f.name(e).contains(&b':') {
        return true;
    }
    let mut cur = Some(e);
    while let Some(el) = cur {
        if let Some(v) = f.attr_str(el, b"xmlns") {
            return !v.is_empty();
        }
        cur = f.parent(el);
    }
    false
}
