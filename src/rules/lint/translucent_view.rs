//! lint's `TranslucentViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TranslucentViewDetector.kt`.
//! Issues:
//! - TranslucentOrientation: Mixing screenOrientation and translucency (xml-cross)
//!
//! lint visits the manifest, then the resource files, keeping state in the detector: an element
//! with `android:name` and a fixed `android:screenOrientation` adds its `android:theme` (a project
//! `@style/…`) to the themes of interest, or, without a theme, sets the default theme to its
//! parent's (the `<application>`'s) theme. A `<style>` visited later whose name is one of those has
//! its first `<item>` named `android:windowIsFloating` or `windowIsTranslucent` (sic: not
//! `android:windowIsTranslucent`) reported, whatever its value, when the main project targets 26
//! or more (`filterIncident`). greenlight notes each of these as a fact and replays them in lint's
//! order in `finish`, per project (lint's command-line layout, or a Gradle module: lint analyses
//! one at a time).
//!
//! Known gap: in Kotlin and Java, a `setTheme(R.style.X)` call in an activity of the manifest that
//! declares no theme adds `X` too; lint decides it by resolving the call and the enclosing class's
//! supertypes (`inheritsFrom(…, "android.app.Activity")`), which greenlight cannot, so those themes'
//! items are not reported.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static TRANSLUCENT_ORIENTATION: RuleMeta = RuleMeta {
    id: "TranslucentOrientation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&TRANSLUCENT_ORIENTATION];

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
        &["style"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) != b"style" {
            return;
        }
        // The first `<item>` (by DOM local name) with one of the two names, if any.
        let local = |c: u32| {
            let n = f.name(c);
            n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..])
        };
        let found = f.children(e).filter(|&c| local(c) == b"item").find_map(|item| {
            let a = f.attr(item, b"name")?;
            matches!(f.value(a).as_ref(), b"android:windowIsFloating" | b"windowIsTranslucent").then_some((item, a))
        });
        let Some((item, a)) = found else { return };
        let theme_name = f.attr(e, b"name").map(|n| f.value(n)).unwrap_or_default();
        // `context.getValueLocation(attributeNode)`: its line is the attribute name's.
        let (line, _) = f.value_line_col(a);
        out.fact(STYLE, item, a.value_start, &theme_name, b"", b"", line as u64);
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["screenOrientation"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.attr_ns_uri(e, a) != Some(ANDROID_URI) || !is_fixed(&f.value(a)) || f.attr_uri(e, ANDROID_URI, b"name").is_none() {
            return;
        }
        let theme = f.attr_uri(e, ANDROID_URI, b"theme").map(|t| f.value(t)).unwrap_or_default();
        if super::wear_back_navigation::kotlin_trim(&theme).is_empty() {
            // `defaultTheme = getThemeName(application?.getAttributeNS(ANDROID_URI, "theme"))`:
            // the parent's theme (the root's parent is the document: none).
            let parent = f.parent(e).and_then(|p| f.attr_uri(p, ANDROID_URI, b"theme")).map(|t| f.value(t));
            let name = parent.as_deref().and_then(theme_name);
            out.fact(ORIENTATION, e, a.name_start, name.unwrap_or(b""), b"", b"", DEFAULT | if name.is_some() { NAMED } else { 0 });
        } else if let Some(name) = theme_name(&theme) {
            out.fact(ORIENTATION, e, a.name_start, name, b"", b"", NAMED);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let mut facts: Vec<&Fact> = p.own(ORIENTATION).iter().chain(p.own(STYLE)).collect();
        if !facts.iter().any(|f| f.tag == STYLE) {
            return;
        }
        // lint's order: per project, the manifests, then the resource files, each in document
        // order.
        let is_manifest = |f: &Fact| p.path(f.file).ends_with("AndroidManifest.xml");
        facts.sort_by_key(|f| (p.module(f.file), !is_manifest(f), p.lint_rank(f.file), f.off, f.tag));
        let mut project = None;
        let mut themes: Vec<&[u8]> = Vec::new();
        let mut default_theme: Option<&[u8]> = None;
        for fact in facts {
            let m = p.module(fact.file);
            if project != Some(m) {
                project = Some(m);
                themes.clear();
                default_theme = None;
            }
            // lint's command line reads the root manifest only.
            if is_manifest(fact) && p.module_info(fact.file).is_none() && p.path(fact.file) != "AndroidManifest.xml" {
                continue;
            }
            if p.module_info(fact.file).is_some() && p.in_test_sources(fact.file) {
                continue;
            }
            let name = p.s(fact.a);
            if fact.tag == ORIENTATION {
                if fact.n & DEFAULT != 0 {
                    default_theme = (fact.n & NAMED != 0).then_some(name);
                } else {
                    themes.push(name);
                }
                continue;
            }
            if default_theme != Some(name) && !themes.contains(&name) {
                continue;
            }
            // `filterIncident`: the main project targets O or more.
            if !mains(p, fact.file).iter().any(|&main| target_of(p, main).is_some_and(|t| t >= 26)) {
                continue;
            }
            if out.suppressed_at(&TRANSLUCENT_ORIENTATION, fact) {
                continue;
            }
            out.report_at(&TRANSLUCENT_ORIENTATION, fact.file, fact.n as u32, fact.col, "Should not specify screen orientation with translucent or floating theme");
        }
    }
}

use super::foreground_service_permission::{mains, target_of};

/// A fixed `android:screenOrientation` on an element with an `android:name`: `n` has `DEFAULT`
/// (no theme of its own: it sets the default theme to `a`, or to none without `NAMED`) or not
/// (it adds the theme `a`, `NAMED`).
const ORIENTATION: u16 = 1;
/// A `<style>` with a translucent or floating item: `a` the style's name; at the item's `name`
/// value, `n` the line lint reports it on.
const STYLE: u16 = 2;

const DEFAULT: u64 = 1;
const NAMED: u64 = 2;

/// `isScreenOrientationFixed`: ends with `portrait` or `landscape`, case ignored as Kotlin's
/// `endsWith(…, ignoreCase = true)` ignores it (character by character, upper then lower case).
fn is_fixed(v: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(v) else { return false };
    ends_with_ignore_case(s, "portrait") || ends_with_ignore_case(s, "landscape")
}

fn ends_with_ignore_case(s: &str, suffix: &str) -> bool {
    // `Char.uppercaseChar()` / `lowercaseChar()`: one character's own mapping (none when it maps
    // to several).
    let upper = |c: char| {
        let mut u = c.to_uppercase();
        match (u.next(), u.next()) {
            (Some(x), None) => x,
            _ => c,
        }
    };
    let lower = |c: char| {
        let mut l = c.to_lowercase();
        match (l.next(), l.next()) {
            (Some(x), None) => x,
            _ => c,
        }
    };
    let mut a = s.chars().rev();
    for b in suffix.chars().rev() {
        let Some(c) = a.next() else { return false };
        if c != b && upper(c) != upper(b) && lower(upper(c)) != lower(upper(b)) {
            return false;
        }
    }
    true
}

/// `getThemeName`: the name of a project style (`@style/…`, not the framework's).
fn theme_name(url: &[u8]) -> Option<&[u8]> {
    let r = parse_ref(url)?;
    (r.ty == b"style" && !r.is_framework()).then_some(r.name)
}
