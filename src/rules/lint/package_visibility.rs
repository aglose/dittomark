//! lint's `PackageVisibilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PackageVisibilityDetector.kt`.
//! Issues:
//! - QueryAllPackagesPermission: Using the QUERY_ALL_PACKAGES permission (xml-local)
//! - QueryPermissionsNeeded: Using APIs affected by query permissions (kotlin-semantic)
//!
//! Both issues require `targetSdkVersion >= 30`. `QueryPermissionsNeeded` checks resolved calls to
//! `PackageManager` (`getInstalledPackages`, `getInstalledApplications`,
//! `queryBroadcastReceivers`, `queryContentProviders`, `queryIntentServices`,
//! `queryIntentActivities`) and `Intent` (`resolveActivity`, `resolveActivityInfo`) against
//! `<queries>` and `QUERY_ALL_PACKAGES` in the merged manifest (including library AAR manifests
//! from `.greenlight/model` in Gradle builds; stays silent in Gradle builds when library manifests
//! are unavailable and neither declaration is already present in project manifests).

use super::foreground_service_permission::{depends_on, mains, CLI};
use super::security::main_target_sdk;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static QUERY_ALL_PACKAGES_PERMISSION: RuleMeta = RuleMeta {
    id: "QueryAllPackagesPermission",
    origin: Origin::Lint,
    set: "Compliance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static QUERY_PERMISSIONS_NEEDED: RuleMeta = RuleMeta {
    id: "QueryPermissionsNeeded",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&QUERY_ALL_PACKAGES_PERMISSION, &QUERY_PERMISSIONS_NEEDED];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `<uses-permission android:name="android.permission.QUERY_ALL_PACKAGES">`, at the attribute.
const QUERY_ALL_PACKAGES: u16 = 1;
/// `<queries>` element in a manifest.
const HAS_QUERIES: u16 = 2;
/// Call to a package-visibility-affected API (`n = 1` for `getInstalled*`, `0` otherwise).
const QUERY_CALL: u16 = 3;

/// The API level that introduced package visibility restrictions (Android 11).
const INITIAL_API: i64 = 30;

const PACKAGE_MANAGER: &str = "android.content.pm.PackageManager";
const INTENT: &str = "android.content.Intent";

const MSG_QUERY_ALL: &str = "As of Android 11, this method no longer returns information about all apps; see https://g.co/dev/packagevisibility for details";
const MSG_ADD_QUERIES: &str = "Consider adding a `<queries>` declaration to your manifest when calling this method; see https://g.co/dev/packagevisibility for details";

#[derive(Default)]
pub struct Check;

fn extends_class(cx: &mut Typed, owner: &str, target: &str) -> bool {
    owner == target || cx.sem.lin(owner).items.iter().any(|t| ty::fq_of(t) == Some(target))
}

fn manifest_query_flags(src: &[u8]) -> (bool, bool) {
    let mut doc = crate::xml::XmlDoc::default();
    doc.parse(src);
    let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src, doc: &doc, kind: XmlKind::Manifest };
    let Some(root) = f.root() else { return (false, false) };
    let (mut has_queries, mut has_query_all) = (false, false);
    for e in f.children(root) {
        match f.name(e) {
            b"queries" => has_queries = true,
            b"uses-permission" => {
                if f.attr_uri(e, ANDROID_URI, b"name").is_some_and(|a| f.value(a).as_ref() == b"android.permission.QUERY_ALL_PACKAGES") {
                    has_query_all = true;
                }
            }
            _ => {}
        }
    }
    (has_queries, has_query_all)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-permission", "queries"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        match f.name(e) {
            b"uses-permission" => {
                let Some(a) = f.attr_uri(e, ANDROID_URI, b"name") else { return };
                if *f.value(a) == *b"android.permission.QUERY_ALL_PACKAGES" {
                    // `context.getLocation(permission)`: the attribute.
                    out.fact(QUERY_ALL_PACKAGES, e, a.name_start, b"", b"", b"", 0);
                }
            }
            b"queries" => {
                out.fact(HAS_QUERIES, e, f.elem(e).start, b"", b"", b"", 0);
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
        let (target_owner, query_all) = match name {
            "getInstalledPackages" | "getInstalledApplications" => (PACKAGE_MANAGER, 1u64),
            "queryBroadcastReceivers" | "queryContentProviders" | "queryIntentServices" | "queryIntentActivities" => (PACKAGE_MANAGER, 0u64),
            "resolveActivity" | "resolveActivityInfo" => (INTENT, 0u64),
            _ => return,
        };
        if cx.for_all_callees(call, |cx, callee| Some(extends_class(cx, &callee.sig.owner, target_owner))) == Some(true) {
            out.fact(QUERY_CALL, call, f.span(callee_node).0, b"", b"", b"", query_all);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let query_all_perms = p.own(QUERY_ALL_PACKAGES);
        if out.is_enabled(&QUERY_ALL_PACKAGES_PERMISSION) {
            for fact in query_all_perms {
                if main_target_sdk(p, fact.file).is_some_and(|target| target >= INITIAL_API) {
                    out.report(
                        &QUERY_ALL_PACKAGES_PERMISSION,
                        fact,
                        "A `<queries>` declaration should generally be used instead of QUERY_ALL_PACKAGES; see https://g.co/dev/packagevisibility for details",
                    );
                }
            }
        }
        if !out.is_enabled(&QUERY_PERMISSIONS_NEEDED) {
            return;
        }
        let calls = p.own(QUERY_CALL);
        if calls.is_empty() {
            return;
        }
        let queries = p.own(HAS_QUERIES);
        if p.modules.is_empty() {
            let has_queries = !queries.is_empty();
            let has_query_all = !query_all_perms.is_empty();
            for c in calls {
                if !main_target_sdk(p, c.file).is_some_and(|t| t >= INITIAL_API) {
                    continue;
                }
                if c.n == 1 {
                    if !has_query_all {
                        out.report(&QUERY_PERMISSIONS_NEEDED, c, MSG_QUERY_ALL);
                    }
                } else if !has_queries && !has_query_all {
                    out.report(&QUERY_PERMISSIONS_NEEDED, c, MSG_ADD_QUERIES);
                }
            }
            return;
        }

        // Gradle layout: evaluate each call against its main module(s)' merged manifests.
        let mut cache: std::collections::HashMap<u32, Option<(bool, bool)>> = std::collections::HashMap::new();
        for c in calls {
            if p.in_test_sources(c.file) {
                continue;
            }
            if !main_target_sdk(p, c.file).is_some_and(|t| t >= INITIAL_API) {
                continue;
            }
            let main_list = mains(p, c.file);
            let mut any_unknown = false;
            let mut has_queries_any = false;
            let mut has_query_all_any = false;
            for m in main_list {
                let entry = *cache.entry(m).or_insert_with(|| {
                    let in_scope = |file: u32| -> bool {
                        if p.in_test_sources(file) {
                            return false;
                        }
                        let fm = p.module(file);
                        fm == m || (fm != u32::MAX && m != CLI && depends_on(p, m, fm))
                    };
                    let mut hq = queries.iter().any(|q| in_scope(q.file));
                    let mut hqa = query_all_perms.iter().any(|q| in_scope(q.file));
                    if hq && hqa {
                        return Some((true, true));
                    }
                    let model = p.model.as_deref()?;
                    let dir = p.modules.get(m as usize)?;
                    let lib_manifests = model.module_manifests(dir)?;
                    for path in lib_manifests {
                        let src = std::fs::read(path).ok()?;
                        let (lq, lqa) = manifest_query_flags(&src);
                        hq |= lq;
                        hqa |= lqa;
                    }
                    Some((hq, hqa))
                });
                match entry {
                    Some((hq, hqa)) => {
                        has_queries_any |= hq;
                        has_query_all_any |= hqa;
                    }
                    None => any_unknown = true,
                }
            }
            if any_unknown {
                continue;
            }
            if c.n == 1 {
                if !has_query_all_any {
                    out.report(&QUERY_PERMISSIONS_NEEDED, c, MSG_QUERY_ALL);
                }
            } else if !has_queries_any && !has_query_all_any {
                out.report(&QUERY_PERMISSIONS_NEEDED, c, MSG_ADD_QUERIES);
            }
        }
    }
}
