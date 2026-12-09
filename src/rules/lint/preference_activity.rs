//! lint's `PreferenceActivityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PreferenceActivityDetector.kt`.
//! Issues:
//! - ExportedPreferenceActivity: PreferenceActivity should not be exported (manifest + kotlin-semantic)
//!
//! Reports exported `<activity>` elements (explicit `android:exported="true"`, or implicit via
//! `<intent-filter>` without `android:exported`) whose class is `android.preference.PreferenceActivity`
//! or a subclass thereof, unless `targetSdk >= 19` and the subclass overrides
//! `isValidFragment(String)` (and is not implicitly exported at `targetSdk >= 31`).

use super::foreground_service_permission::{mains, target_of};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::stub::DeclKind;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static EXPORTED_PREFERENCE_ACTIVITY: RuleMeta = RuleMeta {
    id: "ExportedPreferenceActivity",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXPORTED_PREFERENCE_ACTIVITY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PREF_ACTIVITY: &str = "android.preference.PreferenceActivity";

/// Exported `<activity>` in a manifest: `a` = resolved FQ class name, `n` = 1 if implicitly exported.
const EXPORTED_ACT: u16 = 1;
/// Kotlin subclass of `android.preference.PreferenceActivity`: `a` = class FQ, `n` = 1 if overrides `isValidFragment(String)`.
const PREF_CLASS: u16 = 2;

#[derive(Default)]
pub struct Check;

fn resolve_manifest_class(pkg: &str, raw: &str) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() {
        return None;
    }
    if let Some(rest) = name.strip_prefix('.') {
        if pkg.is_empty() {
            return None;
        }
        return Some(format!("{pkg}.{rest}"));
    }
    if name.contains('.') {
        Some(name.to_string())
    } else if !pkg.is_empty() {
        Some(format!("{pkg}.{name}"))
    } else {
        None
    }
}

fn overrides_is_valid_fragment(cx: &mut Typed, fq: &str) -> Option<bool> {
    let lin = cx.sem.lin(fq);
    let mut classes: Vec<String> = vec![fq.to_string()];
    for t in &lin.items {
        if let Some(s) = ty::fq_of(t) {
            if s == PREF_ACTIVITY {
                break;
            }
            if !classes.iter().any(|c| c == s) {
                classes.push(s.to_string());
            }
        }
    }
    for cls_fq in &classes {
        if cls_fq == PREF_ACTIVITY {
            break;
        }
        if let Some(id) = cx.sem.w.classifier(cls_fq) {
            let fs = &cx.sem.w.files[id.0 as usize];
            for d in &fs.decls {
                if d.parent == id.1 && d.kind == DeclKind::Fun && d.name.as_ref() == "isValidFragment" && d.params.len() == 1 {
                    let p_ty = d.params[0].ty.as_ref().trim_end_matches('?');
                    if matches!(p_ty, "String" | "kotlin.String" | "java.lang.String") {
                        return Some(true);
                    }
                }
            }
        } else if let Some(cls) = cx.sem.w.cp.class(cls_fq) {
            for m in &cls.members {
                if m.name.as_ref() == "isValidFragment" && m.params.len() == 1 {
                    let p = ty::fq_of(&m.params[0].ty);
                    if matches!(p, Some("kotlin.String") | Some("java.lang.String")) {
                        return Some(true);
                    }
                }
            }
        } else {
            return None;
        }
    }
    if !lin.complete {
        return None;
    }
    Some(false)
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
        let pkg = f
            .attr(root, b"package")
            .map(|a| String::from_utf8_lossy(&f.value(a)).into_owned())
            .unwrap_or_default();
        for e in f.elems() {
            if f.name(e) != b"activity" {
                continue;
            }
            let explicit = f.attr_uri(e, ANDROID_URI, b"exported").map(|a| f.value(a));
            let (is_exported, implicit) = match explicit.as_deref() {
                Some(b"true") => (true, false),
                Some(b"false") => (false, false),
                _ => {
                    let has_intent_filter = f.children(e).any(|c| f.name(c) == b"intent-filter");
                    (has_intent_filter, has_intent_filter)
                }
            };
            if !is_exported {
                continue;
            }
            let Some(name_attr) = f.attr_uri(e, ANDROID_URI, b"name") else { continue };
            let name_val = f.value(name_attr);
            let raw_name = String::from_utf8_lossy(&name_val);
            let Some(fq) = resolve_manifest_class(&pkg, &raw_name) else { continue };
            out.fact(EXPORTED_ACT, e, f.elem(e).start, fq.as_bytes(), b"", b"", u64::from(implicit));
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn sem_node(&self, cx: &mut Typed, cls: u32, out: &mut Sink) {
        let Some(fq) = cx.sem.fs.decls.iter().find(|d| d.node == cls).map(|d| d.fq.to_string()) else { return };
        if fq == PREF_ACTIVITY {
            return;
        }
        let extends_pref = cx.sem.lin(&fq).items.iter().any(|t| ty::fq_of(t) == Some(PREF_ACTIVITY));
        if !extends_pref {
            return;
        }
        let Some(overrides) = overrides_is_valid_fragment(cx, &fq) else { return };
        out.fact(PREF_CLASS, cls, cx.f.span(cls).0, fq.as_bytes(), b"", b"", u64::from(overrides));
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&EXPORTED_PREFERENCE_ACTIVITY) {
            return;
        }
        let acts = p.own(EXPORTED_ACT);
        if acts.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();
        let classes = p.own(PREF_CLASS);
        for act in acts {
            if gradle && p.in_test_sources(act.file) {
                continue;
            }
            let fq = p.str(act.a);
            let implicit = act.n != 0;
            let target = target_of(p, mains(p, act.file)[0]);
            if fq == PREF_ACTIVITY {
                if !implicit || target.is_some_and(|t| t < 31) {
                    out.report(&EXPORTED_PREFERENCE_ACTIVITY, act, "`PreferenceActivity` should not be exported");
                }
                continue;
            }
            let normalized = fq.replace('$', ".");
            let Some(cls) = classes.iter().find(|c| p.str(c.a) == normalized) else { continue };
            let overrides = cls.n != 0;
            let should_report = match target {
                Some(t) if t < 19 => true,
                Some(t) if implicit && t >= 31 => true,
                Some(_) => !overrides,
                None => false,
            };
            if should_report {
                out.report(&EXPORTED_PREFERENCE_ACTIVITY, act, format!("`PreferenceActivity` subclass {fq} should not be exported"));
            }
        }
    }
}
