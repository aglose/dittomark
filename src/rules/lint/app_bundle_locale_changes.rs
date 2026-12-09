//! lint's `AppBundleLocaleChangesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AppBundleLocaleChangesDetector.kt`.
//! Issues:
//! - AppBundleLocaleChanges: App Bundle handling of runtime locale changes (kotlin-semantic)
//!
//! Reports the first unsuppressed call to `Configuration.setLocale`/`setLocales` or assignment
//! to `Configuration.locale` when neither Play Core's `SplitInstallRequest.Builder.addLanguage` /
//! suspend `SplitInstallManager.requestInstall(..., languages = ...)` is called anywhere in the
//! project nor `bundle { language { enableSplit = false } }` is configured in Gradle.

use super::foreground_service_permission::{depends_on, mains, CLI};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::flag;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static APP_BUNDLE_LOCALE_CHANGES: RuleMeta = RuleMeta {
    id: "AppBundleLocaleChanges",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&APP_BUNDLE_LOCALE_CHANGES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "Found dynamic locale changes, but did not find corresponding Play Core library calls for downloading languages and splitting by language is not disabled in the `bundle` configuration";

/// A dynamic locale change on `android.content.res.Configuration`.
const LOCALE_CHANGE: u16 = 1;
/// A Play Core language download call (or an unresolved call that could be one).
const PLAY_CORE: u16 = 2;
/// `bundle { language { enableSplit = false } }` in `build.gradle.kts`.
const BUNDLE_NO_SPLIT: u16 = 3;

const CONFIG_FQ: &str = "android.content.res.Configuration";
const SPLIT_BUILDER_FQ: &str = "com.google.android.play.core.splitinstall.SplitInstallRequest.Builder";
const SPLIT_MANAGER_FQ: &str = "com.google.android.play.core.splitinstall.SplitInstallManager";

#[derive(Default)]
pub struct Check;

fn call_location_offset(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

fn has_languages_request_args(f: &KtFile, call: u32) -> bool {
    let tree = f.tree;
    let Some(arg_list) = tree.child(call, K::ValueArgumentList) else { return false };
    let mut count = 0usize;
    let mut has_named_languages = false;
    for arg in tree.children(arg_list) {
        if tree.k(arg) != K::ValueArgument {
            continue;
        }
        count += 1;
        if let Some(name) = tree.child(arg, K::ValueArgumentName) {
            if f.text_str(name).trim().trim_end_matches('=').trim() == "languages" {
                has_named_languages = true;
            }
        }
    }
    count == 2 || has_named_languages
}

fn enclosing_dsl_names(f: &KtFile, node: u32) -> Vec<String> {
    let tree = f.tree;
    let mut names = Vec::new();
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        if tree.k(p) == K::Call {
            if let Some(callee) = tree.first_child(p).filter(|&c| tree.k(c) == K::NameRef) {
                names.push(f.text_str(callee).trim_matches('`').to_string());
            }
        }
        cur = tree.parent_of(p);
    }
    names
}

fn comment_suppressed(p: &Project, fact: &Fact) -> bool {
    let ignore = p.s(fact.ignore);
    !ignore.is_empty()
        && ignore.split(|&b| b == b',').any(|part| {
            part.strip_prefix(b"!").is_some_and(|dir| {
                crate::xml::directive_names(dir, "AppBundleLocaleChanges")
                    || crate::xml::directive_names(dir, "AndroidLintAppBundleLocaleChanges")
                    || crate::xml::directive_names(dir, "Correctness")
                    || crate::xml::directive_names(dir, "all")
            })
        })
}

fn groovy_disables_language_split(p: &Project, module: u32) -> bool {
    let dir = match p.modules.get(module as usize) {
        Some(d) if !d.is_empty() => p.root.join(d),
        _ => p.root.clone(),
    };
    let groovy = dir.join("build.gradle");
    if let Ok(text) = std::fs::read_to_string(groovy) {
        if text.contains("enableSplit") {
            return true;
        }
    }
    false
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Binary]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::Call => {
                let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else { return };
                let written = f.text_str(callee_node).trim_matches('`');
                match written {
                    "setLocale" | "setLocales" => {
                        let is_config = cx.for_all_callees(node, |_, callee| Some(&*callee.sig.owner == CONFIG_FQ));
                        if is_config == Some(true) {
                            let off = call_location_offset(f, node);
                            out.fact(LOCALE_CHANGE, node, off, b"", b"", b"", 0);
                        }
                    }
                    "addLanguage" => {
                        let cancels = match cx.callees(node) {
                            Err(_) => true,
                            Ok(cands) if cands.is_empty() => true,
                            Ok(cands) => cands.iter().any(|c| &*c.sig.owner == SPLIT_BUILDER_FQ),
                        };
                        if cancels {
                            out.fact(PLAY_CORE, node, f.span(node).0, b"", b"", b"", 0);
                        }
                    }
                    "requestInstall" => {
                        if !has_languages_request_args(f, node) {
                            return;
                        }
                        let cancels = match cx.callees(node) {
                            Err(_) => true,
                            Ok(cands) if cands.is_empty() => true,
                            Ok(cands) => cands.iter().any(|c| {
                                let is_suspend = (c.sig.flags & flag::SUSPEND) != 0;
                                let is_mgr_recv = c.sig.recv.as_ref().and_then(ty::fq_of) == Some(SPLIT_MANAGER_FQ)
                                    || c.sig.params.first().and_then(|p| ty::fq_of(&p.ty)) == Some(SPLIT_MANAGER_FQ);
                                is_suspend && is_mgr_recv
                            }),
                        };
                        if cancels {
                            out.fact(PLAY_CORE, node, f.span(node).0, b"", b"", b"", 0);
                        }
                    }
                    _ => {}
                }
            }
            K::Binary => {
                let kids: Vec<u32> = tree.children(node).collect();
                if kids.len() != 3 || f.text_str(kids[1]).trim() != "=" {
                    return;
                }
                let lhs = kids[0];
                let (name_ref, is_config_locale) = match tree.k(lhs) {
                    K::DotQualified | K::SafeQualified => {
                        let Some(sel) = tree.last_child(lhs).filter(|&c| tree.k(c) == K::NameRef) else { return };
                        if f.text_str(sel).trim_matches('`') != "locale" {
                            return;
                        }
                        let Some(recv) = tree.first_child(lhs) else { return };
                        let t = cx.sem.type_of(recv);
                        (sel, ty::fq_of(&t) == Some(CONFIG_FQ))
                    }
                    K::NameRef => {
                        if f.text_str(lhs).trim_matches('`') != "locale" {
                            return;
                        }
                        let is_cfg = match cx.sem.resolve_value(lhs, b"locale") {
                            Val::Member(mem) => &*mem.sig.owner == CONFIG_FQ,
                            _ => false,
                        };
                        (lhs, is_cfg)
                    }
                    _ => return,
                };
                if is_config_locale {
                    out.fact(LOCALE_CHANGE, name_ref, f.span(name_ref).0, b"", b"", b"", 0);
                }
            }
            _ => {}
        }
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary, K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let disabled = match tree.k(n) {
            K::Binary => {
                let kids: Vec<u32> = tree.children(n).collect();
                kids.len() == 3
                    && f.text_str(kids[1]).trim() == "="
                    && f.text_str(kids[0]).trim() == "enableSplit"
                    && f.text_str(kids[2]).trim() == "false"
            }
            K::Call => {
                let Some(sel) = tree.first_child(n).filter(|&c| tree.k(c) == K::NameRef) else { return };
                if f.text_str(sel).trim() != "set" {
                    return;
                }
                let Some(p) = tree.parent_of(n).filter(|&p| tree.k(p) == K::DotQualified) else { return };
                let Some(recv) = tree.first_child(p) else { return };
                if f.text_str(recv).trim() != "enableSplit" {
                    return;
                }
                let Some(arg_list) = tree.child(n, K::ValueArgumentList) else { return };
                f.text_str(arg_list).trim() == "(false)"
            }
            _ => false,
        };
        if !disabled {
            return;
        }
        let parents = enclosing_dsl_names(f, n);
        if parents.first().map(String::as_str) == Some("language") && parents.get(1).map(String::as_str) == Some("bundle") {
            out.fact(BUNDLE_NO_SPLIT, n, f.span(n).0, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&APP_BUNDLE_LOCALE_CHANGES) {
            return;
        }
        let changes: Vec<&Fact> = p.own_lint_order(LOCALE_CHANGE);
        if changes.is_empty() {
            return;
        }
        let play_core = p.own(PLAY_CORE);
        let no_split = p.own(BUNDLE_NO_SPLIT);

        if p.modules.is_empty() {
            // CLI layout (lint global analysis): comment-suppressed sites are skipped when
            // selecting the first site; annotation suppression is applied at report time.
            if !play_core.is_empty() || !no_split.is_empty() || groovy_disables_language_split(p, CLI) {
                return;
            }
            if let Some(first) = changes.iter().find(|f| !comment_suppressed(p, f)) {
                out.report(&APP_BUNDLE_LOCALE_CHANGES, first, MSG);
            }
            return;
        }

        // Gradle layout (lint partial analysis): check per main project.
        let mut seen_mains: Vec<u32> = Vec::new();
        for c in &changes {
            if p.in_test_sources(c.file) {
                continue;
            }
            for m in mains(p, c.file) {
                if !seen_mains.contains(&m) {
                    seen_mains.push(m);
                }
            }
        }
        for m in seen_mains {
            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && m != CLI && depends_on(p, m, fm))
            };
            if play_core.iter().any(|f| in_scope(f.file))
                || no_split.iter().any(|f| in_scope(f.file))
                || (m != CLI && groovy_disables_language_split(p, m))
            {
                continue;
            }
            if let Some(first) = changes.iter().find(|f| in_scope(f.file) && !out.suppressed_at(&APP_BUNDLE_LOCALE_CHANGES, f)) {
                out.report(&APP_BUNDLE_LOCALE_CHANGES, first, MSG);
            }
        }
    }
}
