//! lint's `SplashScreenDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SplashScreenDetector.kt`.
//! Issues:
//! - CustomSplashScreen: Application-defined Launch Screen (kotlin-semantic)
//!
//! Reports classes whose simple name contains `SplashScreen`, `SplashActivity`, `LaunchActivity`,
//! or `LaunchScreen` (case-insensitive) that extend `android.app.Activity`,
//! `androidx.fragment.app.Fragment`, `android.support.v4.app.Fragment`, or `android.view.View`
//! (resolved through the full class hierarchy), when the main project's `targetSdkVersion >= 31`.

use super::foreground_service_permission::{mains, target_of};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static CUSTOM_SPLASH_SCREEN: RuleMeta = RuleMeta {
    id: "CustomSplashScreen",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUSTOM_SPLASH_SCREEN];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "The application should not provide its own launch screen";

const KEYWORDS: &[&str] = &["splashscreen", "splashactivity", "launchactivity", "launchscreen"];

const PROHIBITED_SUPERCLASSES: &[&str] = &[
    "android.app.Activity",
    "android.support.v4.app.Fragment",
    "androidx.fragment.app.Fragment",
    "android.view.View",
];

const SPLASH_CLASS: u16 = 1;

#[derive(Default)]
pub struct Check;

fn has_splash_keyword(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    KEYWORDS.iter().any(|k| lower.contains(k))
}

fn decl_fq_of(cx: &Typed, node: u32) -> Option<String> {
    cx.sem.fs.decls.iter().find(|d| d.node == node).map(|d| d.fq.to_string())
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Typed, cls: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(name_node) = tree.child(cls, K::Name) else { return };
        let simple = f.text_str(name_node).trim_matches('`');
        if !has_splash_keyword(simple) {
            return;
        }
        let Some(fq) = decl_fq_of(cx, cls) else { return };
        let lin = cx.sem.lin(&fq);
        let extends_prohibited = lin.items.iter().any(|t| ty::fq_of(t).is_some_and(|s| PROHIBITED_SUPERCLASSES.contains(&s)));
        if extends_prohibited {
            out.fact(SPLASH_CLASS, cls, f.span(name_node).0, b"", b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&CUSTOM_SPLASH_SCREEN) {
            return;
        }
        let gradle = !p.modules.is_empty();
        for fact in p.own(SPLASH_CLASS) {
            if gradle && p.in_test_sources(fact.file) {
                continue;
            }
            if target_of(p, mains(p, fact.file)[0]).is_some_and(|t| t >= 31) {
                out.report(&CUSTOM_SPLASH_SCREEN, fact, MSG);
            }
        }
    }
}
