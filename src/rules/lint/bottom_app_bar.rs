//! lint's `BottomAppBarDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/BottomAppBarDetector.kt`.
//! Issues:
//! - BottomAppBar: BottomAppBar Problems (xml-local)

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static BOTTOM_APP_BAR: RuleMeta = RuleMeta {
    id: "BottomAppBar",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&BOTTOM_APP_BAR];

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
        &[OLD_BOTTOM_APP_BAR, NEW_BOTTOM_APP_BAR]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        // `element.parentNode?.nodeName`: the root's parent is the document (`#document`).
        let parent = f.parent(e).map(|p| f.name(p));
        if parent == Some(OLD_COORDINATOR_LAYOUT.as_bytes()) || parent == Some(NEW_COORDINATOR_LAYOUT.as_bytes()) {
            return;
        }
        let coordinator = if f.name(e) == OLD_BOTTOM_APP_BAR.as_bytes() { OLD_COORDINATOR_LAYOUT } else { NEW_COORDINATOR_LAYOUT };
        // `context.getNameLocation(element)`.
        out.report(&BOTTOM_APP_BAR, e, f.elem(e).name_start, format!("This `BottomAppBar` must be wrapped in a `CoordinatorLayout` (`{coordinator}`)"));
    }
}

const OLD_BOTTOM_APP_BAR: &str = "android.support.design.bottomappbar.BottomAppBar";
const NEW_BOTTOM_APP_BAR: &str = "com.google.android.material.bottomappbar.BottomAppBar";
const OLD_COORDINATOR_LAYOUT: &str = "android.support.design.widget.CoordinatorLayout";
const NEW_COORDINATOR_LAYOUT: &str = "androidx.coordinatorlayout.widget.CoordinatorLayout";
