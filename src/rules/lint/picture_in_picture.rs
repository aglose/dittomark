//! lint's `PictureInPictureDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PictureInPictureDetector.kt`.
//! Issues:
//! - PictureInPictureIssue: Picture In Picture best practices not followed (kotlin-semantic)
//!
//! Reports the main manifest's `<application>` element when an app targeting API 31+ has an
//! `<activity android:supportsPictureInPicture="true">` (in the app, its library modules, or
//! external AAR manifests from `.greenlight/model`), calls `Activity.setPictureInPictureParams` or
//! `Activity.enterPictureInPictureMode`, and does not call both
//! `PictureInPictureParams.Builder.setAutoEnterEnabled` and
//! `PictureInPictureParams.Builder.setSourceRectHint` (or `trackPipAnimationHintView`).

use super::foreground_service_permission::{depends_on, target_of, CLI};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static PICTURE_IN_PICTURE_ISSUE: RuleMeta = RuleMeta {
    id: "PictureInPictureIssue",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&PICTURE_IN_PICTURE_ISSUE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "An activity in this app supports picture-in-picture and the targetSdkVersion is 31 or above; it is therefore strongly recommended to call both `setAutoEnterEnabled(true)` and `setSourceRectHint(...)`";

/// `<application>` element in a manifest (offset is `element_location`).
const MANIFEST_APP: u16 = 1;
/// `<activity android:supportsPictureInPicture="true">` in a manifest.
const PIP_ACTIVITY: u16 = 2;
/// Resolved PiP API call flags (`n` is a bitmask of `FLAG_*`).
const CALL_FLAGS: u16 = 3;

const FLAG_PIP_PARAMS: u64 = 1;
const FLAG_ENTER_PIP: u64 = 2;
const FLAG_AUTO_ENTER: u64 = 4;
const FLAG_SRC_RECT_HINT: u64 = 8;

const ACTIVITY_FQ: &str = "android.app.Activity";
const PIP_BUILDER_FQ: &str = "android.app.PictureInPictureParams.Builder";

#[derive(Default)]
pub struct Check;

fn extends_class(cx: &mut Typed, owner: &str, target: &str) -> bool {
    owner == target || cx.sem.lin(owner).items.iter().any(|t| ty::fq_of(t) == Some(target))
}

fn manifest_has_pip_activity(src: &[u8]) -> bool {
    let mut doc = crate::xml::XmlDoc::default();
    doc.parse(src);
    let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src, doc: &doc, kind: XmlKind::Manifest };
    for e in f.elems() {
        if f.name(e) == b"activity"
            && f.attr_uri(e, ANDROID_URI, b"supportsPictureInPicture").is_some_and(|a| f.value(a).as_ref() == b"true")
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

    fn elements(&self) -> &'static [&'static str] {
        &["application", "activity"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        match f.name(e) {
            b"application" => {
                out.fact(MANIFEST_APP, e, f.element_location(e), b"", b"", b"", 0);
            }
            b"activity" => {
                if f.attr_uri(e, ANDROID_URI, b"supportsPictureInPicture").is_some_and(|a| f.value(a).as_ref() == b"true") {
                    out.fact(PIP_ACTIVITY, e, f.elem(e).start, b"", b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        let name = f.text_str(callee_node).trim_matches('`');
        let flag = match name {
            "setPictureInPictureParams" => {
                if cx.for_all_callees(call, |cx, callee| Some(extends_class(cx, &callee.sig.owner, ACTIVITY_FQ))) == Some(true) {
                    FLAG_PIP_PARAMS
                } else {
                    0
                }
            }
            "enterPictureInPictureMode" => {
                if cx.for_all_callees(call, |cx, callee| Some(extends_class(cx, &callee.sig.owner, ACTIVITY_FQ))) == Some(true) {
                    FLAG_ENTER_PIP
                } else {
                    0
                }
            }
            "setAutoEnterEnabled" => {
                match cx.callees(call) {
                    Err(_) => FLAG_AUTO_ENTER,
                    Ok(cands) if cands.is_empty() => FLAG_AUTO_ENTER,
                    Ok(cands) => {
                        if cands.iter().any(|c| extends_class(cx, &c.sig.owner, PIP_BUILDER_FQ)) {
                            FLAG_AUTO_ENTER
                        } else {
                            0
                        }
                    }
                }
            }
            "setSourceRectHint" => {
                match cx.callees(call) {
                    Err(_) => FLAG_SRC_RECT_HINT,
                    Ok(cands) if cands.is_empty() => FLAG_SRC_RECT_HINT,
                    Ok(cands) => {
                        if cands.iter().any(|c| extends_class(cx, &c.sig.owner, PIP_BUILDER_FQ)) {
                            FLAG_SRC_RECT_HINT
                        } else {
                            0
                        }
                    }
                }
            }
            "trackPipAnimationHintView" => FLAG_SRC_RECT_HINT,
            _ => return,
        };
        if flag != 0 {
            out.fact(CALL_FLAGS, call, f.span(call).0, b"", b"", b"", flag);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&PICTURE_IN_PICTURE_ISSUE) {
            return;
        }
        let apps: Vec<&Fact> = p.own_lint_order(MANIFEST_APP);
        if apps.is_empty() {
            return;
        }
        let pip_acts: Vec<&Fact> = p.own(PIP_ACTIVITY).iter().collect();
        let calls: Vec<&Fact> = p.own(CALL_FLAGS).iter().collect();

        if p.modules.is_empty() {
            // CLI layout.
            if p.android_library {
                return;
            }
            if !target_of(p, CLI).is_some_and(|t| t >= 31) {
                return;
            }
            if pip_acts.is_empty() {
                return;
            }
            let mut flags = 0u64;
            for c in &calls {
                flags |= c.n;
            }
            if (flags & (FLAG_PIP_PARAMS | FLAG_ENTER_PIP)) == 0 {
                return;
            }
            if (flags & FLAG_AUTO_ENTER) != 0 && (flags & FLAG_SRC_RECT_HINT) != 0 {
                return;
            }
            if let Some(app) = apps.first() {
                out.report(&PICTURE_IN_PICTURE_ISSUE, app, MSG);
            }
            return;
        }

        // Gradle layout: evaluate each non-library Android application module.
        for (idx, mi) in p.module_info.iter().enumerate() {
            if mi.kind != ModuleKind::Application {
                continue;
            }
            let m = idx as u32;
            if !target_of(p, m).is_some_and(|t| t >= 31) {
                continue;
            }
            let in_scope_module = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && depends_on(p, m, fm))
            };
            let mut has_pip_activity = pip_acts.iter().any(|a| in_scope_module(a.file));
            if !has_pip_activity {
                if let Some(model) = p.model.as_deref() {
                    if let Some(lib_manifests) = model.module_manifests(&p.modules[idx]) {
                        for path in lib_manifests {
                            if let Ok(src) = std::fs::read(path) {
                                if manifest_has_pip_activity(&src) {
                                    has_pip_activity = true;
                                    break;
                                }
                            }
                        }
                    }
                }
            }
            if !has_pip_activity {
                continue;
            }
            let mut flags = 0u64;
            for c in &calls {
                if in_scope_module(c.file) {
                    flags |= c.n;
                }
            }
            if (flags & (FLAG_PIP_PARAMS | FLAG_ENTER_PIP)) == 0 {
                continue;
            }
            if (flags & FLAG_AUTO_ENTER) != 0 && (flags & FLAG_SRC_RECT_HINT) != 0 {
                continue;
            }
            if let Some(app) = apps.iter().find(|a| !p.in_test_sources(a.file) && p.module(a.file) == m) {
                out.report(&PICTURE_IN_PICTURE_ISSUE, app, MSG);
            }
        }
    }
}
