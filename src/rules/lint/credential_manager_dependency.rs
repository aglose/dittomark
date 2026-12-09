//! lint's `CredentialManagerDependencyDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CredentialManagerDependencyDetector.kt`.
//! Issues:
//! - CredentialDependency: `credentials-play-services-auth` is Required (manifest + project model)
//!
//! Reports on the main manifest's `<application>` of an Android application module targeting
//! Android 13 or below (`minSdk <= 33`) that is not a Wear OS app (no
//! `<uses-feature android:name="android.hardware.type.watch"/>` in its merged manifest), when
//! `.greenlight/model` shows a transitive dependency on `androidx.credentials:credentials` without
//! `androidx.credentials:credentials-play-services-auth`. Stays silent when the model or its
//! library manifests are absent or incomplete.

use super::foreground_service_permission::depends_on;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CREDENTIAL_DEPENDENCY: RuleMeta = RuleMeta {
    id: "CredentialDependency",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CREDENTIAL_DEPENDENCY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "This app supports Android 13 and depends on `androidx.credentials:credentials`, and so should also depend on `androidx.credentials:credentials-play-services-auth`";

/// `<application>` element in a manifest (at `element_location`).
const MANIFEST_APP: u16 = 1;
/// `<uses-feature android:name="android.hardware.type.watch"/>` in a manifest.
const WEAR_FEATURE: u16 = 2;
/// `<uses-sdk android:minSdkVersion="..."/>` in a manifest (`n` is minSdk).
const USES_SDK_MIN: u16 = 3;

#[derive(Default)]
pub struct Check;

fn manifest_has_wear_feature(src: &[u8]) -> bool {
    let mut doc = crate::xml::XmlDoc::default();
    doc.parse(src);
    let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src, doc: &doc, kind: XmlKind::Manifest };
    let Some(root) = f.root() else { return false };
    for e in f.children(root) {
        if f.name(e) == b"uses-feature"
            && f.attr_uri(e, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == b"android.hardware.type.watch")
        {
            return true;
        }
    }
    false
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        for e in f.children(root) {
            match f.name(e) {
                b"application" => {
                    out.fact(MANIFEST_APP, e, f.element_location(e), b"", b"", b"", 0);
                }
                b"uses-feature" => {
                    if f.attr_uri(e, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == b"android.hardware.type.watch") {
                        out.fact(WEAR_FEATURE, e, f.elem(e).start, b"", b"", b"", 0);
                    }
                }
                b"uses-sdk" => {
                    if let Some(a) = f.attr_uri(e, ANDROID_URI, b"minSdkVersion") {
                        if let Ok(v) = std::str::from_utf8(&f.value(a)).unwrap_or("").trim().parse::<u64>() {
                            out.fact(USES_SDK_MIN, e, f.elem(e).start, b"", b"", b"", v);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&CREDENTIAL_DEPENDENCY) {
            return;
        }
        let Some(model) = p.model.as_deref() else { return };
        if p.modules.is_empty() {
            return;
        }
        let apps = p.own_lint_order(MANIFEST_APP);
        if apps.is_empty() {
            return;
        }
        let wear = p.own(WEAR_FEATURE);
        let sdk_mins = p.own(USES_SDK_MIN);

        for (idx, mi) in p.module_info.iter().enumerate() {
            if mi.kind != ModuleKind::Application {
                continue;
            }
            let m = idx as u32;
            let dir = &p.modules[idx];
            if model.depends_on(dir, "androidx.credentials:credentials") != Some(true) {
                continue;
            }
            if model.depends_on(dir, "androidx.credentials:credentials-play-services-auth") != Some(false) {
                continue;
            }
            let min_sdk = mi
                .min_sdk
                .or_else(|| sdk_mins.iter().find(|f| !p.in_test_sources(f.file) && p.module(f.file) == m).map(|f| f.n as u32))
                .or_else(|| p.min_sdk_known.then_some(p.min_sdk));
            let Some(min_sdk) = min_sdk else { continue };
            if min_sdk > 33 {
                continue;
            }
            let Some(lib_manifests) = model.module_manifests(dir) else { continue };
            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && depends_on(p, m, fm))
            };
            if wear.iter().any(|w| in_scope(w.file)) {
                continue;
            }
            let mut wear_in_lib = false;
            let mut unreadable = false;
            for path in lib_manifests {
                match std::fs::read(path) {
                    Ok(src) => {
                        if manifest_has_wear_feature(&src) {
                            wear_in_lib = true;
                            break;
                        }
                    }
                    Err(_) => {
                        unreadable = true;
                        break;
                    }
                }
            }
            if wear_in_lib || unreadable {
                continue;
            }
            if let Some(app) = apps.iter().find(|a| !p.in_test_sources(a.file) && p.module(a.file) == m) {
                out.report(&CREDENTIAL_DEPENDENCY, app, MSG);
            }
        }
    }
}
