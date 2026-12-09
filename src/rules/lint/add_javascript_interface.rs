//! lint's `AddJavascriptInterfaceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AddJavascriptInterfaceDetector.kt`.
//! Issues:
//! - AddJavascriptInterface: `addJavascriptInterface` Called (kotlin-semantic)
//!
//! Reports calls to `android.webkit.WebView.addJavascriptInterface(Object, String)` (including on
//! subclasses of `WebView`) when `minSdkVersion < 17` and the call is not guarded by an API 17+
//! version check (`SDK_INT >= 17`, early exit, `@RequiresApi(17)`, `@TargetApi(17)` via
//! `api::effective_min_at`). Stays silent when an unmodelled version guard is present or the
//! module's `minSdkVersion` is unknown.

use super::api::effective_min_at;
use super::foreground_service_permission::{mains, CLI};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static ADD_JAVASCRIPT_INTERFACE: RuleMeta = RuleMeta {
    id: "AddJavascriptInterface",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ADD_JAVASCRIPT_INTERFACE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const WEB_VIEW: &str = "android.webkit.WebView";
const MSG: &str = "`WebView.addJavascriptInterface` should not be called with minSdkVersion < 17 for security reasons: JavaScript can use reflection to manipulate application";

const ADD_JS_CALL: u16 = 1;

#[derive(Default)]
pub struct Check;

fn extends_web_view(cx: &mut Typed, owner: &str) -> bool {
    owner == WEB_VIEW || cx.sem.lin(owner).items.iter().any(|t| ty::fq_of(t) == Some(WEB_VIEW))
}

fn min_of(p: &Project, main: u32) -> Option<u32> {
    if main == CLI {
        return Some(if p.min_sdk_known { p.min_sdk } else { 1 });
    }
    p.module_info
        .get(main as usize)
        .and_then(|mi| mi.min_sdk)
        .or_else(|| p.min_sdk_known.then_some(p.min_sdk))
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        if f.text_str(callee_node).trim_matches('`') != "addJavascriptInterface" {
            return;
        }
        let Some(arg_list) = tree.child(call, K::ValueArgumentList) else { return };
        let arg_count = tree.children(arg_list).filter(|&c| tree.k(c) == K::ValueArgument).count();
        if arg_count != 2 {
            return;
        }
        let matches = cx.for_all_callees(call, |cx, callee| {
            if callee.sig.params.len() != 2 {
                return Some(false);
            }
            let p0 = ty::fq_of(&callee.sig.params[0].ty);
            let p1 = ty::fq_of(&callee.sig.params[1].ty);
            let params_ok = matches!(p0, Some("java.lang.Object") | Some("kotlin.Any"))
                && matches!(p1, Some("java.lang.String") | Some("kotlin.String"));
            Some(params_ok && extends_web_view(cx, &callee.sig.owner))
        });
        if matches != Some(true) {
            return;
        }
        // Check code-level version guards (SDK_INT >= 17, @RequiresApi, @TargetApi, early exits).
        let Some(eff) = effective_min_at(f, call, 1) else { return };
        if eff >= 17 {
            return;
        }
        out.fact(ADD_JS_CALL, call, f.span(callee_node).0, b"", b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&ADD_JAVASCRIPT_INTERFACE) {
            return;
        }
        let gradle = !p.modules.is_empty();
        for fact in p.own(ADD_JS_CALL) {
            if gradle && p.in_test_sources(fact.file) {
                continue;
            }
            if min_of(p, mains(p, fact.file)[0]).is_some_and(|m| m < 17) {
                out.report(&ADD_JAVASCRIPT_INTERFACE, fact, MSG);
            }
        }
    }
}
