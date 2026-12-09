//! lint's `WearSplashScreenDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearSplashScreenDetector.kt`.
//! Issues:
//! - WearSplashScreen: Wear: Use SplashScreen library (xml-local)
//!
//! In a Wear project (`super::wear_back_navigation::Wear`) that does not depend on
//! `androidx.core:core-splashscreen`, a launcher `<activity>` or `<activity-alias>` whose name
//! contains `Splash`, reported when `minSdkVersion` is below 31.
//!
//! Known gap: lint asks a Gradle project whether it depends on the library at all, through its
//! resolved dependency graph (`project.dependsOn`, transitive dependencies included), which greenlight
//! does not have; so greenlight reports only in lint's command-line layout (no Gradle build), where
//! that answer is always no.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WEAR_SPLASH_SCREEN: RuleMeta = RuleMeta {
    id: "WearSplashScreen",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_SPLASH_SCREEN];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["activity", "activity-alias", "uses-feature"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) == b"uses-feature" {
            note_watch(f, e, out, WATCH);
            return;
        }
        // Flag only suspicious activities using the name Splash.
        let Some(name) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
        if !f.value(name).windows(6).any(|w| w == b"Splash") {
            return;
        }
        let Some(filter) = subtag(f, e, b"intent-filter") else { return };
        let named = |tag: &[u8], value: &[u8]| {
            subtag(f, filter, tag).and_then(|c| f.attr_uri(c, ANDROID_URI, b"name")).is_some_and(|a| f.value(a).as_ref() == value)
        };
        if named(b"action", b"android.intent.action.MAIN") && named(b"category", b"android.intent.category.LAUNCHER") {
            // `context.getLocation(element)`.
            out.fact(LAUNCHER, e, f.elem(e).start, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let found = p.own(LAUNCHER);
        // `minSdkLessThan(31)`, against the main project's `minSdkVersion` (1 when not stated).
        if found.is_empty() || p.min_sdk >= 31 {
            return;
        }
        let wear = Wear::of(p, WATCH);
        for fact in found {
            if p.module_info(fact.file).is_none() && wear.is_wear(p, fact.file) {
                out.report(
                    &WEAR_SPLASH_SCREEN,
                    fact,
                    "Applications using splash screens are strongly recommended to use the 'androidx.core:core-splashscreen' library",
                );
            }
        }
    }
}

use super::wear_back_navigation::{note_watch, Wear};

/// A Wear feature declaration (`note_watch`).
const WATCH: u16 = 1;
/// A launcher activity named like a splash screen.
const LAUNCHER: u16 = 2;

/// `subtag(tag)` (`XmlUtils.getFirstSubTagByName`): the first child element whose DOM local name
/// (the tag after its prefix) is `tag`.
fn subtag(f: &XmlFile, e: u32, tag: &[u8]) -> Option<u32> {
    f.children(e).find(|&c| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..]) == tag
    })
}
