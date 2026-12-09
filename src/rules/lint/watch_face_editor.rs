//! lint's `WatchFaceEditorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceEditorDetector.kt`.
//! Issues:
//! - WatchFaceEditor: Watch face editor must use launchMode="standard" (xml-local, off by default)
//!
//! An `<action android:name="androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR">` two levels
//! below an `<activity>` whose `android:launchMode` is set to anything but `standard`, reported
//! at the attribute's name; not in a Watch Face Format project (`WatchFaceFormatUtils
//! .isWatchFaceFormatProject`: the merged manifest's `<application>` declares the format version
//! `<property>`, or a `res/raw*` XML file's root is `<WatchFace>`). That needs every manifest and
//! raw file of the project, so the findings are noted as facts and reported in `finish`.

use super::foreground_service_permission::depends_on;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WATCH_FACE_EDITOR: RuleMeta = RuleMeta {
    id: "WatchFaceEditor",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_EDITOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A finding, at the `launchMode` attribute of the `<activity>`.
const EDITOR: u16 = 1;
/// A manifest whose first `<application>` has the watch face format version `<property>`.
const FORMAT_PROPERTY: u16 = 2;
/// A `res/raw` XML file whose root tag is `<WatchFace>`.
const WATCH_FACE: u16 = 3;

const WATCH_FACE_EDITOR_ACTION: &[u8] = b"androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR";

#[derive(Default)]
pub struct Check;

fn local_name(tag: &[u8]) -> &[u8] {
    tag.iter().position(|&b| b == b':').map_or(tag, |i| &tag[i + 1..])
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Raw]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        if f.kind == XmlKind::Raw {
            // `hasDeclarativeWatchFaceFile`: the root's tag name as written (a parser that is not
            // namespace aware).
            if f.name(root) == b"WatchFace" {
                out.fact(WATCH_FACE, root, f.elem(root).start, b"", b"", b"", 0);
            }
            return;
        }
        // `hasWatchFaceFormatVersionProperty`: the first `<application>`'s `<property>` children.
        if let Some(application) = f.children(root).find(|&c| local_name(f.name(c)) == b"application") {
            let declares = f.children(application).any(|c| {
                local_name(f.name(c)) == b"property"
                    && f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| &*f.value(a) == b"com.google.wear.watchface.format.version")
            });
            if declares {
                out.fact(FORMAT_PROPERTY, application, f.elem(application).start, b"", b"", b"", 0);
            }
        }
        // visitElement(<action>): lint dispatches by local name.
        for action in f.elems() {
            if local_name(f.name(action)) != b"action" {
                continue;
            }
            if !f.attr_uri(action, ANDROID_URI, b"name").is_some_and(|a| &*f.value(a) == WATCH_FACE_EDITOR_ACTION) {
                continue;
            }
            let Some(activity) = f.parent(action).and_then(|p| f.parent(p)) else { continue };
            if f.name(activity) != b"activity" {
                continue;
            }
            let Some(launch_mode) = f.attr_uri(activity, ANDROID_URI, b"launchMode") else { continue };
            let value = f.value(launch_mode);
            // Empty is the default, "standard".
            if !value.is_empty() && &*value != b"standard" {
                out.fact(EDITOR, activity, launch_mode.name_start, b"", b"", b"", 0);
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let findings = p.own(EDITOR);
        if findings.is_empty() {
            return;
        }
        let properties = p.own(FORMAT_PROPERTY);
        let watch_faces = p.own(WATCH_FACE);
        for fact in findings {
            // The project the manifest belongs to (lint's `context.project`; in the command-line
            // layout also the main project). Its merged manifest takes in the manifests of the
            // modules an application depends on.
            let wff = if p.module_info(fact.file).is_none() {
                let outside = |file: u32| p.module_info(file).is_none();
                properties.iter().any(|q| outside(q.file)) || watch_faces.iter().any(|w| outside(w.file))
            } else {
                let m = p.module(fact.file);
                let app = p.module_info[m as usize].kind == ModuleKind::Application;
                let merged = |file: u32| {
                    let n = p.module(file);
                    !p.in_test_sources(file) && (n == m || (app && n != u32::MAX && depends_on(p, m, n)))
                };
                properties.iter().any(|q| merged(q.file)) || watch_faces.iter().any(|w| p.module(w.file) == m && !p.in_test_sources(w.file))
            };
            if !wff {
                out.report(&WATCH_FACE_EDITOR, fact, "Watch face editor must use launchMode=\"standard\"");
            }
        }
    }
}
