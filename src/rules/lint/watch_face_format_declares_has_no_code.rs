//! lint's `WatchFaceFormatDeclaresHasNoCodeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceFormatDeclaresHasNoCodeDetector.kt`.
//! Issues:
//! - WatchFaceFormatDeclaresHasNoCode: The hasCode attribute should be set to false (xml-cross)
//!
//! lint checks each manifest of a Wear project (`super::wear_back_navigation::Wear`) after visiting
//! it: if its first `<application>` declares the Watch Face Format version `<property>`, or the
//! project has a declarative watch face (an XML file in a `res/raw*` folder whose root tag is
//! `WatchFace`), `android:hasCode` must be `false`: written so, or a reference to resources of
//! the project that are all `false` (none at all counts). Each is noted as a fact; `finish`
//! decides per project.
//!
//! Known gaps: a resource value greenlight cannot read as lint's resource repository does (a style,
//! array, plural, attribute or id, or text with quotes, escapes or markup in it other than one
//! pair of quotes around all of it) is "unknown", and a reference that only unknown values could
//! decide is not reported. A raw file lint's namespace-unaware parser accepts but its
//! namespace-aware one rejects (an unbound prefix) is not seen.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WATCH_FACE_FORMAT_DECLARES_HAS_NO_CODE: RuleMeta = RuleMeta {
    id: "WatchFaceFormatDeclaresHasNoCode",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_FORMAT_DECLARES_HAS_NO_CODE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Values, XmlKind::Raw]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-feature"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        note_watch(f, e, out, WATCH);
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        match f.kind {
            XmlKind::Manifest => application(f, root, out),
            // The root's tag name as a namespace-unaware parser gives it: prefix and all.
            XmlKind::Raw if f.name(root) == b"WatchFace" && f.path.ends_with(".xml") => {
                out.fact(DECLARATIVE, u32::MAX, 0, b"", b"", b"", 0);
            }
            XmlKind::Values => {
                // Only the values greenlight does not read as other than `false`: the rest are the
                // shared resource definitions (`core::RES_DEF`) that have no such fact.
                for e in f.children(root) {
                    let (Some(ty), Some(name)) = (value_type(f, e), f.attr(e, b"name")) else { continue };
                    if is_complex(ty) {
                        continue;
                    }
                    let value = if f.elem(e).has_child_elems { UNKNOWN } else { classify(&f.text_content(e)) };
                    if value != OTHER {
                        out.fact(VALUE, e, f.elem(e).start, ty, &f.value(name), b"", value);
                    }
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let apps = p.own(APPLICATION);
        if apps.is_empty() {
            return;
        }
        let wear = Wear::of(p, WATCH);
        // lint's project: the command-line layout's root manifest, or a Gradle module (its
        // source sets other than tests).
        let project_of = |file: u32| -> Option<u32> {
            if p.module_info(file).is_none() {
                Some(u32::MAX)
            } else if p.in_test_sources(file) {
                None
            } else {
                Some(p.module(file))
            }
        };
        for app in apps {
            if p.module_info(app.file).is_none() && p.path(app.file) != "AndroidManifest.xml" {
                continue;
            }
            let Some(project) = project_of(app.file) else { continue };
            if !wear.is_wear(p, app.file) {
                continue;
            }
            if app.n & HAS_PROPERTY == 0 && !p.own(DECLARATIVE).iter().any(|d| project_of(d.file) == Some(project)) {
                continue;
            }
            if app.n & REFERENCE != 0 {
                // `getResources(project, PROJECT_ONLY).getResources(RES_AUTO, type, name)`: the
                // project's own resources of the reference's type and name (its package is not
                // looked at), each value `"false"`.
                let (ty, name) = (p.s(app.a), p.s(app.b));
                // A style, array, plural, attribute or id: greenlight does not know its value.
                if is_complex(ty) {
                    continue;
                }
                let in_project = |f: &Fact| p.s(f.a) == ty && p.s(f.b) == name && project_of(f.file) == Some(project);
                // A file resource's value is its path. A value resource is other than `false`
                // unless it has a `VALUE` fact; only a value greenlight reads as other than `false`
                // decides, as one it cannot read (`UNKNOWN`) leaves the answer open.
                let defs = p.core(core::RES_DEF).iter().filter(|d| in_project(d));
                let (mut files, mut values) = (0, 0);
                for d in defs {
                    if d.n & res_flags::FILE != 0 {
                        files += 1;
                    } else if d.n & res_flags::INLINE_ID == 0 {
                        values += 1;
                    }
                }
                let other = files > 0 || values > p.own(VALUE).iter().filter(|v| in_project(v)).count();
                if !other {
                    continue;
                }
            }
            out.report(&WATCH_FACE_FORMAT_DECLARES_HAS_NO_CODE, app, "Applications using Watch Face Format must declare `hasCode=false`");
        }
    }
}

use super::wear_back_navigation::{note_watch, Wear};

/// A Wear feature declaration (`note_watch`).
const WATCH: u16 = 1;
/// A manifest's first `<application>` whose `hasCode` is not literally `false`, noted where lint
/// would report: `n` has `HAS_PROPERTY`, `REFERENCE` (`a`, `b`: the type and name of the
/// resource `hasCode` refers to).
const APPLICATION: u16 = 2;
/// A declarative watch face file.
const DECLARATIVE: u16 = 3;
/// A value resource whose value is `false` or that greenlight cannot read: `a` its type, `b` its
/// name, `n` its value (`FALSE`, `UNKNOWN`).
const VALUE: u16 = 4;

const HAS_PROPERTY: u64 = 1;
const REFERENCE: u64 = 2;

const FALSE: u64 = 0;
const OTHER: u64 = 1;
const UNKNOWN: u64 = 2;

/// The resource types whose values greenlight does not read as lint's resource repository does.
fn is_complex(ty: &[u8]) -> bool {
    matches!(ty, b"style" | b"attr" | b"array" | b"styleable" | b"plurals" | b"id")
}

/// A manifest's first `<application>` (by DOM local name) and its `hasCode`.
fn application(f: &XmlFile, root: u32, out: &mut Sink) {
    let local = |c: u32| {
        let n = f.name(c);
        n.iter().rposition(|&b| b == b':').map_or(n, |i| &n[i + 1..])
    };
    let Some(app) = f.children(root).find(|&c| local(c) == b"application") else { return };
    let mut n = 0;
    // `application.subtags("property")`, any with the version property's `android:name`.
    if f.children(app).any(|c| {
        local(c) == b"property"
            && f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == b"com.google.wear.watchface.format.version")
    }) {
        n |= HAS_PROPERTY;
    }
    let Some(has_code) = f.attr_uri(app, ANDROID_URI, b"hasCode") else {
        // `getLocation(application, LocationType.NAME)`.
        out.fact(APPLICATION, app, f.elem(app).name_start, b"", b"", b"", n);
        return;
    };
    let value = f.value(has_code);
    match parse_ref(&value) {
        None if value.as_ref() == b"false" => {}
        None => out.fact(APPLICATION, app, has_code.name_start, b"", b"", b"", n),
        Some(url) => out.fact(APPLICATION, app, has_code.name_start, url.ty, url.name, b"", n | REFERENCE),
    }
}

/// Whether a value resource's text is `false` as lint's resource repository reads it (white space
/// around it trimmed, one pair of quotes around all of it removed); text whose escapes or quotes
/// greenlight does not interpret is `UNKNOWN`.
fn classify(text: &[u8]) -> u64 {
    let t = java_trim(text);
    if t == b"false" || t == b"\"false\"" {
        FALSE
    } else if t.iter().any(|&b| b == b'"' || b == b'\\') {
        UNKNOWN
    } else {
        OTHER
    }
}
