//! lint's `MonochromeLauncherIconDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MonochromeLauncherIconDetector.kt`.
//! Issues:
//! - MonochromeLauncherIcon: Monochrome icon is not defined (xml-local)
//!
//! lint compares the icon's file name with the icons of its own project's manifest
//! (`project.manifestDom`): the root manifest on lint's command line; in a Gradle module, the
//! last of its manifests lint reads (see `finish`).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MONOCHROME_LAUNCHER_ICON: RuleMeta = RuleMeta {
    id: "MonochromeLauncherIcon",
    origin: Origin::Lint,
    set: "Usability:Icons",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MONOCHROME_LAUNCHER_ICON];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];


/// An `<adaptive-icon>` without a `<monochrome>` layer: `a` the file's name without `.xml`.
const ADAPTIVE: u16 = 1;
/// A manifest's `<application>`: `a` the name of its `android:icon`, `b` of its
/// `android:roundIcon` (what follows the last `/`).
const APPLICATION: u16 = 2;

/// `XmlUtils.getFirstSubTagByName`: the first child element whose DOM local name (the tag after
/// its prefix) is `tag`.
fn subtag(f: &XmlFile, e: u32, tag: &[u8]) -> Option<u32> {
    f.children(e).find(|&c| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..]) == tag
    })
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Drawable, XmlKind::Mipmap, XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["adaptive-icon", "application"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.kind == XmlKind::Manifest {
            // lint's `documentElement.subtag("application")`: the root's first child with that
            // local name.
            if f.root().is_some_and(|r| subtag(f, r, b"application") == Some(e)) {
                // `getAttributeNS(ANDROID_URI, …).substringAfterLast('/')`: the DOM's value.
                let name = |attr: &[u8]| {
                    let value = f.attr_uri(e, ANDROID_URI, attr).map(|a| f.value(a)).unwrap_or_default();
                    value[value.iter().rposition(|&b| b == b'/').map_or(0, |i| i + 1)..].to_vec()
                };
                out.fact(APPLICATION, e, f.elem(e).start, &name(b"icon"), &name(b"roundIcon"), b"", 0);
            }
            return;
        }
        if f.name(e) != b"adaptive-icon" || subtag(f, e, b"monochrome").is_some() {
            return;
        }
        let file = f.path.rsplit('/').next().unwrap_or(f.path);
        out.fact(ADAPTIVE, e, f.elem(e).start, file.strip_suffix(".xml").unwrap_or(file).as_bytes(), b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let icons = p.own(ADAPTIVE);
        if icons.is_empty() {
            return;
        }
        let applications = p.own(APPLICATION);
        for fact in icons {
            // lint asks the manifest of the icon's own project (`project.manifestDom`), not the
            // merged one. lint reads each manifest of the module's source sets in turn
            // (`initializeManifests`), so the last it reads is the one: the module's manifest
            // that comes last in lint's order (`main`, the flavors, the build type).
            let module = p.module(fact.file);
            let Some(manifest) = applications
                .iter()
                .filter(|a| p.module(a.file) == module && !p.in_test_sources(a.file))
                .max_by_key(|a| p.lint_rank(a.file))
            else {
                continue;
            };
            let name = p.s(fact.a);
            let description = if name == p.s(manifest.a) {
                "icon"
            } else if name == p.s(manifest.b) {
                "roundIcon"
            } else {
                continue;
            };
            out.report(&MONOCHROME_LAUNCHER_ICON, fact, format!("The application adaptive {description} is missing a monochrome tag"));
        }
    }
}
