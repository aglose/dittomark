//! lint's `WebViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WebViewDetector.java`.
//! Issues:
//! - WebViewLayout: WebViews in wrap_content parents (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WEB_VIEW_LAYOUT: RuleMeta = RuleMeta {
    id: "WebViewLayout",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEB_VIEW_LAYOUT];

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
        &["WebView"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let Some(parent) = f.parent(e) else { return };
        // `getAttributeNodeNS(ANDROID_URI, …)`, compared by the DOM's value. The height is looked
        // at last, so it is the one named when both wrap.
        let wraps = |local: &[u8]| f.attr_uri(parent, ANDROID_URI, local).is_some_and(|a| &*f.value(a) == b"wrap_content");
        let which = if wraps(b"layout_height") {
            "layout_height"
        } else if wraps(b"layout_width") {
            "layout_width"
        } else {
            return;
        };
        out.report_element(
            &WEB_VIEW_LAYOUT,
            f,
            e,
            format!("Placing a `<WebView>` in a parent element that uses a `wrap_content {which}` can lead to subtle bugs; use `match_parent` instead"),
        );
    }
}
