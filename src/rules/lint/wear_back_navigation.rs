//! lint's `WearBackNavigationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearBackNavigationDetector.kt`.
//! Issues:
//! - WearBackNavigation: Wear: Disabling Back navigation (xml-local)
//!
//! lint runs the detector only in a Wear project (`WearDetector.isWearProject`: the project's
//! merged manifest declares `<uses-feature android:name="android.hardware.type.watch">` as a child
//! of its root). greenlight notes each such declaration and each `<item>` that disables
//! swipe-to-dismiss, and reports the items of Wear projects in `finish` (see `Wear`, which the
//! other Wear checks of this batch share).
//!
//! Not seen: libraries' (AARs') manifests, which a Gradle build merges into an app's.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WEAR_BACK_NAVIGATION: RuleMeta = RuleMeta {
    id: "WearBackNavigation",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_BACK_NAVIGATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Values]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["item", "uses-feature"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.kind == XmlKind::Manifest {
            note_watch(f, e, out, WATCH);
            return;
        }
        if f.name(e) != b"item" || f.attr_str(e, b"name") != Some(b"android:windowSwipeToDismiss") {
            return;
        }
        // `element.textContent?.trim() == "false"`: Kotlin's `trim`, Unicode white space.
        let text = f.text_content(e);
        if kotlin_trim(&text) == b"false" {
            // `context.getLocation(element)`.
            out.fact(ITEM, e, f.elem(e).start, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let items = p.own(ITEM);
        if items.is_empty() {
            return;
        }
        let wear = Wear::of(p, WATCH);
        for item in items {
            if wear.is_wear(p, item.file) {
                out.report(&WEAR_BACK_NAVIGATION, item, "Disabling swipe-to-dismiss is generally not recommended for Wear applications");
            }
        }
    }
}

/// A Wear feature declaration (`note_watch`).
const WATCH: u16 = 1;
/// An `<item name="android:windowSwipeToDismiss">false</item>` of a values file.
const ITEM: u16 = 2;

const FEATURE_WATCH: &[u8] = b"android.hardware.type.watch";

/// Kotlin's `CharSequence.trim()`: white space as `Char.isWhitespace` sees it.
pub(super) fn kotlin_trim(v: &[u8]) -> &[u8] {
    match std::str::from_utf8(v) {
        Ok(s) => s.trim_matches(java::kotlin_is_whitespace).as_bytes(),
        Err(_) => v,
    }
}

/// Notes, under the caller's `tag`, a manifest element that makes its project a Wear project
/// (`WearDetector.isWearFeature`): a `<uses-feature>` child of the root element whose
/// `android:name` is `android.hardware.type.watch`. lint walks the merged manifest's root
/// children and compares tag names whole.
pub(super) fn note_watch(f: &XmlFile, e: u32, out: &mut Sink, tag: u16) {
    if f.kind != XmlKind::Manifest || f.name(e) != b"uses-feature" || f.parent(e).is_none() || f.parent(e) != f.root() {
        return;
    }
    let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
    if f.value(a).as_ref() == FEATURE_WATCH {
        out.fact(tag, e, f.elem(e).start, b"", b"", b"", 0);
    }
}

/// Which projects are Wear projects (`WearDetector.isWearProject`), from the facts `note_watch`
/// noted.
///
/// lint asks the merged manifest of the project being analysed (`context.project`; the main
/// project's in global analysis). In lint's command-line layout that is the root
/// `AndroidManifest.xml` run through the manifest merger, which keeps the declaration (even one
/// marked `tools:node="remove"`: nothing of lower priority is merged). In a Gradle build a module's
/// merged manifest is its own source sets' manifests, and for an application also those of every
/// module it depends on (directly or not) and of its libraries (AARs, which greenlight cannot see).
pub(super) struct Wear {
    cli: bool,
    modules: Vec<u32>,
}

impl Wear {
    pub(super) fn of(p: &Project, tag: u16) -> Wear {
        let mut wear = Wear { cli: false, modules: Vec::new() };
        for fact in p.own(tag) {
            let m = p.module(fact.file);
            if p.module_info(fact.file).is_none() {
                wear.cli |= p.path(fact.file) == "AndroidManifest.xml";
            } else if !p.in_test_sources(fact.file) && !wear.modules.contains(&m) {
                wear.modules.push(m);
            }
        }
        wear
    }

    /// Whether the project a file is analysed in is a Wear project.
    pub(super) fn is_wear(&self, p: &Project, file: u32) -> bool {
        let Some(info) = p.module_info(file) else { return self.cli };
        let m = p.module(file);
        self.modules.contains(&m)
            || (info.kind == ModuleKind::Application && self.modules.iter().any(|&d| super::foreground_service_permission::depends_on(p, m, d)))
    }
}
