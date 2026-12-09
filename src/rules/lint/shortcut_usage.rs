//! lint's `ShortcutUsageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ShortcutUsageDetector.kt`.
//! Issues:
//! - ReportShortcutUsage: Report shortcut usage (kotlin-syntactic)
//!
//! lint resolves calls of `setDynamicShortcuts`, `addDynamicShortcuts`, `pushDynamicShortcut` and
//! `reportShortcutUsed` and keeps those that are members of `android.content.pm.ShortcutManager`
//! or `androidx.core.content.pm.ShortcutManagerCompat`. When the analysed app calls neither
//! `pushDynamicShortcut` nor `reportShortcutUsed`, every set/add call is reported; nothing is
//! reported for a library (`mainProject.isLibrary`).
//!
//! greenlight (Kotlin only) takes a set/add call as `ShortcutManager`'s where the file shows it: a
//! `ShortcutManagerCompat.x(…)` call (by the file's imports, or fully qualified), or a receiver
//! the file shows to be a `ShortcutManager` (`getSystemService(ShortcutManager::class.java)`, a
//! declared type, a cast). A call it cannot place is not reported. The other way round it must
//! not guess either: any call named `pushDynamicShortcut` or `reportShortcutUsed`, whatever its
//! receiver, counts as tracking shortcut usage, so a project that may track usage gets nothing.
//!
//! The analysed app: lint runs per application module over its dependencies (`checkDependencies`,
//! the partial results of every module merged). greenlight takes each application module of the
//! Gradle build with the modules it depends on, directly or not; in lint's command-line layout
//! (no Gradle build) the project itself, unless `project.properties` makes it a library. Java code
//! (not read by greenlight) may track usage: an analysed module with Java sources reports nothing;
//! so does an app whose dependencies the build scripts may hide (`module_closure`: a Groovy
//! script, a project path that names no module directory) if any module tracks usage or has
//! Java sources.

use super::tile_service_activity::types;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static REPORT_SHORTCUT_USAGE: RuleMeta = RuleMeta {
    id: "ReportShortcutUsage",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REPORT_SHORTCUT_USAGE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A `setDynamicShortcuts` / `addDynamicShortcuts` call of a shortcut manager, at the call
/// (with its receiver).
const SET: u16 = 1;
/// A call that may track shortcut usage (`pushDynamicShortcut`, `reportShortcutUsed`).
const TRACK: u16 = 2;

const SHORTCUT_MANAGER: types::Ty = types::Ty {
    simple: b"ShortcutManager",
    fq: "android.content.pm.ShortcutManager",
    fluent: &[],
    class_literal_calls: &[b"getSystemService"],
    returned_by: &[],
};
const COMPAT: &str = "androidx.core.content.pm.ShortcutManagerCompat";

const URL: &str = "https://developer.android.com/develop/ui/views/launch/shortcuts/managing-shortcuts#track-usage";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name) = callee_name(f, n) else { return };
        match name {
            b"pushDynamicShortcut" | b"reportShortcutUsed" => out.fact(TRACK, n, f.span(n).0, b"", b"", b"", 0),
            b"setDynamicShortcuts" | b"addDynamicShortcuts" => {
                let tree = f.tree;
                let Some(q) = tree.parent_of(n).filter(|&q| matches!(tree.k(q), K::DotQualified | K::SafeQualified)) else { return };
                let Some((recv, sel)) = qualified_parts(f, q) else { return };
                if sel != n {
                    return;
                }
                let recv = deparenthesize(f, recv);
                let ok = match tree.k(recv) {
                    // `ShortcutManagerCompat.setDynamicShortcuts(context, list)`.
                    K::NameRef if f.text(recv) == b"ShortcutManagerCompat" || imported(f, f.text(recv)).is_some() => {
                        refers_to(f, f.text(recv), COMPAT) || types::has_type(f, recv, &SHORTCUT_MANAGER, 0)
                    }
                    K::DotQualified if f.text(recv) == COMPAT.as_bytes() => true,
                    _ => types::has_type(f, recv, &SHORTCUT_MANAGER, 0),
                };
                if ok {
                    // `context.getLocation(node)` of a qualified call starts at its receiver.
                    out.fact(SET, n, f.span(q).0, b"", b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let sets = p.own(SET);
        if sets.is_empty() {
            return;
        }
        let tracks = p.own(TRACK);
        let message = format!(
            "Calling this method indicates use of dynamic shortcuts, but there are no calls to methods that track shortcut usage, such as `pushDynamicShortcut` or `reportShortcutUsed`. Calling these methods is recommended, as they track shortcut usage and allow launchers to adjust which shortcuts appear based on activation history. Please see {URL}"
        );
        if p.modules.is_empty() || p.module_info.is_empty() {
            // lint's command-line layout: one project. greenlight does not read Java: Java code may
            // track usage.
            if p.android_library || !tracks.is_empty() || p.has_java() {
                return;
            }
            for fact in sets {
                out.report(&REPORT_SHORTCUT_USAGE, fact, message.as_str());
            }
            return;
        }
        let apps: Vec<usize> = p.module_info.iter().enumerate().filter(|(_, m)| m.kind == ModuleKind::Application).map(|(i, _)| i).collect();
        let mut reported = vec![false; sets.len()];
        for app in apps {
            let (analysed, unsure) = super::missing_class::module_closure(p, app);
            // Where the build may hide a dependency, any module may be analysed with the app; and
            // Java code (which greenlight does not read) may track usage.
            let maybe = |m: u32| unsure || analysed.get(m as usize).copied().unwrap_or(false);
            if tracks.iter().any(|t| maybe(p.module(t.file))) || (0..p.modules.len() as u32).any(|m| maybe(m) && p.has_java_in_module(m)) {
                continue;
            }
            for (i, fact) in sets.iter().enumerate() {
                if !reported[i] && analysed.get(p.module(fact.file) as usize).copied().unwrap_or(false) {
                    reported[i] = true;
                    out.report(&REPORT_SHORTCUT_USAGE, fact, message.as_str());
                }
            }
        }
    }
}

