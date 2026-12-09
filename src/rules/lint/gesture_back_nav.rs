//! lint's `GestureBackNavDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GestureBackNavDetector.kt`.
//! Issues:
//! - GestureBackNavigation: Usage of KeyEvent.KEYCODE_BACK (kotlin-semantic)
//!
//! Reports references to `android.view.KeyEvent.KEYCODE_BACK` whose UAST ancestor chain matches
//! `GestureBackNavDetector.visitReference` (inside an `if` or `when` condition/clause) when the
//! main project's merged manifest enables predictive back via
//! `<application android:enableOnBackInvokedCallback="true">`.

use super::foreground_service_permission::{depends_on, mains, CLI};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::{DeclKind, NONE};
use crate::sem::Cls;

pub const IMPLEMENTED: bool = true;

pub static GESTURE_BACK_NAVIGATION: RuleMeta = RuleMeta {
    id: "GestureBackNavigation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&GESTURE_BACK_NAVIGATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const KEY_EVENT: &str = "android.view.KeyEvent";
const MSG: &str = "If intercepting back events, this should be handled through the registration of callbacks on the window level; Please see https://developer.android.com/about/versions/13/features/predictive-back-gesture";

/// `<application android:enableOnBackInvokedCallback="...">` (`n = 1` for `"true"`, `2` otherwise).
const APP_BACK_CALLBACK: u16 = 1;
/// Matching `KeyEvent.KEYCODE_BACK` reference in Kotlin code.
const KEYCODE_BACK_HIT: u16 = 2;

#[derive(Default)]
pub struct Check;

fn manifest_back_callback(src: &[u8]) -> Option<bool> {
    let mut doc = crate::xml::XmlDoc::default();
    doc.parse(src);
    let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src, doc: &doc, kind: XmlKind::Manifest };
    let root = f.root()?;
    for e in f.children(root) {
        if f.name(e) == b"application" {
            if let Some(a) = f.attr_uri(e, ANDROID_URI, b"enableOnBackInvokedCallback") {
                return Some(f.value(a).as_ref() == b"true");
            }
        }
    }
    None
}

fn is_ignored_name_ref(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::ImportDirective | K::PackageDirective | K::UserType | K::ValueArgumentName | K::LabelQualifier => return true,
            K::DotQualified | K::SafeQualified => {}
            _ => break,
        }
        cur = tree.parent_of(p);
    }
    false
}

fn resolve_classifier_fq(cx: &mut Typed, node: u32) -> Option<String> {
    let text = cx.f.text_str(node).trim();
    if cx.sem.class(text).is_some() {
        return Some(text.to_string());
    }
    if cx.f.tree.k(node) == K::NameRef {
        if let Val::Classifier(fq) = cx.sem.resolve_value(node, text.as_bytes()) {
            return Some(fq.to_string());
        }
    }
    None
}

fn class_declares_own_keycode_back(cx: &mut Typed, fq: &str) -> bool {
    match cx.sem.class(fq) {
        Some(Cls::Proj(id)) => {
            let fs = &cx.sem.w.files[id.0 as usize];
            let cls = &fs.decls[id.1 as usize];
            cls.children.iter().any(|&c| {
                let d = &fs.decls[c as usize];
                if d.kind == DeclKind::Prop && &*d.name == "KEYCODE_BACK" {
                    return true;
                }
                if d.kind == DeclKind::Companion {
                    return d.children.iter().any(|&cc| {
                        let cd = &fs.decls[cc as usize];
                        cd.kind == DeclKind::Prop && &*cd.name == "KEYCODE_BACK"
                    });
                }
                false
            })
        }
        Some(Cls::Lib(lib)) => lib.members.iter().any(|m| &*m.name == "KEYCODE_BACK"),
        None => false,
    }
}

fn resolves_to_key_event_keycode_back(cx: &mut Typed, node: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    if let Some(q) = tree.parent_of(node).filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node)) {
        let Some(recv) = tree.first_child(q).filter(|&r| r != node) else { return false };
        if let Some(owner_fq) = resolve_classifier_fq(cx, recv) {
            if owner_fq == KEY_EVENT {
                return true;
            }
            if cx.is_subclass_of(&owner_fq, KEY_EVENT) && !class_declares_own_keycode_back(cx, &owner_fq) {
                return true;
            }
        }
        return false;
    }
    match cx.sem.resolve_value(node, b"KEYCODE_BACK") {
        Val::Member(m) => &*m.sig.owner == KEY_EVENT,
        Val::Top(sigs) if sigs.len() == 1 => &*sigs[0].owner == KEY_EVENT,
        Val::Unknown(_) => {
            // Static import `import android.view.KeyEvent.KEYCODE_BACK` or `import android.view.KeyEvent.*`
            // when not shadowed by a local or file-level declaration.
            let shadowed = cx.sem.fs.decls.iter().any(|d| d.parent == NONE && &*d.name == "KEYCODE_BACK");
            if shadowed {
                return false;
            }
            imports(f).any(|i| {
                (!i.star && i.path == b"android.view.KeyEvent.KEYCODE_BACK" && i.alias.is_none())
                    || (i.star && i.path == b"android.view.KeyEvent")
            })
        }
        _ => false,
    }
}

/// Mirror `UElement.uastParent.skipParenthesizedExprUp()` over Kotlin's CST, skipping CST-only
/// wrapper nodes (`Condition`, `Then`, `Else`, `WhenConditionExpr`, `Parenthesized`).
fn uast_parent_skip_parens(f: &KtFile, node: u32) -> Option<u32> {
    let tree = f.tree;
    let mut cur = tree.parent_of(node)?;
    while matches!(tree.k(cur), K::Parenthesized | K::Condition | K::Then | K::Else | K::WhenConditionExpr) {
        cur = tree.parent_of(cur)?;
    }
    Some(cur)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["application"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if let Some(a) = f.attr_uri(e, ANDROID_URI, b"enableOnBackInvokedCallback") {
            let n = if f.value(a).as_ref() == b"true" { 1 } else { 2 };
            out.fact(APP_BACK_CALLBACK, e, f.elem(e).start, b"", b"", b"", n);
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        if f.text_str(node).trim_matches('`') != "KEYCODE_BACK" {
            return;
        }
        if is_ignored_name_ref(f, node) {
            return;
        }
        if !resolves_to_key_event_keycode_back(cx, node) {
            return;
        }
        let Some(keycode_back) = uast_parent_skip_parens(f, node) else { return };
        let Some(parent) = uast_parent_skip_parens(f, keycode_back) else { return };
        let Some(if_expr) = uast_parent_skip_parens(f, parent) else { return };
        let tree = f.tree;
        if matches!(tree.k(if_expr), K::If | K::WhenEntry) || tree.k(parent) == K::WhenEntry {
            out.fact(KEYCODE_BACK_HIT, node, f.span(keycode_back).0, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&GESTURE_BACK_NAVIGATION) {
            return;
        }
        let hits = p.own(KEYCODE_BACK_HIT);
        if hits.is_empty() {
            return;
        }
        let app_attrs = p.own_lint_order(APP_BACK_CALLBACK);
        if p.modules.is_empty() {
            let enabled = app_attrs.iter().any(|a| a.n == 1);
            if enabled {
                for h in hits {
                    out.report(&GESTURE_BACK_NAVIGATION, h, MSG);
                }
            }
            return;
        }

        let mut cache: std::collections::HashMap<u32, bool> = std::collections::HashMap::new();
        for h in hits {
            if p.in_test_sources(h.file) {
                continue;
            }
            let main_list = mains(p, h.file);
            let enabled = main_list.into_iter().any(|m| {
                *cache.entry(m).or_insert_with(|| {
                    // Own non-test manifests take precedence over dependencies.
                    if let Some(own) = app_attrs.iter().find(|a| !p.in_test_sources(a.file) && p.module(a.file) == m) {
                        return own.n == 1;
                    }
                    // Local project dependencies.
                    if m != CLI {
                        if let Some(dep) = app_attrs.iter().find(|a| {
                            !p.in_test_sources(a.file) && {
                                let fm = p.module(a.file);
                                fm != u32::MAX && depends_on(p, m, fm)
                            }
                        }) {
                            return dep.n == 1;
                        }
                        if let Some(model) = p.model.as_deref() {
                            if let Some(dir) = p.modules.get(m as usize) {
                                if let Some(lib_manifests) = model.module_manifests(dir) {
                                    for path in lib_manifests {
                                        if let Ok(src) = std::fs::read(path) {
                                            if let Some(val) = manifest_back_callback(&src) {
                                                return val;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    false
                })
            });
            if enabled {
                out.report(&GESTURE_BACK_NAVIGATION, h, MSG);
            }
        }
    }
}
