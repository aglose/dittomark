//! lint's `WatchFaceForAndroidXDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WatchFaceForAndroidXDetector.kt`.
//! Issues:
//! - WatchFaceForAndroidX: AndroidX watch faces must use action `WATCH_FACE_EDITOR` (manifest + model)
//!
//! Reports `<meta-data android:name="com.google.android.wearable.watchface.wearableConfigurationAction">`
//! whose `android:value` is not `androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR` when the
//! module's resolved compile classpath (`.greenlight/model` `Model::depends_on`) includes
//! `androidx.wear.watchface:watchface`. Stays silent without `.greenlight/model` or in CLI layout.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WATCH_FACE_FOR_ANDROID_X: RuleMeta = RuleMeta {
    id: "WatchFaceForAndroidX",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WATCH_FACE_FOR_ANDROID_X];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const WATCH_FACE_META_NAME: &[u8] = b"com.google.android.wearable.watchface.wearableConfigurationAction";
const WATCH_FACE_EDITOR_ACTION: &[u8] = b"androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR";
const WATCH_FACE_DEP: &str = "androidx.wear.watchface:watchface";
const MSG: &str = "Watch face configuration action must be set to WATCH_FACE_EDITOR for an AndroidX watch face";

/// `<meta-data>` with non-AndroidX wearableConfigurationAction. `n` = value line (0 if no value attr).
const BAD_META: u16 = 1;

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
        &["meta-data"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.name(e) != b"meta-data" {
            return;
        }
        let Some(name_attr) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
        if f.value(name_attr).as_ref() != WATCH_FACE_META_NAME {
            return;
        }
        if let Some(val_attr) = f.attr_uri(e, ANDROID_URI, b"value") {
            if f.value(val_attr).as_ref() == WATCH_FACE_EDITOR_ACTION {
                return;
            }
            let (line, _) = f.value_line_col(val_attr);
            out.fact(BAD_META, e, val_attr.value_start, b"", b"", b"", line as u64);
        } else {
            out.fact(BAD_META, e, f.elem(e).start, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&WATCH_FACE_FOR_ANDROID_X) || p.modules.is_empty() {
            return;
        }
        let Some(model) = p.model.as_deref() else { return };
        for fact in p.own(BAD_META) {
            if p.in_test_sources(fact.file) || out.suppressed_at(&WATCH_FACE_FOR_ANDROID_X, fact) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(dir) = p.modules.get(m as usize) else { continue };
            if model.depends_on(dir, WATCH_FACE_DEP) != Some(true) {
                continue;
            }
            if fact.n != 0 {
                out.report_at(&WATCH_FACE_FOR_ANDROID_X, fact.file, fact.n as u32, fact.col, MSG);
            } else {
                out.report(&WATCH_FACE_FOR_ANDROID_X, fact, MSG);
            }
        }
    }
}
