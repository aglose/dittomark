//! lint's `ClickableViewAccessibilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ClickableViewAccessibilityDetector.java`.
//! Issues:
//! - ClickableViewAccessibility: Accessibility in Custom Views (kotlin-semantic)
//!
//! Checks custom `android.view.View` subclasses (`onTouchEvent` / `performClick`),
//! `android.view.View.OnTouchListener` implementations (classes, anonymous objects, SAM lambdas),
//! and `View.setOnTouchListener(...)` calls on concrete non-abstract `View` subclasses that do
//! not directly override `performClick()`.

use super::types::Typed;
use crate::classpath::class_flags;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::{ty, SigKind};

pub const IMPLEMENTED: bool = true;

pub static CLICKABLE_VIEW_ACCESSIBILITY: RuleMeta = RuleMeta {
    id: "ClickableViewAccessibility",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CLICKABLE_VIEW_ACCESSIBILITY];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const VIEW: &str = "android.view.View";
const MOTION_EVENT: &str = "android.view.MotionEvent";
const ON_TOUCH_LISTENER: &str = "android.view.View.OnTouchListener";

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

fn direct_body_funs(f: &KtFile, container: u32) -> Vec<u32> {
    let Some(body) = f.tree.child(container, K::ClassBody) else {
        return Vec::new();
    };
    f.tree.children(body).filter(|&c| f.tree.k(c) == K::Fun).collect()
}

fn fun_param_fqs(cx: &mut Typed, fun: u32) -> Option<Vec<String>> {
    let tree = cx.f.tree;
    let Some(plist) = tree.child(fun, K::ValueParameterList) else {
        return Some(Vec::new());
    };
    let mut out = Vec::new();
    for p in tree.children(plist).filter(|&c| tree.k(c) == K::ValueParameter) {
        let ty_ref = tree.child(p, K::TypeReference)?;
        let t = cx.sem.type_of_ref(ty_ref);
        let fq = ty::fq_of(&t)?;
        out.push(fq.to_string());
    }
    Some(out)
}

fn has_zero_arg_perform_click_call(f: &KtFile, root: u32) -> bool {
    let tree = f.tree;
    for n in tree.descendants(root) {
        if tree.k(n) != K::Call {
            continue;
        }
        let Some(callee) = tree.first_child(n).filter(|&c| tree.k(c) == K::NameRef) else {
            continue;
        };
        if f.text_str(callee).trim_matches('`') != "performClick" {
            continue;
        }
        let arg_count = tree
            .child(n, K::ValueArgumentList)
            .map_or(0, |l| tree.children(l).filter(|&c| tree.k(c) == K::ValueArgument).count());
        let has_lambda = tree.children(n).any(|c| matches!(tree.k(c), K::Lambda | K::LambdaArgument));
        if arg_count == 0 && !has_lambda {
            return true;
        }
    }
    false
}

fn calls_super_perform_click(f: &KtFile, fun: u32) -> bool {
    let tree = f.tree;
    for n in tree.descendants(fun) {
        if !matches!(tree.k(n), K::DotQualified | K::SafeQualified) {
            continue;
        }
        let Some(first) = tree.first_child(n) else { continue };
        let Some(last) = tree.last_child(n) else { continue };
        if tree.k(first) != K::Super || tree.k(last) != K::Call {
            continue;
        }
        let Some(callee) = tree.first_child(last).filter(|&c| tree.k(c) == K::NameRef) else {
            continue;
        };
        if f.text_str(callee).trim_matches('`') == "performClick" {
            return true;
        }
    }
    false
}

fn class_declares_perform_click(cx: &mut Typed, fq: &str) -> Option<bool> {
    if let Some(id) = cx.sem.w.classifier(fq) {
        let fs = &cx.sem.w.files[id.0 as usize];
        let has = fs
            .decls
            .iter()
            .any(|d| d.parent == id.1 && d.kind == DeclKind::Fun && d.name.as_ref() == "performClick" && d.params.is_empty());
        return Some(has);
    }
    if let Some(cls) = cx.sem.w.cp.class(fq) {
        let has = cls
            .members
            .iter()
            .any(|m| m.name.as_ref() == "performClick" && m.params.is_empty());
        return Some(has);
    }
    None
}

fn class_is_abstract(cx: &Typed, fq: &str) -> Option<bool> {
    if let Some(id) = cx.sem.w.classifier(fq) {
        let d = cx.sem.w.decl(id);
        return Some(d.kind == DeclKind::Interface || d.flags & flag::ABSTRACT != 0);
    }
    if let Some(cls) = cx.sem.w.cp.class(fq) {
        return Some(cls.flags & class_flags::ABSTRACT != 0);
    }
    None
}

fn runtime_receiver_certain(cx: &mut Typed, recv_expr: Option<u32>, fq: &str) -> bool {
    if let Some(r) = recv_expr {
        if cx.f.tree.k(r) == K::Call
            && cx.for_all_callees(r, |_, c| Some(c.sig.kind == SigKind::Ctor && &*c.sig.owner == fq)) == Some(true)
        {
            return true;
        }
    }
    if let Some(id) = cx.sem.w.classifier(fq) {
        let d = cx.sem.w.decl(id);
        return matches!(d.kind, DeclKind::Object | DeclKind::Companion | DeclKind::EnumClass)
            || (d.kind == DeclKind::Class && d.flags & (flag::OPEN | flag::ABSTRACT | flag::SEALED) == 0);
    }
    if let Some(cls) = cx.sem.w.cp.class(fq) {
        return cls.flags & class_flags::FINAL != 0;
    }
    false
}

fn describe_method(method: &str, class_simple: Option<&str>) -> String {
    match class_simple {
        Some(c) => format!("`{c}#{method}`"),
        None => format!("`{method}`"),
    }
}

fn check_custom_view(cx: &mut Typed, cls: u32, simple: Option<&str>, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let funs = direct_body_funs(f, cls);
    let mut on_touch_event = None;
    let mut perform_click = None;
    for fun in funs {
        let Some(name_node) = tree.child(fun, K::Name) else { continue };
        match f.text_str(name_node).trim_matches('`') {
            "onTouchEvent" if on_touch_event.is_none() => {
                if let Some(params) = fun_param_fqs(cx, fun) {
                    if params.len() == 1 && params[0] == MOTION_EVENT {
                        on_touch_event = Some((fun, name_node));
                    }
                }
            }
            "performClick" if perform_click.is_none() => {
                if let Some(params) = fun_param_fqs(cx, fun) {
                    if params.is_empty() {
                        perform_click = Some((fun, name_node));
                    }
                }
            }
            _ => {}
        }
    }
    if let Some((ote, ote_name)) = on_touch_event {
        match perform_click {
            None => {
                let cls_desc = simple.map(|s| format!("`{s}`")).unwrap_or_else(|| "anonymous class".into());
                out.report(
                    &CLICKABLE_VIEW_ACCESSIBILITY,
                    ote,
                    f.span(ote_name).0,
                    format!("Custom view {cls_desc} overrides `onTouchEvent` but not `performClick`"),
                );
            }
            Some(_) => {
                if !has_zero_arg_perform_click_call(f, ote) {
                    let m1 = describe_method("onTouchEvent", simple);
                    let m2 = describe_method("performClick", simple);
                    out.report(
                        &CLICKABLE_VIEW_ACCESSIBILITY,
                        ote,
                        f.span(ote_name).0,
                        format!("{m1} should call {m2} when a click is detected"),
                    );
                }
            }
        }
    }
    if let Some((pc, pc_name)) = perform_click {
        if !calls_super_perform_click(f, pc) {
            let m = describe_method("performClick", simple);
            out.report(
                &CLICKABLE_VIEW_ACCESSIBILITY,
                pc,
                f.span(pc_name).0,
                format!("{m} should call `super#performClick`"),
            );
        }
    }
}

fn check_on_touch_listener(cx: &mut Typed, cls: u32, simple: Option<&str>, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    for fun in direct_body_funs(f, cls) {
        let Some(name_node) = tree.child(fun, K::Name) else { continue };
        if f.text_str(name_node).trim_matches('`') != "onTouch" {
            continue;
        }
        let Some(params) = fun_param_fqs(cx, fun) else { continue };
        if params.len() == 2 && params[0] == VIEW && params[1] == MOTION_EVENT {
            if !has_zero_arg_perform_click_call(f, fun) {
                let m = describe_method("onTouch", simple);
                out.report(
                    &CLICKABLE_VIEW_ACCESSIBILITY,
                    fun,
                    f.span(name_node).0,
                    format!("{m} should call `View#performClick` when a click is detected"),
                );
            }
            break;
        }
    }
}

fn extract_lambda_arg(f: &KtFile, call: u32) -> Option<u32> {
    let tree = f.tree;
    if let Some(la) = tree.children(call).find(|&c| tree.k(c) == K::LambdaArgument) {
        return tree.descendants(la).find(|&d| tree.k(d) == K::Lambda);
    }
    let arg_list = tree.child(call, K::ValueArgumentList)?;
    let arg = tree
        .children(arg_list)
        .filter(|&c| tree.k(c) == K::ValueArgument)
        .filter_map(|a| tree.children(a).filter(|&c| tree.k(c) != K::ValueArgumentName).last())
        .next()?;
    if tree.k(arg) == K::Lambda {
        return Some(arg);
    }
    None
}

fn enclosing_class_fq(cx: &Typed, mut node: u32) -> Option<String> {
    let tree = cx.f.tree;
    while let Some(p) = tree.parent_of(node) {
        if matches!(tree.k(p), K::Class | K::ObjectDeclaration) {
            return cx.sem.fs.decls.iter().find(|d| d.node == p).map(|d| d.fq.to_string());
        }
        node = p;
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::ObjectLiteral, K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        match tree.k(node) {
            K::Class | K::ObjectDeclaration => {
                // Anonymous `object : ...` is handled via `K::ObjectLiteral`.
                if tree.k(node) == K::ObjectDeclaration && tree.parent_of(node).is_some_and(|p| tree.k(p) == K::ObjectLiteral) {
                    return;
                }
                if f.has_modifier(node, Soft::Abstract) {
                    return;
                }
                let Some(fq) = cx.sem.fs.decls.iter().find(|d| d.node == node).map(|d| d.fq.to_string()) else {
                    return;
                };
                let simple = tree.child(node, K::Name).map(|n| f.text_str(n).trim_matches('`').to_string());
                let lin = cx.sem.lin(&fq);
                let is_view = fq != VIEW && lin.items.iter().any(|t| ty::fq_of(t) == Some(VIEW));
                let is_listener = fq != ON_TOUCH_LISTENER && lin.items.iter().any(|t| ty::fq_of(t) == Some(ON_TOUCH_LISTENER));
                if is_view {
                    check_custom_view(cx, node, simple.as_deref(), out);
                } else if is_listener {
                    check_on_touch_listener(cx, node, simple.as_deref(), out);
                }
            }
            K::ObjectLiteral => {
                let obj = tree.child(node, K::ObjectDeclaration).unwrap_or(node);
                let mut is_view = false;
                let mut is_listener = false;
                if let Some(list) = tree.child(obj, K::SuperTypeList) {
                    for entry in tree.children(list) {
                        if let Some(ty_ref) = tree.child(entry, K::TypeReference) {
                            let t = cx.sem.type_of_ref(ty_ref);
                            if let Some(sfq) = ty::fq_of(&t) {
                                let sfq = sfq.to_string();
                                let lin = cx.sem.lin(&sfq);
                                if sfq == VIEW || lin.items.iter().any(|x| ty::fq_of(x) == Some(VIEW)) {
                                    is_view = true;
                                }
                                if sfq == ON_TOUCH_LISTENER || lin.items.iter().any(|x| ty::fq_of(x) == Some(ON_TOUCH_LISTENER)) {
                                    is_listener = true;
                                }
                            }
                        }
                    }
                }
                if is_view {
                    check_custom_view(cx, obj, None, out);
                } else if is_listener {
                    check_on_touch_listener(cx, obj, None, out);
                }
            }
            K::Call => {
                let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else {
                    return;
                };
                let name = f.text_str(callee_node).trim_matches('`');
                if name == "OnTouchListener" {
                    // SAM constructor `View.OnTouchListener { v, e -> ... }`
                    if let Some(lam) = extract_lambda_arg(f, node) {
                        let is_sam = cx.for_all_callees(node, |_, c| Some(&*c.sig.owner == ON_TOUCH_LISTENER)) == Some(true)
                            || ty::fq_of(&cx.sem.type_of(node)) == Some(ON_TOUCH_LISTENER);
                        if is_sam && !has_zero_arg_perform_click_call(f, lam) {
                            out.report(
                                &CLICKABLE_VIEW_ACCESSIBILITY,
                                lam,
                                f.span(lam).0,
                                "`onTouch` lambda should call `View#performClick` when a click is detected",
                            );
                        }
                    }
                    return;
                }
                if name != "setOnTouchListener" {
                    return;
                }
                let matches = cx.for_all_callees(node, |cx, callee| {
                    let owner = &*callee.sig.owner;
                    let in_view = owner == VIEW || cx.sem.lin(owner).items.iter().any(|t| ty::fq_of(t) == Some(VIEW));
                    let param_ok = callee.sig.params.len() == 1 && ty::fq_of(&callee.sig.params[0].ty) == Some(ON_TOUCH_LISTENER);
                    Some(in_view && param_ok)
                });
                if matches != Some(true) {
                    return;
                }
                // 1. Check SAM lambda passed directly to setOnTouchListener { v, e -> ... }.
                if let Some(lam) = extract_lambda_arg(f, node) {
                    if !has_zero_arg_perform_click_call(f, lam) {
                        out.report(
                            &CLICKABLE_VIEW_ACCESSIBILITY,
                            lam,
                            f.span(lam).0,
                            "`onTouch` lambda should call `View#performClick` when a click is detected",
                        );
                    }
                }
                // 2. Check receiver custom View overrides performClick().
                let recv_expr = tree.parent_of(node).and_then(|p| {
                    if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node) {
                        tree.first_child(p)
                    } else {
                        None
                    }
                });
                let recv_fq = match recv_expr {
                    Some(r) => ty::fq_of(&cx.sem.type_of(r)).map(str::to_string),
                    None => enclosing_class_fq(cx, node),
                };
                let Some(fq) = recv_fq else { return };
                if fq == VIEW {
                    return;
                }
                if class_is_abstract(cx, &fq) != Some(false) {
                    return;
                }
                if !runtime_receiver_certain(cx, recv_expr, &fq) {
                    return;
                }
                if class_declares_perform_click(cx, &fq) == Some(false) {
                    let simple = fq.rsplit('.').next().unwrap_or(&fq);
                    out.report(
                        &CLICKABLE_VIEW_ACCESSIBILITY,
                        node,
                        call_location_offset(f, node),
                        format!("Custom view ``{simple}`` has `setOnTouchListener` called on it but does not override `performClick`"),
                    );
                }
            }
            _ => {}
        }
    }
}
