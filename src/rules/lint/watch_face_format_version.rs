//! lint's `WatchFaceFormatVersionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceFormatVersionDetector.kt`.
//! Issues:
//! - WatchFaceFormatInvalidVersion: The Watch Face Format version is invalid (xml-local)
//! - WatchFaceFormatMissingVersion: The Watch Face Format version is missing (xml-local)
//!
//! In each manifest, a `<property android:name="com.google.wear.watchface.format.version">` whose
//! parent is an `<application>` must have an `android:value` (else MissingVersion at its name) that
//! `toIntOrNull` reads (else InvalidVersion at the attribute). A value with a manifest placeholder
//! (`${…}`) is resolved first, against the build variant's `manifestPlaceholders`: greenlight has none,
//! as lint's command line has none, so a terminated placeholder makes lint return without a report;
//! an unterminated one leaves the value as it is (invalid).
//!
//! After the file, a manifest without that property whose project is a wear project (its merged
//! manifest has `<uses-feature android:name="android.hardware.type.watch">` among the root's
//! children) and has a declarative watch face (a `.xml` file in a resource folder whose name starts
//! with `raw`, its root tag `WatchFace`) gets MissingVersion at the name of its first `<application>`
//! child. The merged manifest is the module's own manifests (lint's command line: the one manifest);
//! an application module's also merges the modules it depends on.
//!
//! Known gaps: placeholders a Gradle build defines (`manifestPlaceholders`), and `uses-feature`
//! merged in from libraries (AARs).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WATCH_FACE_FORMAT_INVALID_VERSION: RuleMeta = RuleMeta {
    id: "WatchFaceFormatInvalidVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WATCH_FACE_FORMAT_MISSING_VERSION: RuleMeta = RuleMeta {
    id: "WatchFaceFormatMissingVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_FORMAT_INVALID_VERSION, &WATCH_FACE_FORMAT_MISSING_VERSION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PROPERTY: &[u8] = b"com.google.wear.watchface.format.version";

/// A manifest: `n` has `WEAR` (the root has the watch `uses-feature`) and `UNSET` (it has an
/// `<application>` child, noted at its name, and no version property).
const MANIFEST: u16 = 1;
/// A declarative watch face file.
const WATCH_FACE: u16 = 2;
const WEAR: u64 = 1;
const UNSET: u64 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        // Raw files for the watch face; `Other` for folders such as `rawx`, which lint's
        // `startsWith("raw")` takes too.
        &[XmlKind::Manifest, XmlKind::Raw, XmlKind::Other]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        if f.kind != XmlKind::Manifest {
            if f.folder().starts_with("raw") && f.path.ends_with(".xml") && f.name(root) == b"WatchFace" {
                out.fact(WATCH_FACE, root, f.elem(root).start, b"", b"", b"", 0);
            }
            return;
        }
        let mut has_property = false;
        for e in f.elems() {
            if f.name(e) != b"property" || f.parent(e).is_none_or(|p| f.name(p) != b"application") {
                continue;
            }
            if f.attr_uri(e, ANDROID_URI, b"name").is_none_or(|a| &*f.value(a) != PROPERTY) {
                continue;
            }
            has_property = true;
            let Some(a) = f.attr_uri(e, ANDROID_URI, b"value") else {
                out.report(&WATCH_FACE_FORMAT_MISSING_VERSION, e, f.elem(e).name_start, "The `android:value` attribute is missing");
                continue;
            };
            let value = f.value(a);
            if let Some(start) = find(&value, b"${") {
                // `resolvePlaceHolders`: a terminated placeholder has no value here, and lint
                // returns; an unterminated one stays in the value.
                if value[start + 1..].contains(&b'}') {
                    continue;
                }
            }
            if !is_kotlin_int(&value) {
                out.report_attr(&WATCH_FACE_FORMAT_INVALID_VERSION, e, a, "The Watch Face Format version is invalid");
            }
        }
        let mut n = 0;
        let mut at = (root, f.elem(root).start);
        for c in f.children(root) {
            match f.name(c) {
                b"uses-feature" if f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| &*f.value(a) == b"android.hardware.type.watch") => n |= WEAR,
                b"application" if n & UNSET == 0 && at.0 == root => {
                    at = (c, f.elem(c).name_start);
                    if !has_property {
                        n |= UNSET;
                    }
                }
                _ => {}
            }
        }
        if n != 0 {
            out.fact(MANIFEST, at.0, at.1, b"", b"", b"", n);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let manifests = p.own(MANIFEST);
        if !manifests.iter().any(|m| m.n & UNSET != 0) {
            return;
        }
        let faces = p.own(WATCH_FACE);
        let main = |file: u32| !p.in_test_sources(file);
        let has_face = |module: u32| faces.iter().any(|w| p.module(w.file) == module && main(w.file));
        let wear_in = |module: u32| manifests.iter().any(|m| m.n & WEAR != 0 && p.module(m.file) == module && main(m.file));
        for m in manifests {
            if m.n & UNSET == 0 || !main(m.file) {
                continue;
            }
            let module = p.module(m.file);
            if !has_face(module) {
                continue;
            }
            // The project's merged manifest: an application's merges in the modules it depends on.
            let mut wear = wear_in(module);
            if !wear && module != u32::MAX {
                if let Some(info) = p.module_info.get(module as usize).filter(|i| i.kind == ModuleKind::Application) {
                    let mut seen = vec![module];
                    let mut stack: Vec<u32> = info.dependencies.clone();
                    while let Some(d) = stack.pop() {
                        if seen.contains(&d) {
                            continue;
                        }
                        seen.push(d);
                        if wear_in(d) {
                            wear = true;
                            break;
                        }
                        if let Some(i) = p.module_info.get(d as usize) {
                            stack.extend_from_slice(&i.dependencies);
                        }
                    }
                }
            }
            if wear {
                out.report(&WATCH_FACE_FORMAT_MISSING_VERSION, m, "The Watch Face Format version property must be set");
            }
        }
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Kotlin's `String.toIntOrNull()`: an optional sign, then decimal digits as `Character.digit(c,
/// 10)` reads them (any script's), within `Int`'s range.
fn is_kotlin_int(s: &[u8]) -> bool {
    let Ok(s) = std::str::from_utf8(s) else { return false };
    let (negative, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        Some(_) => (false, s),
        None => return false,
    };
    if digits.is_empty() {
        return false;
    }
    let mut v: i64 = 0;
    for c in digits.chars() {
        let Some(d) = java_digit(c) else { return false };
        v = v * 10 + d as i64;
        if v > i32::MAX as i64 + 1 {
            return false;
        }
    }
    negative || v <= i32::MAX as i64
}

/// `Character.digit(c, 10)`: Unicode lays each script's decimal digits out as runs of ten, zero
/// first.
fn java_digit(c: char) -> Option<u32> {
    if c.is_ascii() {
        return c.to_digit(10);
    }
    if !java::is_digit(c) {
        return None;
    }
    let mut start = c as u32;
    while start > 0 && char::from_u32(start - 1).is_some_and(java::is_digit) {
        start -= 1;
    }
    Some((c as u32 - start) % 10)
}
