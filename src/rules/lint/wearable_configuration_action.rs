//! lint's `WearableConfigurationActionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearableConfigurationActionDetector.kt`.
//! Issues:
//! - WearableActionDuplicate: Duplicate watch face configuration activities found (manifest + project model)
//! - WearableConfigurationAction: Wear configuration action metadata must match an activity (manifest + project model)
//!
//! Runs in Gradle builds when `.greenlight/model` shows the application module depends (directly
//! or transitively) on `androidx.wear.watchface:watchface` and its library manifests are
//! available. Walks the merged manifest (main module, local project dependencies, and AAR
//! library manifests) to check that `<meta-data>` for `wearableConfigurationAction` with value
//! `WATCH_FACE_EDITOR` matches a single `<intent-filter>` with the corresponding `<action>` (and
//! `<category>` when `minSdk < 30`). Stays silent in CLI layout or when the model / library
//! manifests are absent or incomplete.

use super::foreground_service_permission::depends_on;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WEARABLE_ACTION_DUPLICATE: RuleMeta = RuleMeta {
    id: "WearableActionDuplicate",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WEARABLE_CONFIGURATION_ACTION: RuleMeta = RuleMeta {
    id: "WearableConfigurationAction",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEARABLE_ACTION_DUPLICATE, &WEARABLE_CONFIGURATION_ACTION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const WEARABLE_CONFIGURATION_ACTION_META: &[u8] = b"com.google.android.wearable.watchface.wearableConfigurationAction";
const WATCH_FACE_EDITOR_ACTION: &[u8] = b"androidx.wear.watchface.editor.action.WATCH_FACE_EDITOR";
const CATEGORY_WEARABLE_CONFIGURATION: &[u8] = b"com.google.android.wearable.watchface.category.WEARABLE_CONFIGURATION";

const MSG_DUPLICATE: &str = "Duplicate watch face configuration activities found";
const MSG_MISSING_ACTIVITY: &str = "Watch face configuration activity is missing";
const MSG_MISSING_CATEGORY: &str = "Watch face configuration tag is required";
const MSG_MISSING_METADATA: &str = "`wearableConfigurationAction` metadata is missing";

/// Matching `<meta-data>` at its `android:name` attribute.
const META_DATA: u16 = 1;
/// Matching `<action>` inside `<intent-filter>` at the element `<` (`n` = 1 if category present).
const ACTION_ELEM: u16 = 2;
/// Matching `<action>` inside `<intent-filter>` at its `android:name` attribute (`n` = 1 if category present).
const ACTION_ATTR: u16 = 3;
/// `<uses-sdk android:minSdkVersion="..."/>` (`n` = minSdk).
const USES_SDK_MIN: u16 = 4;

#[derive(Default)]
pub struct Check;

fn has_tools_remove(f: &XmlFile, e: u32) -> bool {
    let mut cur = Some(e);
    while let Some(el) = cur {
        if f.attr_uri(el, TOOLS_URI, b"node").is_some_and(|a| f.value(a).as_ref() == b"remove") {
            return true;
        }
        cur = f.parent(el);
    }
    false
}

struct LibManifestItems {
    has_meta_data: bool,
    actions: Vec<bool>, // true if matching category was in the same intent-filter
}

fn scan_lib_manifest(src: &[u8]) -> LibManifestItems {
    let mut doc = crate::xml::XmlDoc::default();
    doc.parse(src);
    let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src, doc: &doc, kind: XmlKind::Manifest };
    let mut out = LibManifestItems { has_meta_data: false, actions: Vec::new() };
    for e in f.elems() {
        if has_tools_remove(&f, e) {
            continue;
        }
        match f.name(e) {
            b"meta-data" => {
                if f.attr_uri(e, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == WEARABLE_CONFIGURATION_ACTION_META)
                    && f.attr_uri(e, ANDROID_URI, b"value").is_some_and(|a| f.value(a).as_ref() == WATCH_FACE_EDITOR_ACTION)
                {
                    out.has_meta_data = true;
                }
            }
            b"intent-filter" => {
                let mut found_action = false;
                let mut found_category = false;
                for c in f.children(e) {
                    if has_tools_remove(&f, c) {
                        continue;
                    }
                    match f.name(c) {
                        b"action" => {
                            if f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == WATCH_FACE_EDITOR_ACTION) {
                                found_action = true;
                            }
                        }
                        b"category" => {
                            if f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == CATEGORY_WEARABLE_CONFIGURATION) {
                                found_category = true;
                            }
                        }
                        _ => {}
                    }
                }
                if found_action {
                    out.actions.push(found_category);
                }
            }
            _ => {}
        }
    }
    out
}

#[derive(Clone, Copy)]
enum Loc<'a> {
    Project(&'a Fact),
    Library,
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
        for e in f.elems() {
            if has_tools_remove(f, e) {
                continue;
            }
            match f.name(e) {
                b"uses-sdk" => {
                    if let Some(a) = f.attr_uri(e, ANDROID_URI, b"minSdkVersion") {
                        if let Ok(v) = std::str::from_utf8(&f.value(a)).unwrap_or("").trim().parse::<u64>() {
                            out.fact(USES_SDK_MIN, e, f.elem(e).start, b"", b"", b"", v);
                        }
                    }
                }
                b"meta-data" => {
                    let Some(name_attr) = f.attr_uri(e, ANDROID_URI, b"name") else { continue };
                    if f.value(name_attr).as_ref() != WEARABLE_CONFIGURATION_ACTION_META {
                        continue;
                    }
                    if f.attr_uri(e, ANDROID_URI, b"value").is_some_and(|a| f.value(a).as_ref() == WATCH_FACE_EDITOR_ACTION) {
                        out.fact(META_DATA, e, name_attr.name_start, b"", b"", b"", 0);
                    }
                }
                b"intent-filter" => {
                    let mut action: Option<(u32, u32)> = None;
                    let mut has_category = false;
                    for c in f.children(e) {
                        if has_tools_remove(f, c) {
                            continue;
                        }
                        match f.name(c) {
                            b"action" => {
                                if let Some(name_attr) = f.attr_uri(c, ANDROID_URI, b"name") {
                                    if f.value(name_attr).as_ref() == WATCH_FACE_EDITOR_ACTION {
                                        action = Some((c, name_attr.name_start));
                                    }
                                }
                            }
                            b"category" => {
                                if f.attr_uri(c, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == CATEGORY_WEARABLE_CONFIGURATION) {
                                    has_category = true;
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some((act_e, attr_off)) = action {
                        let cat = u64::from(has_category);
                        out.fact(ACTION_ELEM, act_e, f.elem(act_e).start, b"", b"", b"", cat);
                        out.fact(ACTION_ATTR, act_e, attr_off, b"", b"", b"", cat);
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
        if !out.is_enabled(&WEARABLE_ACTION_DUPLICATE) && !out.is_enabled(&WEARABLE_CONFIGURATION_ACTION) {
            return;
        }
        let Some(model) = p.model.as_deref() else { return };
        if p.modules.is_empty() {
            return;
        }

        let metas = p.own_lint_order(META_DATA);
        let action_elems = p.own_lint_order(ACTION_ELEM);
        let action_attrs = p.own_lint_order(ACTION_ATTR);
        let sdk_mins = p.own(USES_SDK_MIN);

        for (idx, mi) in p.module_info.iter().enumerate() {
            if mi.kind != ModuleKind::Application {
                continue;
            }
            let m = idx as u32;
            let dir = &p.modules[idx];
            if model.depends_on(dir, "androidx.wear.watchface:watchface") != Some(true) {
                continue;
            }
            let Some(lib_manifests) = model.module_manifests(dir) else { continue };

            let mut lib_items = Vec::with_capacity(lib_manifests.len());
            let mut unreadable = false;
            for path in lib_manifests {
                match std::fs::read(path) {
                    Ok(src) => lib_items.push(scan_lib_manifest(&src)),
                    Err(_) => {
                        unreadable = true;
                        break;
                    }
                }
            }
            if unreadable {
                continue;
            }

            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && depends_on(p, m, fm))
            };

            let mut found_meta: Option<Loc> = None;
            let mut found_action: Option<(Loc, Loc)> = None;
            let mut found_category = false;
            let mut duplicate_action: Option<Loc> = None;

            // Main module's facts first, then local project dependencies, then external AARs.
            for pass_main in [true, false] {
                for &meta in &metas {
                    if !in_scope(meta.file) || (p.module(meta.file) == m) != pass_main {
                        continue;
                    }
                    found_meta = Some(Loc::Project(meta));
                }
                for (&elem, &attr) in action_elems.iter().zip(action_attrs.iter()) {
                    if !in_scope(elem.file) || (p.module(elem.file) == m) != pass_main {
                        continue;
                    }
                    if found_action.is_some() {
                        duplicate_action = Some(Loc::Project(elem));
                    } else {
                        found_action = Some((Loc::Project(elem), Loc::Project(attr)));
                        found_category = elem.n != 0;
                    }
                }
            }

            for lib in &lib_items {
                if lib.has_meta_data {
                    found_meta = Some(Loc::Library);
                }
                for &has_cat in &lib.actions {
                    if found_action.is_some() {
                        duplicate_action = Some(Loc::Library);
                    } else {
                        found_action = Some((Loc::Library, Loc::Library));
                        found_category = has_cat;
                    }
                }
            }

            let min_sdk = mi
                .min_sdk
                .or_else(|| sdk_mins.iter().find(|f| !p.in_test_sources(f.file) && p.module(f.file) == m).map(|f| f.n as u32))
                .or_else(|| p.min_sdk_known.then_some(p.min_sdk));

            if let Some(dup) = duplicate_action {
                if let Loc::Project(fact) = dup {
                    out.report(&WEARABLE_ACTION_DUPLICATE, fact, MSG_DUPLICATE);
                }
            } else if let (Some(meta), None) = (found_meta, found_action) {
                if let Loc::Project(fact) = meta {
                    out.report(&WEARABLE_CONFIGURATION_ACTION, fact, MSG_MISSING_ACTIVITY);
                }
            } else if let (Some(_), Some((act_elem, _))) = (found_meta, found_action) {
                if !found_category && min_sdk.is_some_and(|sdk| sdk < 30) {
                    if let Loc::Project(fact) = act_elem {
                        out.report(&WEARABLE_CONFIGURATION_ACTION, fact, MSG_MISSING_CATEGORY);
                    }
                }
            } else if let (None, Some((_, act_attr))) = (found_meta, found_action) {
                if min_sdk.is_some_and(|sdk| sdk < 30) {
                    if let Loc::Project(fact) = act_attr {
                        out.report(&WEARABLE_CONFIGURATION_ACTION, fact, MSG_MISSING_METADATA);
                    }
                }
            }
        }
    }
}
