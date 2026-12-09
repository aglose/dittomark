//! lint's `MediaBrowserServiceCompatVersionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MediaBrowserServiceCompatVersionDetector.kt`.
//! Issues:
//! - IncompatibleMediaBrowserServiceCompatVersion: Obsolete version of MediaBrowserServiceCompat
//!   (kotlin-semantic + project model)
//!
//! Reports on the module's `build.gradle.kts` (via lint's `GradleDetector.getDependencyLocation`
//! heuristic) when a non-test class/object strictly extends
//! `android.support.v4.media.MediaBrowserServiceCompat` and `.greenlight/model` shows the module's
//! resolved `com.android.support:support-v4` compile dependency is older than `24.0.0`.
//! Stays silent when `.greenlight/model` is absent (matching CLI lint where `buildVariant` is null).

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::stub::DeclKind;
use crate::sem::ty;
use std::cmp::Ordering;
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION: RuleMeta = RuleMeta {
    id: "IncompatibleMediaBrowserServiceCompatVersion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MEDIA_BROWSER_SERVICE_COMPAT: &str = "android.support.v4.media.MediaBrowserServiceCompat";
const SUPPORT_V4_GROUP: &str = "com.android.support";
const SUPPORT_V4_ARTIFACT: &str = "support-v4";
const MSG: &str = "Using a version of the class that is not forward compatible";

/// A non-test Kotlin class/object strictly extending `MediaBrowserServiceCompat`.
const EXTENDS_MBSC: u16 = 1;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if !out.is_enabled(&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION) || cx.is_test_source() {
            return;
        }
        let fs = cx.sem.fs;
        let f = cx.f;
        for d in &fs.decls {
            if !matches!(d.kind, DeclKind::Class | DeclKind::Object | DeclKind::Companion) {
                continue;
            }
            if d.fq.is_empty() || d.fq.as_ref() == MEDIA_BROWSER_SERVICE_COMPAT {
                continue;
            }
            let lin = cx.sem.lin(&d.fq);
            if lin.items.iter().any(|t| ty::fq_of(t) == Some(MEDIA_BROWSER_SERVICE_COMPAT)) {
                out.fact(EXTENDS_MBSC, d.node, f.span(d.node).0, b"", b"", b"", 0);
            }
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::ObjectLiteral]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        if !out.is_enabled(&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION) || cx.is_test_source() {
            return;
        }
        let tree = cx.f.tree;
        let Some(decl) = tree.child(n, K::ObjectDeclaration) else { return };
        let (supers, _) = cx.sem.node_supers(decl);
        for st in &supers {
            if matches!(cx.sem.as_super(st, MEDIA_BROWSER_SERVICE_COMPAT), Ok(Some(_))) {
                out.fact(EXTENDS_MBSC, n, cx.f.span(n).0, b"", b"", b"", 0);
                return;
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
        if !out.is_enabled(&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION) {
            return;
        }
        let Some(model) = p.model.as_deref() else { return };
        let facts = p.own(EXTENDS_MBSC);
        if facts.is_empty() {
            return;
        }
        let mut checked_modules: HashSet<u32> = HashSet::new();
        for fact in facts {
            if p.in_test_sources(fact.file) {
                continue;
            }
            let m = p.module(fact.file);
            if m == u32::MAX || !checked_modules.insert(m) {
                continue;
            }
            let Some(mod_dir) = p.modules.get(m as usize) else { continue };
            let Some(mm) = model.find_module(mod_dir) else { continue };
            let Some(version) = find_main_compile_version(model, mm, "com.android.support:support-v4:") else {
                continue;
            };
            if version.trim().is_empty() {
                continue;
            }
            if compare_gradle_version(version, "24.0.0") != Ordering::Less {
                continue;
            }
            let Some(gradle_file) = find_module_build_file(p, m) else { continue };
            let text = std::fs::read_to_string(p.root.join(p.path(gradle_file))).ok();
            let pos = text
                .as_deref()
                .and_then(|src| dependency_location(src, SUPPORT_V4_GROUP, SUPPORT_V4_ARTIFACT, version));
            match pos {
                Some((line, col)) => out.report_at(&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION, gradle_file, line, col, MSG),
                None => out.report_file(&INCOMPATIBLE_MEDIA_BROWSER_SERVICE_COMPAT_VERSION, gradle_file, MSG),
            }
        }
    }
}

/// Find the resolved version of `prefix` (`"group:artifact:"`) on a module's main compile classpath.
fn find_main_compile_version<'a>(model: &'a crate::model::Model, mm: &crate::model::Module, prefix: &str) -> Option<&'a str> {
    for (cfg, ids) in &mm.classpaths {
        if cfg.to_ascii_lowercase().contains("test") {
            continue;
        }
        for &idx in ids {
            if let Some(art) = model.artifacts.get(idx) {
                if let Some(ver) = art.coordinates.strip_prefix(prefix) {
                    return Some(ver);
                }
            }
        }
    }
    None
}

/// Find the module's `build.gradle.kts` file index in `Project::files`.
pub(super) fn find_module_build_file(p: &Project, module: u32) -> Option<u32> {
    let dir = p.modules.get(module as usize)?;
    let want = if dir.is_empty() || dir == "." {
        "build.gradle.kts".to_string()
    } else {
        format!("{dir}/build.gradle.kts")
    };
    p.files.iter().position(|f| f.rel == want).map(|i| i as u32)
}

/// `GradleDetector.Companion.getDependencyLocation(context, group, artifact, version)` over a
/// build script's text: tries `group:artifact:version`, `group:artifact`, `artifact`, `group`
/// using lint's `guessGradleLocationForFile` comment-skipping heuristic.
pub(super) fn dependency_location(src: &str, group: &str, artifact: &str, version: &str) -> Option<(u32, u32)> {
    let full = format!("{group}:{artifact}:{version}");
    let ga = format!("{group}:{artifact}");
    for pat in [full.as_str(), ga.as_str(), artifact, group] {
        if pat.is_empty() {
            continue;
        }
        if let Some(off) = guess_gradle_offset(src, pat) {
            return Some(offset_to_line_col(src, off));
        }
    }
    None
}

/// `Lint.guessGradleLocationForFile`: if `pat` occurs once, return its byte offset; if multiple
/// times, scan skipping `//` and `/* ... */` comments for the first non-comment match.
fn guess_gradle_offset(src: &str, pat: &str) -> Option<usize> {
    let first = src.find(pat)?;
    if src[first + pat.len()..].find(pat).is_none() {
        return Some(first);
    }
    let bytes = src.as_bytes();
    let pat_bytes = pat.as_bytes();
    let mut i = 0;
    while i + pat_bytes.len() <= bytes.len() {
        if bytes[i] == b'/' && i + 1 < bytes.len() {
            if bytes[i + 1] == b'/' {
                i += 2;
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
                continue;
            }
            if bytes[i + 1] == b'*' {
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(bytes.len());
                continue;
            }
        }
        if bytes[i..].starts_with(pat_bytes) {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn offset_to_line_col(src: &str, off: usize) -> (u32, u32) {
    let before = &src[..off.min(src.len())];
    let line = before.bytes().filter(|&b| b == b'\n').count() as u32 + 1;
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    let col = before[line_start..].encode_utf16().count() as u32 + 1;
    (line, col)
}

/// Gradle/Maven version comparison matching `com.android.ide.common.gradle.Version`:
/// numeric segments compared numerically; pre-release qualifiers (`-alpha01`, `-rc1`) sort before
/// the final release of the same numeric tuple.
pub(super) fn compare_gradle_version(a: &str, b: &str) -> Ordering {
    fn split_parts(v: &str) -> Vec<&str> {
        v.split(['.', '-', '+', '_']).filter(|s| !s.is_empty()).collect()
    }
    let (a, b) = (split_parts(a), split_parts(b));
    for i in 0..a.len().max(b.len()) {
        let num = |s: Option<&&str>| s.map(|s| s.parse::<u64>().ok());
        let ord = match (num(a.get(i)), num(b.get(i))) {
            (Some(Some(x)), Some(Some(y))) => x.cmp(&y),
            (Some(Some(_)), Some(None)) => Ordering::Greater,
            (Some(None), Some(Some(_))) => Ordering::Less,
            (Some(None), Some(None)) => a[i].cmp(b[i]),
            (Some(Some(x)), None) => {
                if x == 0 {
                    Ordering::Equal
                } else {
                    Ordering::Greater
                }
            }
            (Some(None), None) => Ordering::Less,
            (None, Some(Some(y))) => {
                if y == 0 {
                    Ordering::Equal
                } else {
                    Ordering::Less
                }
            }
            (None, Some(None)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}
