//! lint's `AccessibilityViewScrollActionsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AccessibilityViewScrollActionsDetector.kt`.
//! Issues:
//! - AccessibilityScrollActions: Incomplete Scroll Action support (kotlin-semantic)
//!
//! Reports custom `android.view.View` subclasses (excluding `android.widget.ScrollView` subclasses)
//! that override `onInitializeAccessibilityNodeInfo(AccessibilityNodeInfo)` and:
//! - do not let the `AccessibilityNodeInfo` parameter escape,
//! - call `addAction` with `ACTION_SCROLL_FORWARD` / `ACTION_SCROLL_BACKWARD` (or `4096` / `8192`),
//! - do not call `addAction` with `ACTION_SCROLL_{LEFT,RIGHT,UP,DOWN}`, and
//! - either call `setCollectionInfo(...)` (with a non-constant/non-null expression),
//!   call `setClassName(...)` with a `"ScrollView"` string / `ScrollView::class` reference, or
//!   override `getAccessibilityClassName(): CharSequence` returning a single `"ScrollView"` expression.

use super::types::Typed;
use super::unsafe_filename::eval_string_const;
use super::unsafe_implicit_intent::eval_int_const;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::{Qual, Val};
use crate::sem::{ty, Local};

pub const IMPLEMENTED: bool = true;

pub static ACCESSIBILITY_SCROLL_ACTIONS: RuleMeta = RuleMeta {
    id: "AccessibilityScrollActions",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ACCESSIBILITY_SCROLL_ACTIONS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "Views that behave like `ScrollView` and support `ACTION_SCROLL_{FORWARD,BACKWARD}` should also support `ACTION_SCROLL_{LEFT,RIGHT}` and/or `ACTION_SCROLL_{UP,DOWN}`";

const VIEW: &str = "android.view.View";
const SCROLL_VIEW: &str = "android.widget.ScrollView";
const ACCESSIBILITY_NODE_INFO: &str = "android.view.accessibility.AccessibilityNodeInfo";
const CHAR_SEQUENCE: &str = "java.lang.CharSequence";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::ObjectLiteral]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let obj = match tree.k(node) {
            K::Class => {
                if psi::is_interface(f, node) {
                    return;
                }
                node
            }
            K::ObjectDeclaration => {
                if tree.parent_of(node).is_some_and(|p| tree.k(p) == K::ObjectLiteral) {
                    return;
                }
                node
            }
            K::ObjectLiteral => tree.child(node, K::ObjectDeclaration).unwrap_or(node),
            _ => return,
        };

        if !inherits_non_scroll_view(cx, obj, tree.k(node) == K::ObjectLiteral) {
            return;
        }

        let Some(init_fun) = find_initialize_method(cx, obj) else {
            return;
        };
        let Some(param0) = psi::value_params(f, init_fun).next() else {
            return;
        };
        let Some(body) = psi::body_expression(f, init_fun) else {
            return;
        };

        let mut dfa = Dfa {
            tracked_vars: vec![param0],
            tracked_it_lambdas: Vec::new(),
            tracked_exprs: std::collections::HashSet::new(),
            escaped: false,
            adds_forward_backward: false,
            adds_up_down_left_right: false,
            sets_collection_info: false,
            sets_class_name_to_scroll_view: false,
        };
        dfa.scan_scope(cx, body, false);

        if dfa.escaped || !dfa.adds_forward_backward || dfa.adds_up_down_left_right {
            return;
        }
        if dfa.sets_collection_info
            || dfa.sets_class_name_to_scroll_view
            || overrides_accessibility_class_name_as_scroll_view(cx, obj)
        {
            out.report(&ACCESSIBILITY_SCROLL_ACTIONS, init_fun, psi::psi_start(f, init_fun), MSG);
        }
    }
}

fn inherits_non_scroll_view(cx: &mut Typed, obj: u32, is_object_literal: bool) -> bool {
    if !is_object_literal {
        if let Some(fq) = cx.sem.class_fq_of_node(obj) {
            if fq == VIEW || fq == SCROLL_VIEW {
                return false;
            }
            let lin = cx.sem.lin(&fq);
            let is_view = lin.items.iter().any(|t| ty::fq_of(t) == Some(VIEW));
            let is_scroll = lin.items.iter().any(|t| ty::fq_of(t) == Some(SCROLL_VIEW));
            return is_view && !is_scroll;
        }
    }
    let (supers, complete) = cx.sem.node_supers(obj);
    if !complete {
        return false;
    }
    let mut is_view = false;
    let mut is_scroll = false;
    for sup in supers {
        let Some(sfq) = ty::fq_of(&sup).map(str::to_string) else { continue };
        if sfq == VIEW {
            is_view = true;
        }
        if sfq == SCROLL_VIEW {
            is_scroll = true;
        }
        let lin = cx.sem.lin(&sfq);
        if lin.items.iter().any(|t| ty::fq_of(t) == Some(VIEW)) {
            is_view = true;
        }
        if lin.items.iter().any(|t| ty::fq_of(t) == Some(SCROLL_VIEW)) {
            is_scroll = true;
        }
    }
    is_view && !is_scroll
}

fn direct_body_funs(f: &KtFile, container: u32) -> Vec<u32> {
    let Some(body) = f.tree.child(container, K::ClassBody) else {
        return Vec::new();
    };
    f.tree.children(body).filter(|&c| f.tree.k(c) == K::Fun).collect()
}

fn find_initialize_method(cx: &mut Typed, container: u32) -> Option<u32> {
    let f = cx.f;
    let tree = f.tree;
    let mut found: Option<u32> = None;
    for fun in direct_body_funs(f, container) {
        let Some(name_node) = tree.child(fun, K::Name) else { continue };
        if f.text_str(name_node).trim_matches('`') != "onInitializeAccessibilityNodeInfo" {
            continue;
        }
        if !f.has_modifier(fun, Soft::Override) {
            continue;
        }
        if let Some(ret_ty) = psi::return_type(f, fun) {
            if ty::fq_of(&cx.sem.type_of_ref(ret_ty)) != Some("kotlin.Unit") {
                continue;
            }
        }
        let mut params = psi::value_params(f, fun);
        let (Some(p0), None) = (params.next(), params.next()) else { continue };
        if f.has_modifier(p0, Soft::Vararg) {
            continue;
        }
        let Some(ty_ref) = tree.child(p0, K::TypeReference) else { continue };
        if ty::fq_of(&cx.sem.type_of_ref(ty_ref)) != Some(ACCESSIBILITY_NODE_INFO) {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(fun);
    }
    found
}

fn overrides_accessibility_class_name_as_scroll_view(cx: &mut Typed, container: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let mut found: Option<u32> = None;
    for fun in direct_body_funs(f, container) {
        let Some(name_node) = tree.child(fun, K::Name) else { continue };
        if f.text_str(name_node).trim_matches('`') != "getAccessibilityClassName" {
            continue;
        }
        if !f.has_modifier(fun, Soft::Override) {
            continue;
        }
        if psi::value_params(f, fun).next().is_some() {
            continue;
        }
        let Some(ret_ty) = psi::return_type(f, fun) else { continue };
        if !matches!(ty::fq_of(&cx.sem.type_of_ref(ret_ty)), Some(CHAR_SEQUENCE | "kotlin.CharSequence")) {
            continue;
        }
        if found.is_some() {
            return false;
        }
        found = Some(fun);
    }
    let Some(fun) = found else {
        return false;
    };
    let expr = if let Some(block) = psi::body_block(f, fun) {
        let mut stmts = psi::statements(f, block);
        let (Some(first), None) = (stmts.next(), stmts.next()) else {
            return false;
        };
        if tree.k(first) != K::Return {
            return false;
        }
        let Some(ret_expr) = tree.children(first).find(|&c| psi::is_expression(tree.k(c))) else {
            return false;
        };
        ret_expr
    } else if let Some(expr) = psi::body_expression(f, fun) {
        expr
    } else {
        return false;
    };
    is_scroll_view_class_name_string(cx, expr)
}

fn is_scroll_view_class_name_string(cx: &mut Typed, expr: u32) -> bool {
    if let Some(s) = eval_string_const(cx, expr, 0) {
        if s.contains("ScrollView") {
            return true;
        }
    }
    let f = cx.f;
    let tree = f.tree;
    for n in expr..tree.end[expr as usize] {
        if tree.k(n) == K::ClassLiteral {
            if let Some(recv) = tree.first_child(n) {
                if let Qual::Class(fq) = cx.sem.qualifier(recv) {
                    if &*fq == SCROLL_VIEW {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn is_kt_constant_expr(k: K) -> bool {
    matches!(k, K::Null | K::IntConst | K::BoolConst | K::CharConst | K::FloatConst)
}

struct Dfa {
    tracked_vars: Vec<u32>,
    tracked_it_lambdas: Vec<u32>,
    tracked_exprs: std::collections::HashSet<u32>,
    escaped: bool,
    adds_forward_backward: bool,
    adds_up_down_left_right: bool,
    sets_collection_info: bool,
    sets_class_name_to_scroll_view: bool,
}

impl Dfa {
    fn scan_scope(&mut self, cx: &mut Typed, root: u32, this_tracked: bool) {
        let f = cx.f;
        let tree = f.tree;
        let mut i = root;
        let end = tree.end[root as usize];
        while i < end && !self.escaped {
            let k = tree.k(i);
            match k {
                K::Lambda => {
                    // Unhandled lambda: if any tracked variable or tracked `this` is referenced inside, mark escaped.
                    if self.subtree_mentions_tracked(cx, i, this_tracked) {
                        self.escaped = true;
                        return;
                    }
                    i = tree.end[i as usize];
                    continue;
                }
                K::ObjectLiteral | K::Class | K::ObjectDeclaration | K::Fun => {
                    if i != root && self.subtree_mentions_tracked(cx, i, this_tracked) {
                        self.escaped = true;
                        return;
                    }
                    if i != root {
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::Property => {
                    if let Some(init) = psi::initializer(f, i) {
                        self.scan_scope(cx, init, this_tracked);
                        if self.is_tracked_expr(cx, init, this_tracked) {
                            if tree.child(i, K::PropertyDelegate).is_some() {
                                self.escaped = true;
                                return;
                            }
                            if !self.tracked_vars.contains(&i) {
                                self.tracked_vars.push(i);
                            }
                        }
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::Binary => {
                    let op = f.op_kind(i);
                    if op == T::Eq {
                        if let (Some(lhs), Some(rhs)) = (tree.first_child(i), tree.last_child(i)) {
                            self.scan_scope(cx, rhs, this_tracked);
                            if self.is_tracked_expr(cx, rhs, this_tracked) {
                                let d_lhs = psi::deparenthesize(f, lhs);
                                if tree.k(d_lhs) == K::NameRef {
                                    if let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(d_lhs, f.text(d_lhs)) {
                                        if tree.k(decl) == K::Property {
                                            if !self.tracked_vars.contains(&decl) {
                                                self.tracked_vars.push(decl);
                                            }
                                            i = tree.end[i as usize];
                                            continue;
                                        }
                                    }
                                }
                                self.escaped = true;
                                return;
                            }
                            if this_tracked {
                                let d_lhs = psi::deparenthesize(f, lhs);
                                if tree.k(d_lhs) == K::NameRef {
                                    let prop = f.text_str(d_lhs).trim_matches('`');
                                    if prop == "className" {
                                        self.check_set_class_name(cx, rhs);
                                    } else if prop == "collectionInfo" {
                                        self.check_set_collection_info(cx, rhs);
                                    }
                                }
                            }
                        }
                    }
                }
                K::Return => {
                    if let Some(val) = tree.children(i).find(|&c| psi::is_expression(tree.k(c))) {
                        self.scan_scope(cx, val, this_tracked);
                        if self.is_tracked_expr(cx, val, this_tracked) {
                            self.escaped = true;
                            return;
                        }
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::DotQualified | K::SafeQualified => {
                    if let Some((recv, sel)) = psi::qualified_parts(f, i) {
                        // First scan receiver subexpressions (if receiver is a chain like `info.also { ... }`).
                        self.scan_scope(cx, recv, this_tracked);
                        if self.escaped {
                            return;
                        }
                        if self.is_tracked_expr(cx, recv, this_tracked) {
                            if tree.k(sel) == K::Call {
                                self.handle_receiver_call(cx, sel, Some(i), this_tracked);
                                i = tree.end[i as usize];
                                continue;
                            } else if tree.k(sel) == K::NameRef {
                                // Field/property access on tracked node (e.g., `info.className`): check parent if assignment.
                                if let Some(p) = tree.parent_of(i) {
                                    if tree.k(p) == K::Binary && tree.first_child(p) == Some(i) && f.op_kind(p) == T::Eq {
                                        if let Some(rhs) = tree.last_child(p) {
                                            let prop = f.text_str(sel).trim_matches('`');
                                            if prop == "className" {
                                                self.check_set_class_name(cx, rhs);
                                            } else if prop == "collectionInfo" {
                                                self.check_set_collection_info(cx, rhs);
                                            }
                                        }
                                    }
                                }
                            }
                        } else if tree.k(sel) == K::Call {
                            // Receiver is NOT tracked (e.g. `super.onInitializeAccessibilityNodeInfo(info)` or `other.foo(info)`).
                            self.handle_non_receiver_call(cx, sel, this_tracked);
                            i = tree.end[i as usize];
                            continue;
                        }
                    }
                }
                K::Call => {
                    let parent_is_qual = tree.parent_of(i).is_some_and(|p| {
                        matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(i)
                    });
                    if !parent_is_qual {
                        if this_tracked && is_unqualified_tracked_member_call(cx, i) {
                            self.handle_receiver_call(cx, i, None, this_tracked);
                            i = tree.end[i as usize];
                            continue;
                        }
                        self.handle_non_receiver_call(cx, i, this_tracked);
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::ArrayAccess => {
                    if let Some(arr) = tree.first_child(i) {
                        if self.is_tracked_expr(cx, arr, this_tracked) {
                            self.escaped = true;
                            return;
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn subtree_mentions_tracked(&mut self, cx: &mut Typed, root: u32, this_tracked: bool) -> bool {
        let f = cx.f;
        let tree = f.tree;
        for n in root..tree.end[root as usize] {
            match tree.k(n) {
                K::NameRef => {
                    let p = tree.parent_of(n);
                    let is_sel = p.is_some_and(|p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.first_child(p) != Some(n));
                    let is_arg_name = p.is_some_and(|p| tree.k(p) == K::ValueArgumentName);
                    if !is_sel && !is_arg_name {
                        match cx.sem.resolve_value(n, f.text(n)) {
                            Val::Local(Local::Var(decl)) if self.tracked_vars.contains(&decl) => return true,
                            Val::Local(Local::It(lam)) if self.tracked_it_lambdas.contains(&lam) => return true,
                            _ => {}
                        }
                    }
                }
                K::This if this_tracked && tree.child(n, K::LabelQualifier).is_none() => {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    fn is_tracked_expr(&mut self, cx: &mut Typed, e: u32, this_tracked: bool) -> bool {
        let f = cx.f;
        let tree = f.tree;
        let e = psi::deparenthesize(f, e);
        if self.tracked_exprs.contains(&e) {
            return true;
        }
        match tree.k(e) {
            K::Postfix if f.op_kind(e) == T::ExclExcl => {
                tree.first_child(e).is_some_and(|c| self.is_tracked_expr(cx, c, this_tracked))
            }
            K::This => this_tracked && tree.child(e, K::LabelQualifier).is_none(),
            K::NameRef => match cx.sem.resolve_value(e, f.text(e)) {
                Val::Local(Local::Var(decl)) => self.tracked_vars.contains(&decl),
                Val::Local(Local::It(lam)) => self.tracked_it_lambdas.contains(&lam),
                _ => false,
            },
            _ => false,
        }
    }

    fn handle_receiver_call(&mut self, cx: &mut Typed, call: u32, qual: Option<u32>, outer_this_tracked: bool) {
        let f = cx.f;
        let Some(name) = psi::callee_name(f, call) else {
            return;
        };
        if matches!(name, b"apply" | b"run" | b"also" | b"let") && is_kotlin_scope_fn(cx, call) {
            if let Some((lambda, body, param)) = scope_lambda_parts(f, call, 0) {
                if name == b"apply" || name == b"run" {
                    self.scan_scope(cx, body, true);
                    if name == b"apply" {
                        self.tracked_exprs.insert(qual.unwrap_or(call));
                    }
                } else {
                    if let Some(p) = param {
                        if !self.tracked_vars.contains(&p) {
                            self.tracked_vars.push(p);
                        }
                    } else if !self.tracked_it_lambdas.contains(&lambda) {
                        self.tracked_it_lambdas.push(lambda);
                    }
                    self.scan_scope(cx, body, outer_this_tracked);
                    if name == b"also" {
                        self.tracked_exprs.insert(qual.unwrap_or(call));
                    }
                }
                return;
            }
        }
        // First scan any value arguments (in case `info` is also passed to something inside).
        for arg in psi::value_args(f, call) {
            if let Some(ae) = psi::arg_expression(f, arg) {
                self.scan_scope(cx, ae, outer_this_tracked);
                if self.is_tracked_expr(cx, ae, outer_this_tracked) {
                    self.escaped = true;
                    return;
                }
            }
        }
        for la in f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument) {
            self.scan_scope(cx, la, outer_this_tracked);
            if self.escaped {
                return;
            }
        }
        match name {
            b"addAction" => {
                if let Some(arg0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) {
                    self.check_add_action(cx, arg0);
                }
            }
            b"setCollectionInfo" => {
                if let Some(arg0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) {
                    self.check_set_collection_info(cx, arg0);
                }
            }
            b"setClassName" => {
                if let Some(arg0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) {
                    self.check_set_class_name(cx, arg0);
                }
            }
            _ => {
                // If an extension function is called on `info`, DataFlowAnalyzer passes `info` to `argument()`, marking it escaped.
                let is_ext = cx.for_all_callees(call, |_, c| Some(c.sig.recv.is_some()));
                if is_ext != Some(false) {
                    self.escaped = true;
                }
            }
        }
    }

    fn handle_non_receiver_call(&mut self, cx: &mut Typed, call: u32, this_tracked: bool) {
        let f = cx.f;
        let tree = f.tree;
        if psi::callee_name(f, call) == Some(b"with") && is_kotlin_scope_fn(cx, call) {
            let mut vargs = psi::value_args(f, call);
            if let Some(arg0) = vargs.next().and_then(|a| psi::arg_expression(f, a)) {
                self.scan_scope(cx, arg0, this_tracked);
                if self.is_tracked_expr(cx, arg0, this_tracked) {
                    if let Some((_, body, _)) = scope_lambda_parts(f, call, 1) {
                        self.scan_scope(cx, body, true);
                        return;
                    }
                }
            }
        }
        let is_super_init = is_super_initialize_call(f, call);
        for arg in psi::value_args(f, call) {
            if let Some(ae) = psi::arg_expression(f, arg) {
                self.scan_scope(cx, ae, this_tracked);
                if !is_super_init && self.is_tracked_expr(cx, ae, this_tracked) {
                    self.escaped = true;
                    return;
                }
            }
        }
        for la in tree.children(call).filter(|&c| tree.k(c) == K::LambdaArgument) {
            self.scan_scope(cx, la, this_tracked);
        }
    }

    fn check_add_action(&mut self, cx: &mut Typed, arg: u32) {
        let f = cx.f;
        let tree = f.tree;
        let e = psi::deparenthesize(f, arg);
        let field_name = match tree.k(e) {
            K::DotQualified => {
                if let Some((recv, sel)) = psi::qualified_parts(f, e) {
                    if tree.k(sel) == K::NameRef && !matches!(cx.sem.qualifier(recv), Qual::Unknown(_)) {
                        Some(f.text_str(sel).trim_matches('`'))
                    } else {
                        None
                    }
                } else {
                    None
                }
            }
            K::NameRef => {
                if matches!(cx.sem.resolve_value(e, f.text(e)), Val::Member(_) | Val::Top(_)) {
                    Some(f.text_str(e).trim_matches('`'))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some(name) = field_name {
            match name {
                "ACTION_SCROLL_FORWARD" | "ACTION_SCROLL_BACKWARD" => {
                    self.adds_forward_backward = true;
                    return;
                }
                "ACTION_SCROLL_LEFT" | "ACTION_SCROLL_RIGHT" | "ACTION_SCROLL_UP" | "ACTION_SCROLL_DOWN" => {
                    self.adds_up_down_left_right = true;
                    return;
                }
                _ => {}
            }
        }
        if let Some(val) = eval_int_const(cx, e, 0) {
            if val == 4096 || val == 8192 {
                self.adds_forward_backward = true;
            }
        }
    }

    fn check_set_collection_info(&mut self, cx: &mut Typed, arg: u32) {
        let f = cx.f;
        let e = psi::deparenthesize(f, arg);
        if is_kt_constant_expr(f.tree.k(e)) {
            return;
        }
        self.sets_collection_info = true;
    }

    fn check_set_class_name(&mut self, cx: &mut Typed, arg: u32) {
        let f = cx.f;
        let e = psi::deparenthesize(f, arg);
        if is_kt_constant_expr(f.tree.k(e)) {
            return;
        }
        if is_scroll_view_class_name_string(cx, arg) {
            self.sets_class_name_to_scroll_view = true;
        }
    }
}

fn is_super_initialize_call(f: &KtFile, call: u32) -> bool {
    let tree = f.tree;
    if psi::callee_name(f, call) != Some(b"onInitializeAccessibilityNodeInfo") {
        return false;
    }
    let Some(p) = tree.parent_of(call) else {
        return false;
    };
    tree.k(p) == K::DotQualified
        && tree.last_child(p) == Some(call)
        && tree.first_child(p).is_some_and(|r| tree.k(r) == K::Super)
}

fn is_unqualified_tracked_member_call(cx: &mut Typed, call: u32) -> bool {
    let f = cx.f;
    let Some(name) = psi::callee_name(f, call) else {
        return false;
    };
    if matches!(name, b"addAction" | b"setCollectionInfo" | b"setClassName") {
        return true;
    }
    // Check if an unqualified call inside `apply`/`run`/`with` resolves to `AccessibilityNodeInfo` member (or extension!).
    matches!(
        cx.for_all_callees(call, |cx, c| Some(
            c.sig.recv.is_some() || cx.is_subclass_of(&c.sig.owner, ACCESSIBILITY_NODE_INFO)
        )),
        Some(true)
    )
}

pub(super) fn is_kotlin_scope_fn(cx: &mut Typed, call: u32) -> bool {
    cx.for_all_callees(call, |_, c| {
        Some(!c.sig.member && (&*c.sig.owner == "kotlin" || c.sig.owner.starts_with("kotlin.Standard")))
    }) == Some(true)
}

/// Returns `(lambda_node, body_block, explicit_param_node)` for a scope call with `expected_vargs`
/// non-lambda value arguments (0 for `apply`/`also`/`let`/`run`, 1 for `with`).
pub(super) fn scope_lambda_parts(f: &KtFile, call: u32, expected_vargs: usize) -> Option<(u32, u32, Option<u32>)> {
    let tree = f.tree;
    let vargs: Vec<u32> = psi::value_args(f, call).collect();
    let mut lambdas = tree.children(call).filter(|&c| tree.k(c) == K::LambdaArgument);
    let lambda = match (lambdas.next(), lambdas.next()) {
        (Some(la), None) if vargs.len() == expected_vargs => tree.child(la, K::Lambda)?,
        (None, None) if vargs.len() == expected_vargs + 1 => {
            let expr = psi::arg_expression(f, vargs[expected_vargs])?;
            let d = psi::deparenthesize(f, expr);
            if tree.k(d) == K::Lambda { d } else { return None }
        }
        _ => return None,
    };
    let lit = tree.child(lambda, K::FunctionLiteral)?;
    let body = tree.child(lit, K::Block)?;
    let param = match tree.child(lit, K::ValueParameterList) {
        None => None,
        Some(pl) => {
            let mut ps = tree.children(pl).filter(|&c| tree.k(c) == K::ValueParameter);
            match (ps.next(), ps.next()) {
                (Some(p), None) if tree.child(p, K::DestructuringDeclaration).is_none() => Some(p),
                _ => return None,
            }
        }
    };
    Some((lambda, body, param))
}
