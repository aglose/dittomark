//! lint's `RegistrationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RegistrationDetector.java`.
//! Issues:
//! - Registered: Class is not registered in the manifest (opt-in, kotlin-semantic + manifest)
//!
//! Checks concrete, non-private subclasses of `Activity`, `Service`, `ContentProvider`, and
//! `Application` in non-library projects against `<application>` and its direct `<activity>`,
//! `<service>`, `<receiver>`, and `<provider>` children in `AndroidManifest.xml`.
//! `BroadcastReceiver` subclasses are intentionally ignored (they may be registered dynamically).

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind, NONE};
use crate::sem::ty;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static REGISTERED: RuleMeta = RuleMeta {
    id: "Registered",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REGISTERED];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Presence of a parsed `AndroidManifest.xml` in a module.
const HAS_MANIFEST: u16 = 1;
/// A class name registered in `AndroidManifest.xml`:
/// - `a`: resolved FQ name (or empty when manifest had no `package` attr for a relative name)
/// - `b`: `$`-to-`.` normalized FQ name (when `a` contains `$`)
/// - `c`: raw relative suffix (`.Foo` or `.Foo` for bare `Foo`) when `package` was absent
const MANIFEST_REG: u16 = 2;
/// A concrete non-private component class found in Kotlin source:
/// - `a`: fully qualified class name (dots, matching `UClass.getQualifiedName`)
/// - `b`: manifest tag name (`activity`, `service`, `provider`, `application`)
const CANDIDATE: u16 = 3;

const COMPONENT_CLASSES: &[(&str, &str)] = &[
    ("android.app.Activity", "activity"),
    ("android.app.Service", "service"),
    ("android.content.BroadcastReceiver", "receiver"),
    ("android.content.ContentProvider", "provider"),
    ("android.app.Application", "application"),
];

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
}

fn is_manifest_component_tag(tag: &[u8]) -> bool {
    matches!(tag, b"activity" | b"service" | b"receiver" | b"provider" | b"application")
}

fn record_manifest_elem(f: &XmlFile, e: u32, pkg: Option<&[u8]>, out: &mut Sink) {
    if !is_manifest_component_tag(f.name(e)) {
        return;
    }
    let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
    let val = f.value(a);
    if val.is_empty() {
        return;
    }
    if val.windows(2).any(|w| w == b"${") {
        // Unresolved manifest placeholder: keep suffix after last `}` if relative-like so we
        // conservatively avoid over-reporting on placeholder-named components.
        if let Some(dot) = val.rfind_byte(b'.') {
            out.fact(MANIFEST_REG, e, a.name_start, b"", b"", &val[dot..], 0);
        }
        return;
    }
    let resolved: Vec<u8> = if val.starts_with(b".") {
        let Some(p) = pkg.filter(|p| !p.is_empty()) else {
            out.fact(MANIFEST_REG, e, a.name_start, b"", b"", &val, 0);
            return;
        };
        let mut s = Vec::with_capacity(p.len() + val.len());
        s.extend_from_slice(p);
        s.extend_from_slice(&val);
        s
    } else if !val.contains(&b'.') {
        let Some(p) = pkg.filter(|p| !p.is_empty()) else {
            let mut rel = Vec::with_capacity(1 + val.len());
            rel.push(b'.');
            rel.extend_from_slice(&val);
            out.fact(MANIFEST_REG, e, a.name_start, b"", b"", &rel, 0);
            return;
        };
        let mut s = Vec::with_capacity(p.len() + 1 + val.len());
        s.extend_from_slice(p);
        s.push(b'.');
        s.extend_from_slice(&val);
        s
    } else {
        val.to_vec()
    };
    let dot_norm: Vec<u8> = if resolved.contains(&b'$') {
        resolved.iter().map(|&b| if b == b'$' { b'.' } else { b }).collect()
    } else {
        Vec::new()
    };
    out.fact(MANIFEST_REG, e, a.name_start, &resolved, &dot_norm, b"", 0);
}

trait RfindByte {
    fn rfind_byte(&self, b: u8) -> Option<usize>;
}

impl RfindByte for [u8] {
    fn rfind_byte(&self, b: u8) -> Option<usize> {
        self.iter().rposition(|&x| x == b)
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if f.kind != XmlKind::Manifest {
            return;
        }
        let Some(root) = f.root() else { return };
        out.fact(HAS_MANIFEST, root, f.elem(root).start, b"", b"", b"", 0);
        let pkg = f.attr(root, b"package").map(|a| f.value(a).into_owned());
        let Some(app) = f.children(root).find(|&c| f.name(c) == b"application") else { return };
        record_manifest_elem(f, app, pkg.as_deref(), out);
        for child in f.children(app) {
            record_manifest_elem(f, child, pkg.as_deref(), out);
        }
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&REGISTERED) || cx.is_test_source() {
            return;
        }
        let fs = cx.sem.fs;
        let f = cx.f;
        for d in &fs.decls {
            if !matches!(d.kind, DeclKind::Class | DeclKind::Object | DeclKind::Companion) {
                continue;
            }
            if d.fq.is_empty() || d.name.is_empty() {
                continue;
            }
            if d.flags & flag::ABSTRACT != 0 {
                continue;
            }
            // In Kotlin/JVM, top-level `private class` compiles to package-private (`isPrivate == false`),
            // while nested `private class` compiles to JVM `private` (`isPrivate == true`).
            if d.parent != NONE && (d.flags & flag::PRIVATE != 0) {
                continue;
            }
            let lin = cx.sem.lin(&d.fq);
            let mut matched_tag: Option<&str> = None;
            for &(base, tag) in COMPONENT_CLASSES {
                if lin.items.iter().any(|t| ty::fq_of(t) == Some(base)) {
                    matched_tag = Some(tag);
                    break;
                }
            }
            let Some(tag) = matched_tag else { continue };
            if tag == "receiver" {
                continue;
            }
            let name_off = f.name_node(d.node).map_or_else(|| f.span(d.node).0, |n| f.span(n).0);
            out.fact(CANDIDATE, d.node, name_off, d.fq.as_bytes(), tag.as_bytes(), b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if self.classpath.is_empty() || !out.is_enabled(&REGISTERED) {
            return;
        }
        let candidates = p.own(CANDIDATE);
        if candidates.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();
        if !gradle && p.android_library {
            return;
        }

        let mut has_manifest: HashSet<u32> = HashSet::new();
        for m in p.own(HAS_MANIFEST) {
            if gradle && p.in_test_sources(m.file) {
                continue;
            }
            has_manifest.insert(if gradle { p.module(m.file) } else { 0 });
        }

        let mut regs: HashMap<u32, HashSet<&str>> = HashMap::new();
        let mut rel_suffixes: HashMap<u32, Vec<&str>> = HashMap::new();
        for r in p.own(MANIFEST_REG) {
            if gradle && p.in_test_sources(r.file) {
                continue;
            }
            let m = if gradle { p.module(r.file) } else { 0 };
            let a = p.str(r.a);
            if !a.is_empty() {
                regs.entry(m).or_default().insert(a);
            }
            let b = p.str(r.b);
            if !b.is_empty() {
                regs.entry(m).or_default().insert(b);
            }
            let c = p.str(r.c);
            if !c.is_empty() {
                rel_suffixes.entry(m).or_default().push(c);
            }
        }

        for c in candidates {
            if gradle && p.in_test_sources(c.file) {
                continue;
            }
            if gradle && p.module_info(c.file).is_some_and(|mi| mi.kind == ModuleKind::Library) {
                continue;
            }
            let m = if gradle { p.module(c.file) } else { 0 };
            if !has_manifest.contains(&m) {
                continue;
            }
            let fqcn = p.str(c.a);
            if regs.get(&m).is_some_and(|set| set.contains(fqcn)) {
                continue;
            }
            if rel_suffixes.get(&m).is_some_and(|sufs| {
                sufs.iter().any(|s| {
                    let dot_s = s.replace('$', ".");
                    fqcn.ends_with(s) || fqcn.ends_with(&dot_s)
                })
            }) {
                continue;
            }
            let tag = p.str(c.b);
            out.report(&REGISTERED, c, format!("The `<{tag}> {fqcn}` is not registered in the manifest"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::REGISTERED;
    use crate::config::Config;
    use crate::engine::Engine;

    #[test]
    fn registered_is_opt_in_by_default() {
        assert!(!REGISTERED.default_active);
        let dir = std::env::temp_dir().join(format!("greenlight-reg-optin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/pkg")).unwrap();
        std::fs::write(dir.join("AndroidManifest.xml"), "<manifest package=\"pkg\"><application/></manifest>\n").unwrap();
        std::fs::write(dir.join("src/pkg/A.kt"), "package pkg\nimport android.app.Activity\nclass A : Activity()\n").unwrap();

        let mut default_cfg = Config::new(dir.clone());
        default_cfg.detekt_enabled = false;
        let engine_off = Engine::new(default_cfg);
        assert!(!engine_off.metas.iter().zip(&engine_off.states).any(|(m, s)| m.id == "Registered" && s.active));
        let run_off = engine_off.run();
        assert!(run_off.findings.iter().all(|f| run_off.metas[f.rule as usize].id != "Registered"));

        std::fs::write(dir.join("greenlight.toml"), "[lint]\nenable = [\"Registered\"]\n").unwrap();
        let mut enabled_cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
        enabled_cfg.detekt_enabled = false;
        let engine_on = Engine::new(enabled_cfg);
        assert!(engine_on.metas.iter().zip(&engine_on.states).any(|(m, s)| m.id == "Registered" && s.active));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
