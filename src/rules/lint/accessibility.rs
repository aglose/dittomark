//! lint's `AccessibilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AccessibilityDetector.java`.
//! Issues:
//! - ContentDescription: Image without contentDescription (xml-local)
//!
//! Two scanners in one detector. The element one looks at the four image widgets and wants an
//! `android:contentDescription` that says something. The attribute one is called for every
//! attribute whose *local* name is `contentDescription`, on any element and in any namespace
//! (lint dispatches attributes by local name and this detector does not test the namespace), and
//! reports it when the element also has an `android:hint`; so `app:contentDescription` and even
//! `tools:contentDescription` next to a hint are reported, as lint reports them.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CONTENT_DESCRIPTION: RuleMeta = RuleMeta {
    id: "ContentDescription",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CONTENT_DESCRIPTION];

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
        &[
            "ImageButton",
            "ImageView",
            "android.support.design.widget.FloatingActionButton",
            "com.google.android.material.floatingactionbutton.FloatingActionButton",
        ]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["contentDescription"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.android(e, b"hint").is_some() {
            out.report_attr(&CONTENT_DESCRIPTION, e, a, "Do not set both `contentDescription` and `hint`: the `contentDescription` will mask the `hint`");
        }
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        match f.android(e, b"contentDescription") {
            None => {
                // Views that are explicitly not important for accessibility need none.
                if f.android(e, b"importantForAccessibility").is_some_and(|a| super::hardcoded_values::value_is(f, a, b"no")) {
                    return;
                }
                out.report(&CONTENT_DESCRIPTION, e, f.elem(e).name_start, "Missing `contentDescription` attribute on image");
            }
            Some(a) => {
                // `TODO` is what lint's own quickfix writes.
                if a.value_start == a.value_end || super::hardcoded_values::value_is(f, a, b"TODO") {
                    out.report_attr(&CONTENT_DESCRIPTION, e, a, "Empty `contentDescription` attribute on image");
                }
            }
        }
    }
}
