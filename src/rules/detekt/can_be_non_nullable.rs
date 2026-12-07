//! detekt `CanBeNonNullable` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/CanBeNonNullable.kt
//! Default options: {}

use super::unused_private_property::{owner_of, Cand, Use};
use crate::rules::prelude::*;
use crate::sem::flow::{compiler_suppressed, Nn};
use crate::sem::infer::Val;
use crate::sem::ty::{Null, Ty};
use crate::sem::{Local, Sem};
use std::collections::{HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CanBeNonNullable",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn has_fq_name(f: &KtFile, prop: u32) -> bool {
    let mut cur = f.tree.parent_of(prop);
    while let Some(p) = cur {
        match f.tree.k(p) {
            K::File => return true,
            K::ClassBody => cur = f.tree.parent_of(p),
            K::Class | K::ObjectDeclaration => {
                if f.name(p).is_none() && !(f.tree.k(p) == K::ObjectDeclaration && is_companion(f, p)) {
                    return false;
                }
                cur = f.tree.parent_of(p);
            }
            _ => return false,
        }
    }
    false
}

fn is_excluded_member(f: &KtFile, prop: u32) -> bool {
    if f.has_modifier(prop, Soft::Open) || f.has_modifier(prop, Soft::Abstract) {
        return true;
    }
    if let Some(body) = f.tree.parent_of(prop).filter(|&p| f.tree.k(p) == K::ClassBody) {
        if let Some(owner) = f.tree.parent_of(body) {
            if f.tree.k(owner) == K::Class && is_interface(f, owner) {
                return true;
            }
        }
    }
    false
}

fn is_marked_nullable_ty(t: &Ty) -> bool {
    matches!(t, Ty::Class { null: Null::Nullable, .. } | Ty::Param { null: Null::Nullable, .. })
}

/// Matches detekt's `PropertyCheckVisitor.isNullableType`: returns `true` if nullable, platform,
/// or unknown (conservative: never over-report).
fn is_nullable_expr_type(cx: &mut Sem, expr: u32) -> bool {
    let f = cx.f;
    if f.tree.k(expr) == K::PropertyAccessor {
        if f.own_token(expr, T::Eq).is_some() {
            if let Some(init) = body_expression(f, expr) {
                return is_nullable_expr_type(cx, init);
            }
            return true;
        }
        if let Some(body) = body_block(f, expr) {
            for d in f.tree.descendants(body) {
                if f.tree.k(d) == K::Return {
                    let ret_expr = f.tree.children(d).find(|&c| f.tree.k(c) != K::LabelQualifier);
                    match ret_expr {
                        Some(re) if is_nullable_expr_type(cx, re) => return true,
                        None => return true,
                        _ => {}
                    }
                }
            }
            return false;
        }
        return false;
    }
    if f.tree.k(expr) == K::SafeQualified {
        if let Some(recv) = f.tree.first_child(expr) {
            if cx.may_be_not_null(recv) && cx.flow_type(recv).nn == Nn::NotNull && !compiler_suppressed(f, expr, "UNNECESSARY_SAFE_CALL") {
                return false;
            }
        }
        return true;
    }
    let ft = cx.flow_type(expr);
    ft.nn != Nn::NotNull
}

fn is_property_candidate(cx: &mut Sem, prop: u32) -> bool {
    let f = cx.f;
    let local = is_local(f, prop);
    if !local && !has_fq_name(f, prop) {
        return false;
    }
    if !local && is_excluded_member(f, prop) {
        return false;
    }
    let Some(tr) = declared_type(f, prop) else { return false };
    let decl_ty = cx.type_of_ref(tr);
    if !is_marked_nullable_ty(&decl_ty) {
        return false;
    }
    if let Some(init) = initializer(f, prop) {
        if is_nullable_expr_type(cx, init) {
            return false;
        }
    }
    if let Some(getter) = f.tree.children(prop).find(|&c| f.tree.k(c) == K::PropertyAccessor && f.own_token(c, T::Ident).is_some_and(|t| f.tok_text(t) == b"get")) {
        if is_nullable_expr_type(cx, getter) {
            return false;
        }
    }
    if f.tree.child(prop, K::PropertyDelegate).is_some() {
        return false;
    }
    let setter_private = f.tree.children(prop).any(|c| f.tree.k(c) == K::PropertyAccessor && f.own_token(c, T::Ident).is_some_and(|t| f.tok_text(t) == b"set") && f.has_modifier(c, Soft::Private));
    local || f.own_token(prop, T::Var).is_none() || f.has_modifier(prop, Soft::Private) || setter_private
}

fn target_name_ref(f: &KtFile, assigned: u32) -> Option<u32> {
    match f.tree.k(assigned) {
        K::NameRef => Some(assigned),
        K::DotQualified | K::SafeQualified => f.tree.children(assigned).last().filter(|&s| f.tree.k(s) == K::NameRef),
        _ => None,
    }
}

fn check_properties(cx: &mut Sem, out: &mut Sink) {
    let f = cx.f;
    let mut candidates: Vec<u32> = Vec::new();
    for n in 0..f.tree.len() {
        if f.tree.k(n) == K::Property && is_property_candidate(cx, n) {
            candidates.push(n);
        }
    }
    if candidates.is_empty() {
        return;
    }
    let mut cand_by_name: HashMap<&[u8], Vec<u32>> = HashMap::new();
    for &p in &candidates {
        if let Some(nm) = f.name(p).map(crate::sem::name_b) {
            cand_by_name.entry(nm).or_default().push(p);
        }
    }
    let mut removed: HashSet<u32> = HashSet::new();
    for n in 0..f.tree.len() {
        if f.tree.k(n) != K::Binary || f.op_kind(n) != T::Eq {
            continue;
        }
        let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
        let (Some(left), right) = (kids.next(), kids.next()) else { continue };
        let Some(r) = target_name_ref(f, left) else { continue };
        let nm = crate::sem::name_b(f.text(r));
        let Some(matching) = cand_by_name.get(nm) else { continue };
        let right_nullable = right.is_some_and(|rhs| is_nullable_expr_type(cx, rhs));
        if !right_nullable {
            continue;
        }
        for &prop in matching {
            if removed.contains(&prop) {
                continue;
            }
            let local = is_local(f, prop);
            let cand = Cand {
                node: prop,
                owner: owner_of(f, prop),
                extension: !local && crate::sem::stub::receiver_and_type(f, prop).0.is_some(),
                scoped: f.has_modifier(prop, Soft::Private),
                local,
            };
            if cand.classify(cx, r) != Use::No {
                removed.insert(prop);
            }
        }
    }
    for prop in candidates {
        if !removed.contains(&prop) {
            let name = f.name(prop).map(crate::sem::name_str).unwrap_or("");
            out.at(prop, psi_start(f, prop), format!("The nullable variable '{name}' can be made non-nullable."));
        }
    }
}

#[derive(Default, Clone, Copy)]
struct ParamState {
    is_null_checked: bool,
    is_non_null_checked: bool,
    is_non_null_forced: bool,
    is_null_check_returns_unit: bool,
}

fn determine_single_expression(f: &KtFile, expr: u32) -> bool {
    match f.tree.k(expr) {
        K::Return | K::DotQualified | K::Call => false,
        K::If => f.tree.child(expr, K::Else).is_none(),
        K::When => !f.tree.children(expr).any(|c| f.tree.k(c) == K::WhenEntry && !f.tree.children(c).any(|g| matches!(f.tree.k(g), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern))),
        _ => true,
    }
}

fn is_single_expr_function(f: &KtFile, fun: u32) -> bool {
    if f.own_token(fun, T::Eq).is_some() {
        return false;
    }
    let Some(block) = body_block(f, fun) else { return false };
    let mut exprs = f.tree.children(block).filter(|&c| is_expression(f.tree.k(c)) || matches!(f.tree.k(c), K::Property | K::Class | K::ObjectDeclaration | K::TypeAlias));
    let (Some(first), None) = (exprs.next(), exprs.next()) else { return false };
    determine_single_expression(f, first)
}

fn get_root_expr(f: &KtFile, mut expr: u32) -> u32 {
    while matches!(f.tree.k(expr), K::DotQualified | K::SafeQualified) {
        let Some(recv) = f.tree.first_child(expr) else { break };
        expr = recv;
    }
    expr
}

fn is_null_check_binary(f: &KtFile, bin: u32) -> bool {
    if f.tree.k(bin) != K::Binary || f.op_kind(bin) != T::EqEq {
        return false;
    }
    let mut kids = f.tree.children(bin).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (Some(l), Some(r)) = (kids.next(), kids.next()) else { return false };
    f.text(l) == b"null" || f.text(r) == b"null"
}

fn is_non_null_check_binary(f: &KtFile, bin: u32) -> bool {
    if f.tree.k(bin) != K::Binary || f.op_kind(bin) != T::ExclEq {
        return false;
    }
    let mut kids = f.tree.children(bin).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (Some(l), Some(r)) = (kids.next(), kids.next()) else { return false };
    f.text(l) == b"null" || f.text(r) == b"null"
}

/// Resolves a binary check's non-null side if it is a `K::NameRef`.
/// Returns `Some(Ok(param_node))` if it definitely means that parameter, `Some(Err(name))` if
/// unresolved (`Val::Unknown`), or `None` otherwise.
fn binary_var_ref<'a>(cx: &mut Sem<'a>, l: Option<u32>, r: Option<u32>) -> Option<Result<u32, &'a [u8]>> {
    let f = cx.f;
    let name_ref = match (l, r) {
        (Some(a), _) if f.tree.k(a) == K::NameRef => a,
        (_, Some(b)) if f.tree.k(b) == K::NameRef => b,
        _ => return None,
    };
    let name = f.text(name_ref);
    match cx.resolve_value(name_ref, name) {
        Val::Local(Local::Var(p)) if f.tree.k(p) == K::ValueParameter => Some(Ok(p)),
        Val::Unknown(_) => Some(Err(crate::sem::name_b(name))),
        _ => None,
    }
}

fn update_param_by_expr(cx: &mut Sem, expr: u32, states: &mut HashMap<u32, ParamState>, on_unknown_set_null_checked: bool, f_update: impl Fn(&mut ParamState)) {
    let f = cx.f;
    if f.tree.k(expr) != K::NameRef {
        return;
    }
    let name = f.text(expr);
    match cx.resolve_value(expr, name) {
        Val::Local(Local::Var(p)) if f.tree.k(p) == K::ValueParameter => {
            if let Some(st) = states.get_mut(&p) {
                f_update(st);
            }
        }
        Val::Unknown(_) if on_unknown_set_null_checked => {
            let want = crate::sem::name_b(name);
            for (&p, st) in states.iter_mut() {
                if f.name(p).map(crate::sem::name_b) == Some(want) {
                    st.is_null_checked = true;
                }
            }
        }
        _ => {}
    }
}

fn is_nullable_type_ref(cx: &mut Sem, tr: u32, negated: bool) -> Option<bool> {
    let ty = cx.type_of_ref(tr);
    if ty == Ty::Unknown {
        return None;
    }
    let is_nullable = is_marked_nullable_ty(&ty);
    Some((is_nullable && negated) || (!is_nullable && !negated))
}

fn is_valid_else_expr(f: &KtFile, else_node: Option<u32>) -> bool {
    let Some(e) = else_node.and_then(|en| f.tree.first_child(en)) else { return false };
    !matches!(f.tree.k(e), K::If | K::When)
}

fn evaluate_is_expr(cx: &mut Sem, is_expr: u32, states: &mut HashMap<u32, ParamState>) -> Vec<u32> {
    let f = cx.f;
    let Some(lhs) = f.tree.first_child(is_expr) else { return Vec::new() };
    if f.tree.k(lhs) != K::NameRef {
        return Vec::new();
    }
    let name = f.text(lhs);
    let param = match cx.resolve_value(lhs, name) {
        Val::Local(Local::Var(p)) if f.tree.k(p) == K::ValueParameter => p,
        Val::Unknown(_) => {
            let want = crate::sem::name_b(name);
            for (&p, st) in states.iter_mut() {
                if f.name(p).map(crate::sem::name_b) == Some(want) {
                    st.is_null_checked = true;
                }
            }
            return Vec::new();
        }
        _ => return Vec::new(),
    };
    let Some(tr) = f.tree.child(is_expr, K::TypeReference) else { return Vec::new() };
    let negated = f.op_kind(is_expr) == T::NotIs;
    match is_nullable_type_ref(cx, tr, negated) {
        Some(true) => {
            if let Some(st) = states.get_mut(&param) {
                st.is_null_checked = true;
            }
            Vec::new()
        }
        Some(false) => vec![param],
        None => {
            if let Some(st) = states.get_mut(&param) {
                st.is_null_checked = true;
            }
            Vec::new()
        }
    }
}

fn collect_non_null_checks(cx: &mut Sem, elem: u32, parent_op: Option<T>, states: &mut HashMap<u32, ParamState>) -> Vec<u32> {
    let f = cx.f;
    match f.tree.k(elem) {
        K::Binary => {
            let op = f.op_kind(elem);
            let mut kids = f.tree.children(elem).filter(|&c| f.tree.k(c) != K::OperationRef);
            let left = kids.next().map(|c| deparenthesize(f, c));
            let right = kids.next().map(|c| deparenthesize(f, c));
            let mut out = Vec::new();
            if is_null_check_binary(f, elem) {
                match binary_var_ref(cx, left, right) {
                    Some(Ok(p)) => {
                        if let Some(st) = states.get_mut(&p) {
                            st.is_null_checked = true;
                        }
                    }
                    Some(Err(want)) => {
                        for (&p, st) in states.iter_mut() {
                            if f.name(p).map(crate::sem::name_b) == Some(want) {
                                st.is_null_checked = true;
                            }
                        }
                    }
                    None => {}
                }
            } else if is_non_null_check_binary(f, elem) && parent_op != Some(T::OrOr) {
                match binary_var_ref(cx, left, right) {
                    Some(Ok(p)) => out.push(p),
                    Some(Err(want)) => {
                        for (&p, st) in states.iter_mut() {
                            if f.name(p).map(crate::sem::name_b) == Some(want) {
                                st.is_null_checked = true;
                            }
                        }
                    }
                    None => {}
                }
            }
            if let Some(l) = left {
                out.extend(collect_non_null_checks(cx, l, Some(op), states));
            }
            if let Some(r) = right {
                out.extend(collect_non_null_checks(cx, r, Some(op), states));
            }
            out
        }
        K::IsExpr => evaluate_is_expr(cx, elem, states),
        _ => Vec::new(),
    }
}

fn evaluate_check_statement(cx: &mut Sem, cond: Option<u32>, else_node: Option<u32>, states: &mut HashMap<u32, ParamState>) {
    let Some(cond) = cond else { return };
    let f = cx.f;
    let params = collect_non_null_checks(cx, cond, None, states);
    let valid_else = is_valid_else_expr(f, else_node);
    for p in params {
        if let Some(st) = states.get_mut(&p) {
            st.is_non_null_checked = true;
            if valid_else {
                st.is_null_checked = true;
            }
        }
    }
}

fn check_parameters(cx: &mut Sem, out: &mut Sink) {
    let f = cx.f;
    let mut funs: Vec<u32> = Vec::new();
    let mut states: HashMap<u32, ParamState> = HashMap::new();
    let mut fun_params: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut fun_single: HashMap<u32, bool> = HashMap::new();

    for n in 0..f.tree.len() {
        if f.tree.k(n) != K::Fun || is_override(f, n) {
            continue;
        }
        let mut params = Vec::new();
        for p in value_params(f, n) {
            if let Some(tr) = declared_type(f, p) {
                if f.tree.children(tr).any(|c| f.tree.k(c) == K::NullableType) {
                    params.push(p);
                    states.insert(p, ParamState::default());
                }
            }
        }
        if !params.is_empty() {
            funs.push(n);
            fun_single.insert(n, is_single_expr_function(f, n));
            fun_params.insert(n, params);
        }
    }
    if funs.is_empty() {
        return;
    }

    for n in 0..f.tree.len() {
        match f.tree.k(n) {
            K::Call => {
                if let Some(callee) = f.tree.first_child(n) {
                    if matches!(f.text(callee), b"requireNotNull" | b"checkNotNull") {
                        let resolved_ok = cx
                            .call_cands(n)
                            .is_ok_and(|c| !c.is_empty() && c.iter().all(|cand| matches!(&*cand.sig.name, "requireNotNull" | "checkNotNull")));
                        if resolved_ok {
                            for arg in value_args(f, n) {
                                if let Some(ae) = arg_expression(f, arg) {
                                    update_param_by_expr(cx, ae, &mut states, false, |st| st.is_non_null_forced = true);
                                }
                            }
                        }
                    }
                }
            }
            K::Postfix if f.op_kind(n) == T::ExclExcl => {
                if let Some(base) = f.tree.first_child(n) {
                    update_param_by_expr(cx, base, &mut states, false, |st| st.is_non_null_forced = true);
                }
            }
            K::SafeQualified => {
                if let Some(recv) = f.tree.first_child(n) {
                    update_param_by_expr(cx, recv, &mut states, false, |st| st.is_non_null_checked = true);
                }
            }
            K::DotQualified => {
                let Some((recv, sel)) = qualified_parts(f, n) else { continue };
                let non_nullable_ext = if f.tree.k(sel) == K::Call {
                    match cx.call_cands(sel) {
                        Ok(cands) if !cands.is_empty() => cands.iter().all(|c| c.sig.recv.as_ref().is_some_and(|r| !is_marked_nullable_ty(r))),
                        _ => false,
                    }
                } else {
                    false
                };
                if !non_nullable_ext {
                    let root = get_root_expr(f, recv);
                    update_param_by_expr(cx, root, &mut states, true, |st| st.is_null_checked = true);
                }
            }
            K::Binary if f.op_kind(n) == T::Elvis => {
                if let Some(left) = f.tree.first_child(n) {
                    let root = get_root_expr(f, left);
                    update_param_by_expr(cx, root, &mut states, true, |st| st.is_null_checked = true);
                }
            }
            K::If => {
                let cond = f.tree.child(n, K::Condition).and_then(|c| f.tree.first_child(c));
                let else_node = f.tree.child(n, K::Else);
                evaluate_check_statement(cx, cond, else_node, &mut states);
                let is_first = f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::Block && statements(f, p).next() == Some(n));
                if is_first {
                    if let (Some(c), Some(then_node)) = (cond, f.tree.child(n, K::Then).and_then(|t| f.tree.first_child(t))) {
                        let first_stmt = if f.tree.k(then_node) == K::Block { statements(f, then_node).next() } else { Some(then_node) };
                        let returns_unit = first_stmt.is_some_and(|s| f.tree.k(s) == K::Return && f.tree.children(s).all(|ch| f.tree.k(ch) == K::LabelQualifier));
                        if returns_unit && is_null_check_binary(f, c) {
                            let mut kids = f.tree.children(c).filter(|&ch| f.tree.k(ch) != K::OperationRef);
                            if let Some(Ok(p)) = binary_var_ref(cx, kids.next(), kids.next()) {
                                if let Some(st) = states.get_mut(&p) {
                                    st.is_null_check_returns_unit = true;
                                }
                            }
                        }
                    }
                }
            }
            K::When => {
                let subject = f.tree.children(n).find(|&c| f.tree.k(c) != K::WhenEntry);
                let mut subject_vars = Vec::new();
                if let Some(subj) = subject {
                    for d in f.tree.descendants(subj) {
                        if f.tree.k(d) == K::NameRef {
                            let name = f.text(d);
                            match cx.resolve_value(d, name) {
                                Val::Local(Local::Var(p)) if f.tree.k(p) == K::ValueParameter => {
                                    if declared_type(f, p).is_some_and(|tr| cx.type_of_ref(tr) != Ty::Unknown && is_marked_nullable_ty(&cx.type_of_ref(tr))) {
                                        subject_vars.push(p);
                                    }
                                }
                                Val::Unknown(_) => {
                                    let want = crate::sem::name_b(name);
                                    for (&p, st) in states.iter_mut() {
                                        if f.name(p).map(crate::sem::name_b) == Some(want) {
                                            st.is_null_checked = true;
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                let mut else_expr = None;
                let mut conds = Vec::new();
                for entry in f.tree.children(n).filter(|&c| f.tree.k(c) == K::WhenEntry) {
                    let mut has_cond = false;
                    for c in f.tree.children(entry) {
                        if matches!(f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern) {
                            has_cond = true;
                            conds.push(c);
                        }
                    }
                    if !has_cond {
                        else_expr = f.tree.last_child(entry);
                    }
                }
                if !subject_vars.is_empty() {
                    let mut is_null_chk = false;
                    let mut is_non_null_chk = false;
                    for &cond in &conds {
                        match f.tree.k(cond) {
                            K::WhenConditionExpr => {
                                if f.tree.first_child(cond).is_some_and(|e| f.text(e) == b"null") {
                                    is_null_chk = true;
                                }
                            }
                            K::WhenConditionIsPattern => {
                                let negated = f.op_kind(cond) == T::NotIs;
                                if let Some(tr) = f.tree.child(cond, K::TypeReference) {
                                    match is_nullable_type_ref(cx, tr, negated) {
                                        Some(true) => is_null_chk = true,
                                        Some(false) => is_non_null_chk = true,
                                        None => is_null_chk = true,
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if else_expr.is_some_and(|e| !matches!(f.tree.k(e), K::If | K::When)) {
                        if is_null_chk {
                            is_non_null_chk = true;
                        } else if is_non_null_chk {
                            is_null_chk = true;
                        }
                    }
                    for p in subject_vars {
                        if let Some(st) = states.get_mut(&p) {
                            if is_null_chk {
                                st.is_null_checked = true;
                            }
                            if is_non_null_chk {
                                st.is_non_null_checked = true;
                            }
                        }
                    }
                } else {
                    for &cond in &conds {
                        if f.tree.k(cond) == K::WhenConditionExpr {
                            let ce = f.tree.first_child(cond);
                            // Simulate isValidElseExpression: only checks if `else_expr` is non-null & not If/When.
                            if let Some(ce) = ce {
                                let params = collect_non_null_checks(cx, ce, None, &mut states);
                                let valid_else = else_expr.is_some_and(|e| !matches!(f.tree.k(e), K::If | K::When));
                                for p in params {
                                    if let Some(st) = states.get_mut(&p) {
                                        st.is_non_null_checked = true;
                                        if valid_else {
                                            st.is_null_checked = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    for fun in funs {
        let single = fun_single[&fun];
        for &p in &fun_params[&fun] {
            let st = states[&p];
            let single_check = single && st.is_non_null_checked && !st.is_null_checked;
            if st.is_non_null_forced || st.is_null_check_returns_unit || single_check {
                let name = f.name(p).map(crate::sem::name_str).unwrap_or("null");
                out.at(p, psi_start(f, p), format!("The nullable parameter '{name}' can be made non-nullable."));
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        check_properties(cx, out);
        check_parameters(cx, out);
    }
}
