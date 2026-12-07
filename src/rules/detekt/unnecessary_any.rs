//! detekt `UnnecessaryAny` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UnnecessaryAny.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryAny",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const USE_CONTAINS_MSG: &str = "Use `contains` instead of `any {  }` call to check the presence of the element";
const ANY_CAN_BE_OMITTED_MSG: &str = "`any {  }` expression can be omitted";

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ParamTarget {
    It(u32),
    Var(u32),
}

fn matches_target(cx: &mut Sem, name_ref: u32, target: ParamTarget) -> Option<bool> {
    let f = cx.f;
    if let Some(p) = f.tree.parent_of(name_ref) {
        if matches!(f.tree.k(p), K::UserType | K::ValueArgumentName) {
            return Some(false);
        }
        if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(name_ref) {
            return Some(false);
        }
        if f.tree.k(p) == K::Call && f.tree.first_child(p) == Some(name_ref) {
            return Some(false);
        }
    }
    let name = unquote(f.text(name_ref));
    let expected = match target {
        ParamTarget::It(_) => b"it".as_slice(),
        ParamTarget::Var(v) => unquote(f.name(v)?),
    };
    if name != expected {
        return Some(false);
    }
    match cx.resolve_value(name_ref, name) {
        Val::Local(Local::It(l)) => Some(target == ParamTarget::It(l)),
        Val::Local(Local::Var(v)) => Some(target == ParamTarget::Var(v)),
        Val::Unknown(_) => None,
        _ => Some(false),
    }
}

/// Returns `None` if an identifier could not be resolved conservatively.
fn it_usage_count(cx: &mut Sem, expr: u32, target: ParamTarget) -> Option<u32> {
    let f = cx.f;
    let mut count = 0u32;
    let mut check = |d: u32| -> Option<()> {
        if f.tree.k(d) == K::NameRef && matches_target(cx, d, target)? {
            count += 1;
        }
        Some(())
    };
    check(expr)?;
    for d in f.tree.descendants(expr) {
        check(d)?;
    }
    Some(count)
}

fn is_any_equals(c: &crate::sem::infer::Cand) -> bool {
    c.sig.kind == SigKind::Fun
        && &*c.sig.name == "equals"
        && ty::is_class(&c.sig.ret, "kotlin.Boolean")
        && c.sig.params.len() == 1
        && matches!(&c.sig.params[0].ty, Ty::Class { fq, null: Null::Nullable | Null::Platform, .. } if &**fq == "kotlin.Any")
}

fn is_calling_equals(cx: &mut Sem, selector: u32) -> bool {
    let f = cx.f;
    if f.tree.k(selector) != K::Call || callee_name(f, selector).map(unquote) != Some(b"equals") {
        return false;
    }
    let Ok(cands) = cx.call_cands(selector) else { return false };
    if cands.is_empty() {
        return false;
    }
    let members: Vec<_> = cands.iter().filter(|c| c.sig.member && c.sig.recv.is_none()).collect();
    if !members.is_empty() {
        return members.len() == 1 && is_any_equals(members[0]);
    }
    cands.iter().all(is_any_equals)
}

/// Only `KtResolvableCall` expressions (calls, name refs, array access, binary/unary ops, qualified exprs)
/// yield a type in detekt's `resolveCall(right)` — literals (`1`, `"a"`) do not implement `KtResolvableCall`.
fn resolvable_call_type(cx: &mut Sem, expr: u32) -> Option<Ty> {
    let f = cx.f;
    match f.tree.k(expr) {
        K::NameRef | K::Call | K::DotQualified | K::SafeQualified | K::ArrayAccess | K::Binary | K::Prefix | K::Postfix => {
            let t = cx.flow_type(expr).ty;
            (!matches!(t, Ty::Unknown)).then_some(t)
        }
        _ => None,
    }
}

fn is_usage_of_value_and_it_eligible(cx: &mut Sem, target: ParamTarget, param_ty: &Ty, left: u32, right: u32) -> Option<&'static str> {
    let f = cx.f;
    let lc = it_usage_count(cx, left, target)?;
    let rc = it_usage_count(cx, right, target)?;
    if lc > 0 && rc > 0 {
        return None;
    }
    if lc == 0 && rc == 0 {
        return Some(ANY_CAN_BE_OMITTED_MSG);
    }
    if rc == 1 {
        return is_usage_of_value_and_it_eligible(cx, target, param_ty, right, left);
    }
    if lc == 1 {
        if f.tree.k(left) != K::NameRef || matches_target(cx, left, target) != Some(true) {
            return None;
        }
        let right_ty = resolvable_call_type(cx, right)?;
        if !matches!(param_ty, Ty::Class { .. }) && !matches!(param_ty, Ty::Param { .. }) {
            return None;
        }
        if right_ty == *param_ty {
            return Some(USE_CONTAINS_MSG);
        }
        if let (Ty::Class { null: rn, .. }, Ty::Class { fq: pfq, null: pn, .. }) = (&right_ty, param_ty) {
            if *rn == Null::Nullable && *pn == Null::NotNull {
                return None;
            }
            if matches!(cx.as_super(&ty::with_null(right_ty, Null::NotNull), pfq), Ok(Some(_))) {
                return Some(USE_CONTAINS_MSG);
            }
        }
    }
    None
}

fn should_stmt_be_reported(cx: &mut Sem, stmt: u32, target: ParamTarget, param_ty: &Ty) -> Option<&'static str> {
    let f = cx.f;
    match f.tree.k(stmt) {
        K::Binary if f.op_kind(stmt) == T::EqEq => {
            let mut kids = f.tree.children(stmt).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (Some(l), Some(r)) = (kids.next(), kids.next()) else { return None };
            is_usage_of_value_and_it_eligible(cx, target, param_ty, l, r)
        }
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, stmt)?;
            if !is_calling_equals(cx, sel) {
                return (it_usage_count(cx, stmt, target)? == 0).then_some(ANY_CAN_BE_OMITTED_MSG);
            }
            let first_arg = value_args(f, sel).next().and_then(|a| arg_expression(f, a))?;
            is_usage_of_value_and_it_eligible(cx, target, param_ty, recv, first_arg)
        }
        _ => (it_usage_count(cx, stmt, target)? == 0).then_some(ANY_CAN_BE_OMITTED_MSG),
    }
}

fn should_block_be_reported(cx: &mut Sem, block: u32, targets: &[ParamTarget], param_ty: Option<&Ty>) -> Option<&'static str> {
    let f = cx.f;
    let first_stmt = f.tree.children(block).next()?;
    if targets.len() > 1 || (targets.len() == 1 && param_ty.is_none()) {
        // Destructured parameter: report only if none of the entries are used.
        for &t in targets {
            if it_usage_count(cx, block, t)? != 0 {
                return None;
            }
        }
        return Some(ANY_CAN_BE_OMITTED_MSG);
    }
    let target = *targets.first()?;
    if it_usage_count(cx, block, target)? == 0 {
        return Some(ANY_CAN_BE_OMITTED_MSG);
    }
    let stmt = if f.tree.k(first_stmt) == K::Return {
        f.tree.children(first_stmt).find(|&c| f.tree.k(c) != K::LabelQualifier)?
    } else {
        first_stmt
    };
    let param_ty = param_ty?;
    should_stmt_be_reported(cx, stmt, target, param_ty)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if callee_name(f, n).map(unquote) != Some(b"any") {
            return;
        }
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin.collections" && &*c.sig.name == "any") {
            return;
        }
        let lambdas: Vec<u32> = f.tree.children(n).filter(|&c| f.tree.k(c) == K::LambdaArgument).collect();
        let val_args: Vec<u32> = value_args(f, n).collect();
        let arg_expr = match (val_args.as_slice(), lambdas.as_slice()) {
            (&[], &[l]) => f.tree.first_child(l),
            (&[a], &[]) => arg_expression(f, a),
            _ => return,
        };
        let Some(arg_expr) = arg_expr else { return };
        let msg = match f.tree.k(arg_expr) {
            K::Lambda => {
                let Some(lit) = f.tree.first_child(arg_expr) else { return };
                let Some(body) = f.tree.child(lit, K::Block) else { return };
                if let Some(list) = f.tree.child(lit, K::ValueParameterList) {
                    let params: Vec<u32> = f.tree.children(list).collect();
                    let [param] = params[..] else { return };
                    if let Some(destr) = f.tree.child(param, K::DestructuringDeclaration) {
                        let entries: Vec<ParamTarget> = f.tree.children(destr).filter(|&c| f.tree.k(c) == K::DestructuringEntry).map(ParamTarget::Var).collect();
                        if entries.is_empty() {
                            return;
                        }
                        should_block_be_reported(cx, body, &entries, None)
                    } else {
                        let pty = cx.local_type(Local::Var(param));
                        should_block_be_reported(cx, body, &[ParamTarget::Var(param)], Some(&pty))
                    }
                } else {
                    let sig = cx.lambda_sig(arg_expr);
                    if !sig.known || sig.params.len() != 1 {
                        return;
                    }
                    let pty = sig.params[0].clone();
                    should_block_be_reported(cx, body, &[ParamTarget::It(arg_expr)], Some(&pty))
                }
            }
            K::Fun => {
                let Some(body) = body_expression(f, arg_expr) else { return };
                let params: Vec<u32> = value_params(f, arg_expr).collect();
                let [param] = params[..] else { return };
                let pty = cx.local_type(Local::Var(param));
                if f.tree.k(body) == K::Block {
                    should_block_be_reported(cx, body, &[ParamTarget::Var(param)], Some(&pty))
                } else {
                    should_stmt_be_reported(cx, body, ParamTarget::Var(param), &pty)
                }
            }
            _ => None,
        };
        if let Some(msg) = msg {
            out.node(f, n, msg);
        }
    }
}
