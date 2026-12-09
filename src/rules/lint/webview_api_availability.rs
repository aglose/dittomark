//! lint's `WebViewApiAvailabilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WebViewApiAvailabilityDetector.kt`.
//! Issues:
//! - WebViewApiAvailability: WebView API Availability (kotlin-semantic)
//!
//! Reports calls (and Kotlin synthetic Java property getter accesses) to methods declared on
//! `android.webkit.WebView` whose `ApiDb` minimum API level is in `22..=28` (excluding 14
//! blocked methods) when guarded by an enclosing `SDK_INT` version check conditional (`if` /
//! `when` / `&&` / `||`).

use super::api::jvm_type_desc;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;
use crate::sem::{SParam, SigKind};

pub const IMPLEMENTED: bool = true;

pub static WEBVIEW_API_AVAILABILITY: RuleMeta = RuleMeta {
    id: "WebViewApiAvailability",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEBVIEW_API_AVAILABILITY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const WEBVIEW_FQ: &str = "android.webkit.WebView";

/// Exact `BLOCKED_METHODS` set from `WebViewApiAvailabilityDetector.kt`.
const BLOCKED_METHODS: &[&str] = &[
    "getAccessibilityClassName",
    "onProvideVirtualStructure",
    "autofill",
    "getRendererPriorityWaivedWhenNotVisible",
    "getRendererRequestedPriority",
    "onProvideAutofillVirtualStructure",
    "setRendererPriorityPolicy",
    "getTextClassifier",
    "setTextClassifier",
    "getWebViewClassLoader",
    "disableWebView",
    "setDataDirectorySuffix",
    "getWebViewLooper",
    "isVisibleToUserForAutofill",
];

#[derive(Default)]
pub struct Check;

fn jvm_param_desc(params: &[SParam]) -> Option<String> {
    let mut s = String::from("(");
    for p in params {
        s.push_str(&jvm_type_desc(&p.ty)?);
    }
    s.push(')');
    Some(s)
}

fn call_location_offset(f: &KtFile, node: u32) -> u32 {
    let tree = f.tree;
    let mut at = node;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

fn parse_version_code(name: &str) -> Option<u32> {
    match name {
        "BASE" => Some(1),
        "BASE_1_1" => Some(2),
        "CUPCAKE" => Some(3),
        "DONUT" => Some(4),
        "ECLAIR" => Some(5),
        "ECLAIR_0_1" => Some(6),
        "ECLAIR_MR1" => Some(7),
        "FROYO" => Some(8),
        "GINGERBREAD" => Some(9),
        "GINGERBREAD_MR1" => Some(10),
        "HONEYCOMB" => Some(11),
        "HONEYCOMB_MR1" => Some(12),
        "HONEYCOMB_MR2" => Some(13),
        "ICE_CREAM_SANDWICH" => Some(14),
        "ICE_CREAM_SANDWICH_MR1" => Some(15),
        "JELLY_BEAN" => Some(16),
        "JELLY_BEAN_MR1" => Some(17),
        "JELLY_BEAN_MR2" => Some(18),
        "KITKAT" => Some(19),
        "KITKAT_WATCH" => Some(20),
        "LOLLIPOP" => Some(21),
        "LOLLIPOP_MR1" => Some(22),
        "M" => Some(23),
        "N" => Some(24),
        "N_MR1" => Some(25),
        "O" => Some(26),
        "O_MR1" => Some(27),
        "P" => Some(28),
        "Q" => Some(29),
        "R" => Some(30),
        "S" => Some(31),
        "S_V2" => Some(32),
        "TIRAMISU" => Some(33),
        "UPSIDE_DOWN_CAKE" => Some(34),
        "VANILLA_ICE_CREAM" => Some(35),
        "BAKLAVA" => Some(36),
        _ => None,
    }
}

fn is_sdk_int_expr(f: &KtFile, expr: u32) -> bool {
    let e = deparenthesize(f, expr);
    let txt = f.text_str(e).trim();
    matches!(
        txt,
        "SDK_INT"
            | "VERSION.SDK_INT"
            | "Build.VERSION.SDK_INT"
            | "android.os.Build.VERSION.SDK_INT"
    )
}

fn eval_api_int(f: &KtFile, expr: u32) -> Option<u32> {
    let e = deparenthesize(f, expr);
    let txt = f.text_str(e).trim();
    if let Ok(n) = txt.replace('_', "").parse::<u32>() {
        return Some(n);
    }
    let last = txt.rsplit('.').next()?;
    parse_version_code(last)
}

/// Evaluate the inclusive minimum SDK guaranteed when `cond` evaluates to `truth`.
fn cond_min_sdk(f: &KtFile, cond: u32, truth: bool, depth: u32) -> Option<u32> {
    if depth > 12 {
        return None;
    }
    let tree = f.tree;
    let e = deparenthesize(f, cond);
    match tree.k(e) {
        K::Prefix if f.op_kind(e) == T::Excl => {
            let inner = tree.last_child(e)?;
            cond_min_sdk(f, inner, !truth, depth + 1)
        }
        K::Binary => {
            let op = f.op_kind(e);
            let (Some(lhs), Some(rhs)) = (tree.first_child(e), tree.last_child(e)) else {
                return None;
            };
            match op {
                T::AndAnd => {
                    if truth {
                        let a = cond_min_sdk(f, lhs, true, depth + 1);
                        let b = cond_min_sdk(f, rhs, true, depth + 1);
                        match (a, b) {
                            (Some(x), Some(y)) => Some(x.max(y)),
                            (Some(x), None) | (None, Some(x)) => Some(x),
                            (None, None) => None,
                        }
                    } else {
                        let a = cond_min_sdk(f, lhs, false, depth + 1)?;
                        let b = cond_min_sdk(f, rhs, false, depth + 1)?;
                        Some(a.min(b))
                    }
                }
                T::OrOr => {
                    if truth {
                        let a = cond_min_sdk(f, lhs, true, depth + 1)?;
                        let b = cond_min_sdk(f, rhs, true, depth + 1)?;
                        Some(a.min(b))
                    } else {
                        let a = cond_min_sdk(f, lhs, false, depth + 1);
                        let b = cond_min_sdk(f, rhs, false, depth + 1);
                        match (a, b) {
                            (Some(x), Some(y)) => Some(x.max(y)),
                            (Some(x), None) | (None, Some(x)) => Some(x),
                            (None, None) => None,
                        }
                    }
                }
                T::GtEq | T::Gt | T::LtEq | T::Lt | T::EqEq => {
                    if is_sdk_int_expr(f, lhs) {
                        let v = eval_api_int(f, rhs)?;
                        cmp_min_sdk(op, v, truth)
                    } else if is_sdk_int_expr(f, rhs) {
                        let v = eval_api_int(f, lhs)?;
                        let flipped = match op {
                            T::GtEq => T::LtEq,
                            T::Gt => T::Lt,
                            T::LtEq => T::GtEq,
                            T::Lt => T::Gt,
                            T::EqEq => T::EqEq,
                            _ => return None,
                        };
                        cmp_min_sdk(flipped, v, truth)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn cmp_min_sdk(op: T, v: u32, truth: bool) -> Option<u32> {
    match (op, truth) {
        (T::GtEq, true) | (T::Lt, false) => Some(v),
        (T::Gt, true) | (T::LtEq, false) => v.checked_add(1),
        (T::EqEq, true) => Some(v),
        _ => None,
    }
}

/// Checks `VersionChecks.isWithinVersionCheckConditional(client, evaluator, node, api, false)`.
///
/// Matches lint's exact conditional-only behavior: walks enclosing `if` / `when` / `&&` / `||`
/// expressions up to the enclosing function/property (crossing anonymous object literals),
/// ignoring `@RequiresApi`/`@TargetApi`, early-return guards, and `minSdk`.
fn is_within_version_check_conditional(f: &KtFile, node: u32, required_api: u32) -> bool {
    let tree = f.tree;
    let mut best_min: Option<u32> = None;
    let mut child = node;
    let mut cur = tree.parent_of(child);
    while let Some(p) = cur {
        match tree.k(p) {
            K::File => break,
            K::Fun => {
                // Continue past methods inside anonymous object literals.
                let gp = tree.parent_of(p);
                let in_anon = gp.is_some_and(|g| {
                    tree.k(g) == K::ObjectLiteral
                        || (tree.k(g) == K::ClassBody && tree.parent_of(g).is_some_and(|gg| tree.k(gg) == K::ObjectLiteral))
                });
                if !in_anon {
                    break;
                }
            }
            K::Property => {
                // Local `val`/`var` inside a block is not a `UField`; only stop at top-level or
                // non-anonymous class properties.
                let gp = tree.parent_of(p);
                let is_non_anon_field = gp.is_some_and(|g| {
                    tree.k(g) == K::File
                        || (tree.k(g) == K::ClassBody
                            && !tree.parent_of(g).is_some_and(|gg| tree.k(gg) == K::ObjectLiteral))
                });
                if is_non_anon_field {
                    break;
                }
            }
            K::If => {
                if let Some(cond_node) = tree.child(p, K::Condition) {
                    if let Some(cond_expr) = tree.first_child(cond_node) {
                        let truth = if tree.child(p, K::Then) == Some(child) {
                            Some(true)
                        } else if tree.child(p, K::Else) == Some(child) {
                            Some(false)
                        } else {
                            None
                        };
                        if let Some(t) = truth {
                            if let Some(m) = cond_min_sdk(f, cond_expr, t, 0) {
                                best_min = Some(best_min.map_or(m, |cur_m| cur_m.max(m)));
                            }
                        }
                    }
                }
            }
            K::Binary => {
                let op = f.op_kind(p);
                if matches!(op, T::AndAnd | T::OrOr) && tree.last_child(p) == Some(child) {
                    if let Some(lhs) = tree.first_child(p) {
                        if let Some(m) = cond_min_sdk(f, lhs, op == T::AndAnd, 0) {
                            best_min = Some(best_min.map_or(m, |cur_m| cur_m.max(m)));
                        }
                    }
                }
            }
            K::WhenEntry => {
                // Only when inside the body (last child), not inside a condition expression.
                if tree.last_child(p) == Some(child) {
                    if let Some(when_node) = tree.parent_of(p).filter(|&w| tree.k(w) == K::When) {
                        let subject = tree
                            .children(when_node)
                            .find(|&c| !matches!(tree.k(c), K::WhenEntry));
                        if let Some(subj) = subject {
                            if is_sdk_int_expr(f, subj) {
                                // `when (Build.VERSION.SDK_INT) { in 23..30 -> ... }`
                                let mut entry_min: Option<u32> = None;
                                let mut all_conds = true;
                                let mut has_cond = false;
                                for c in tree.children(p) {
                                    if c == child {
                                        break;
                                    }
                                    if matches!(tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange) {
                                        has_cond = true;
                                        if let Some(cm) = when_subject_cond_min(f, c) {
                                            entry_min = Some(entry_min.map_or(cm, |x| x.min(cm)));
                                        } else {
                                            all_conds = false;
                                        }
                                    }
                                }
                                if has_cond && all_conds {
                                    if let Some(m) = entry_min {
                                        best_min = Some(best_min.map_or(m, |cur_m| cur_m.max(m)));
                                    }
                                }
                            }
                        } else {
                            // Subjectless `when { Build.VERSION.SDK_INT >= 26 -> ... }`
                            let mut entry_min: Option<u32> = None;
                            let mut all_conds = true;
                            let mut has_cond = false;
                            for c in tree.children(p) {
                                if c == child {
                                    break;
                                }
                                if tree.k(c) == K::WhenConditionExpr {
                                    has_cond = true;
                                    if let Some(ce) = tree.first_child(c) {
                                        if let Some(cm) = cond_min_sdk(f, ce, true, 0) {
                                            entry_min = Some(entry_min.map_or(cm, |x| x.min(cm)));
                                        } else {
                                            all_conds = false;
                                        }
                                    }
                                }
                            }
                            if has_cond && all_conds {
                                if let Some(m) = entry_min {
                                    best_min = Some(best_min.map_or(m, |cur_m| cur_m.max(m)));
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        child = p;
        cur = tree.parent_of(p);
    }
    best_min.is_some_and(|m| m >= required_api)
}

fn when_subject_cond_min(f: &KtFile, when_cond: u32) -> Option<u32> {
    let inner = f.tree.first_child(when_cond)?;
    if let Some(v) = eval_api_int(f, inner) {
        return Some(v);
    }
    let txt = f.text_str(when_cond).trim();
    if let Some(rest) = txt.strip_prefix("in ") {
        let rest = rest.trim();
        let lo = rest.split("..").next()?.trim();
        if let Ok(n) = lo.replace('_', "").parse::<u32>() {
            return Some(n);
        }
        return parse_version_code(lo.rsplit('.').next()?);
    }
    None
}

fn check_webview_method(cx: &mut Typed, node: u32, method_name: &str, desc: &str, out: &mut Sink) {
    if BLOCKED_METHODS.contains(&method_name) {
        return;
    }
    let Some(api) = cx.api() else { return };
    let Some(info) = api.method(WEBVIEW_FQ, method_name, desc) else { return };
    let since = info.since.major();
    if since <= 21 || since > 28 {
        return;
    }
    if !is_within_version_check_conditional(cx.f, node, u32::from(since)) {
        return;
    }
    let off = call_location_offset(cx.f, node);
    out.report(
        &WEBVIEW_API_AVAILABILITY,
        node,
        off,
        format!("Consider using `WebViewCompat.{method_name}` instead which will support more devices."),
    );
}

fn synth_getter_name(prop: &str) -> String {
    let mut chars = prop.chars();
    let Some(first) = chars.next() else { return String::new() };
    let mut s = String::with_capacity(3 + prop.len());
    s.push_str("get");
    for c in first.to_uppercase() {
        s.push(c);
    }
    s.push_str(chars.as_str());
    s
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::DotQualified, K::SafeQualified]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::Call => {
                let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else {
                    return;
                };
                let name = f.text_str(callee_node).trim_matches('`');
                if BLOCKED_METHODS.contains(&name) {
                    return;
                }
                let resolved = cx.for_all_callees(node, |_, callee| {
                    if callee.sig.kind != SigKind::Fun || !callee.sig.member {
                        return Some(None);
                    }
                    if callee.sig.owner.as_ref() != WEBVIEW_FQ {
                        return Some(None);
                    }
                    let desc = jvm_param_desc(&callee.sig.params)?;
                    Some(Some((callee.sig.name.to_string(), desc)))
                });
                let Some(Some((method_name, desc))) = resolved else { return };
                check_webview_method(cx, node, &method_name, &desc, out);
            }
            K::DotQualified | K::SafeQualified => {
                // Handle Kotlin synthetic Java getter accesses like `webView.webViewClient`,
                // which UAST lowers to a `UCallExpression` calling `WebView.getWebViewClient()`.
                let (Some(recv), Some(sel)) = (tree.first_child(node), tree.last_child(node)) else {
                    return;
                };
                if tree.k(sel) != K::NameRef {
                    return;
                }
                // Skip assignment LHS (`webView.webViewClient = ...` is a setter, not getter).
                if let Some(p) = tree.parent_of(node) {
                    if tree.k(p) == K::Binary && f.op_kind(p) == T::Eq && tree.first_child(p) == Some(node) {
                        return;
                    }
                }
                let recv_ty = cx.sem.type_of(recv);
                let Some(recv_fq) = ty::fq_of(&recv_ty) else { return };
                if recv_fq != WEBVIEW_FQ && !cx.sem.lin(recv_fq).items.iter().any(|t| ty::fq_of(t) == Some(WEBVIEW_FQ)) {
                    return;
                }
                let prop = f.text_str(sel).trim_matches('`');
                if prop.is_empty() {
                    return;
                }
                let getter = synth_getter_name(prop);
                if BLOCKED_METHODS.contains(&getter.as_str()) {
                    return;
                }
                // Verify `android.webkit.WebView` actually declares this zero-arg getter.
                let wv = cx.sem.self_type(WEBVIEW_FQ);
                let (mems, _) = cx.sem.members(&wv, &getter);
                let has_getter = mems.iter().any(|m| {
                    m.sig.kind == SigKind::Fun
                        && m.sig.member
                        && m.sig.owner.as_ref() == WEBVIEW_FQ
                        && m.sig.params.is_empty()
                });
                if !has_getter {
                    return;
                }
                check_webview_method(cx, node, &getter, "()", out);
            }
            _ => {}
        }
    }
}
