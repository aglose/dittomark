//! detekt `SuspendFunSwallowedCancellation` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/SuspendFunSwallowedCancellation.kt
//! Default options: {}

use crate::classpath::{self as cp, Callable};
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::{flag, DeclId};
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Local, SParam, Sem, Sig, SigKind};
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SuspendFunSwallowedCancellation",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const RUN_CATCHING_MSG: &str = "The `runCatching` has suspend call inside. You should either use specific `try-catch` only catching exception that you are expecting or rethrow the `CancellationException` if already caught.";
const TRY_CATCH_MSG: &str = "You should always catch and re-throw CancellationExceptions in a try block from a suspending function. The exception should be re-thrown immediately after catching it - it's intended to completely kill any running jobs in your coroutine.";

const PLAIN_INLINE: &[&str] = &[
    "let", "run", "with", "apply", "also", "takeIf", "takeUnless", "repeat", "use", "synchronized", "map", "mapIndexed", "mapNotNull", "flatMap", "filter", "filterNot", "forEach", "forEachIndexed", "onEach", "any", "all", "none", "count", "fold", "reduce", "first", "firstOrNull", "last", "lastOrNull", "find", "findLast",
    "sumOf", "getOrElse", "onSuccess", "onFailure", "buildString", "buildList", "groupBy", "associate", "associateBy", "partition", "takeWhile", "dropWhile", "mapValues", "mapKeys", "getOrPut", "maxByOrNull", "minByOrNull", "maxBy", "minBy", "maxOf", "minOf", "sumBy", "zip", "associateWith", "indexOfFirst", "indexOfLast", "runningFold", "runningReduce", "flatMapIndexed", "onEachIndexed", "ifEmpty", "ifBlank", "mapIndexedNotNull", "filterIndexed", "foldIndexed", "reduceOrNull", "firstNotNullOf", "List", "MutableList",
];
const PLAIN_PACKAGES: &[&str] = &["kotlin", "kotlin.collections", "kotlin.text", "kotlin.io", "kotlin.sequences"];

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

fn is_run_catching_cand(c: &crate::sem::infer::Cand) -> bool {
    c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin" && &*c.sig.name == "runCatching"
}

fn lib_callable(cx: &mut Sem, sig: &Sig) -> Option<Callable> {
    let same = |c: &Callable| {
        c.kind == cp::CallableKind::Fun
            && *c.name == *sig.name
            && c.receiver == sig.recv
            && c.params.len() == sig.params.len()
            && c.params.iter().zip(&sig.params).all(|(a, b)| a.ty == b.ty)
    };
    if sig.member {
        match cx.class(&sig.owner)? {
            Cls::Lib(l) => l.members.iter().find(|c| same(c)).cloned(),
            Cls::Proj(_) => None,
        }
    } else {
        let all: Arc<[Callable]> = cx.w.cp.callables(&sig.owner, &sig.name);
        all.iter().find(|c| same(c)).cloned()
    }
}

fn project_inline(cx: &Sem, id: DeclId) -> Option<(bool, Vec<bool>)> {
    let fsd = &cx.w.files[id.0 as usize];
    let node = fsd.decls[id.1 as usize].node;
    let read = |f: &KtFile| -> (bool, Vec<bool>) { (f.has_modifier(node, Soft::Inline), value_params(f, node).map(|p| f.has_modifier(p, Soft::Noinline) || f.has_modifier(p, Soft::Crossinline)).collect()) };
    if fsd.file == cx.fs.file {
        return Some(read(cx.f));
    }
    if fsd.src.is_empty() {
        return None;
    }
    let mut ws = KtWorkspace::default();
    ws.parse(&fsd.src);
    let f = KtFile::new("", &fsd.src, &ws.lexed, &ws.tree);
    if node >= ws.tree.len() || ws.tree.k(node) != K::Fun {
        return None;
    }
    Some(read(&f))
}

fn param_index(f: &KtFile, arg: u32, params: &[SParam]) -> Option<usize> {
    let n = params.len();
    if f.tree.k(arg) == K::LambdaArgument {
        return match params.last() {
            Some(p) if !p.vararg => Some(n - 1),
            _ => None,
        };
    }
    if let Some(name) = f.tree.child(arg, K::ValueArgumentName) {
        let name = unquote(f.text(name));
        return params.iter().position(|p| p.name.as_bytes() == name);
    }
    let list = f.tree.parent_of(arg)?;
    let before = f.tree.children(list).take_while(|&a| a != arg).filter(|&a| f.tree.k(a) == K::ValueArgument && f.tree.child(a, K::ValueArgumentName).is_none()).count();
    if params.iter().take(before).any(|p| p.vararg) {
        return None;
    }
    if before < n {
        Some(before)
    } else if params.last().is_some_and(|p| p.vararg) {
        Some(n - 1)
    } else {
        None
    }
}

fn should_traverse_inside_impl(cx: &mut Sem, elem: u32) -> bool {
    let f = cx.f;
    match f.tree.k(elem) {
        K::Call => {
            let Ok(cands) = cx.call_cands(elem) else { return false };
            if cands.is_empty() {
                return false;
            }
            for c in &cands {
                if c.sig.kind != SigKind::Fun || is_run_catching_cand(c) {
                    return false;
                }
                let is_inline = if let Some(id) = c.sig.decl {
                    project_inline(cx, id).is_some_and(|(inl, _)| inl)
                } else {
                    lib_callable(cx, &c.sig).is_some_and(|l| l.flags & cp::callable_flags::INLINE != 0)
                };
                if !is_inline {
                    return false;
                }
            }
            true
        }
        K::ValueArgument | K::LambdaArgument => {
            let call = if f.tree.k(elem) == K::LambdaArgument {
                f.tree.parent_of(elem)
            } else {
                f.tree.parent_of(elem).and_then(|l| f.tree.parent_of(l))
            };
            let Some(call) = call.filter(|&c| f.tree.k(c) == K::Call) else { return false };
            let Ok(cands) = cx.call_cands(call) else { return false };
            if cands.is_empty() {
                return false;
            }
            for c in &cands {
                if c.sig.kind != SigKind::Fun {
                    return false;
                }
                let Some(idx) = param_index(f, elem, &c.sig.params) else { return false };
                let ok = if let Some(id) = c.sig.decl {
                    let Some((_, flags)) = project_inline(cx, id) else { return false };
                    !flags.get(idx).copied().unwrap_or(true)
                } else if is_run_catching_cand(c) {
                    true
                } else if PLAIN_PACKAGES.contains(&&*c.sig.owner) && PLAIN_INLINE.contains(&&*c.sig.name) {
                    true
                } else {
                    let Some(lib) = lib_callable(cx, &c.sig) else { return false };
                    lib.flags & cp::callable_flags::INLINE_MIXED == 0
                };
                if !ok {
                    return false;
                }
            }
            true
        }
        _ => true,
    }
}

fn is_suspend_call_expr(cx: &mut Sem, n: u32) -> bool {
    let f = cx.f;
    match f.tree.k(n) {
        K::Call => {
            let Ok(cands) = cx.call_cands(n) else { return false };
            !cands.is_empty() && cands.iter().all(|c| c.sig.kind == SigKind::Fun && c.sig.flags & flag::SUSPEND != 0)
        }
        K::NameRef => {
            if f.tree.parent_of(n).is_some_and(|p| matches!(f.tree.k(p), K::UserType | K::ValueArgumentName | K::CallableRef | K::ClassLiteral | K::LabelQualifier)) {
                return false;
            }
            if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::Call && f.tree.first_child(p) == Some(n)) {
                return false;
            }
            if unquote(f.text(n)) != b"coroutineContext" {
                return false;
            }
            match cx.resolve_value(n, b"coroutineContext") {
                Val::Top(sigs) => !sigs.is_empty() && sigs.iter().all(|s| &*s.owner == "kotlin.coroutines" && &*s.name == "coroutineContext"),
                _ => false,
            }
        }
        K::Block => has_suspend_calls_in_subtree(cx, n, Some(n)),
        _ => false,
    }
}

fn has_suspend_calls_in_subtree(cx: &mut Sem, root: u32, skip_self: Option<u32>) -> bool {
    let f = cx.f;
    let kids: Vec<u32> = f.tree.children(root).collect();
    for node in kids {
        if is_expression(f.tree.k(node)) && skip_self != Some(node) && is_suspend_call_expr(cx, node) {
            return true;
        }
        if skip_self != Some(node) && !should_traverse_inside_impl(cx, node) {
            continue;
        }
        if has_suspend_calls_in_subtree(cx, node, None) {
            return true;
        }
    }
    false
}

fn is_parent_fn_suspend(cx: &mut Sem, try_node: u32) -> bool {
    let f = cx.f;
    let Some(fn_node) = f.tree.ancestor(try_node, &[K::Fun, K::FunctionLiteral]) else { return false };
    match f.tree.k(fn_node) {
        K::Fun => f.has_modifier(fn_node, Soft::Suspend),
        K::FunctionLiteral => {
            let Some(lambda) = f.tree.parent_of(fn_node).filter(|&l| f.tree.k(l) == K::Lambda) else { return false };
            if matches!(cx.expected_type(lambda), Ok(Some(Ty::Class { suspend_fn: true, .. }))) {
                return true;
            }
            let Some(la) = f.tree.parent_of(lambda).filter(|&p| f.tree.k(p) == K::LambdaArgument) else { return false };
            let Some(call) = f.tree.parent_of(la).filter(|&c| f.tree.k(c) == K::Call) else { return false };
            let Ok(cands) = cx.call_cands(call) else { return false };
            !cands.is_empty()
                && cands.iter().all(|c| {
                    c.sig.kind == SigKind::Fun
                        && c.sig
                            .params
                            .last()
                            .is_some_and(|p| matches!(ty::subst(&p.ty, &c.env), Ty::Class { suspend_fn: true, .. }))
                })
        }
        _ => false,
    }
}

fn cancellation_exception_fq(cx: &Sem) -> Option<String> {
    if !cx.w.has_cp {
        return None;
    }
    let ty = cx.w.cp.typealias("kotlinx.coroutines.CancellationException")?;
    ty::fq_of(&ty).map(str::to_string)
}

fn is_cancellation_exception_or_super(cx: &mut Sem, param: u32, ce_fq: &str) -> bool {
    let f = cx.f;
    let Some(tr) = declared_type(f, param) else { return false };
    let param_ty = cx.type_of_ref(tr);
    let Ty::Class { fq: param_fq, .. } = param_ty else { return false };
    let ce_ty = ty::cls(ce_fq);
    matches!(cx.as_super(&ce_ty, &param_fq), Ok(Some(_)))
}

fn exception_was_rethrown(cx: &mut Sem, catch_node: u32, param: u32) -> bool {
    let f = cx.f;
    let Some(body) = f.tree.child(catch_node, K::Block) else { return false };
    // `PsiTreeUtil.getChildrenOfType(catchBody, KtThrowExpression::class.java).firstOrNull()`
    let Some(throw_expr) = f.tree.children(body).find(|&c| f.tree.k(c) == K::Throw) else { return false };
    let Some(thrown) = f.tree.first_child(throw_expr).filter(|&c| f.tree.k(c) == K::NameRef) else { return false };
    let name = unquote(f.text(thrown));
    match cx.resolve_value(thrown, name) {
        Val::Local(Local::Var(v)) => v == param,
        _ => false,
    }
}

fn does_anything_else_before_rethrowing(f: &KtFile, catch_node: u32) -> bool {
    let Some(body) = f.tree.child(catch_node, K::Block) else { return true };
    // `collectDescendantsOfType<KtElement>()` collects in post-order!
    // In `catch (e: Exception) { throw e }`, post-order visits `e` (NameRef) then `throw e` (Throw).
    fn collect_postorder(f: &KtFile, node: u32, out: &mut Vec<K>) {
        for c in f.tree.children(node) {
            collect_postorder(f, c, out);
            let k = f.tree.k(c);
            if k != K::Name {
                out.push(k);
            }
        }
    }
    let mut kinds = Vec::new();
    collect_postorder(f, body, &mut kinds);
    !(kinds.first() == Some(&K::NameRef) && kinds.get(1) == Some(&K::Throw))
}

fn exception_checked_and_ensure_active(cx: &mut Sem, catch_node: u32, param: u32, ce_fq: &str) -> bool {
    let f = cx.f;
    let Some(body) = f.tree.child(catch_node, K::Block) else { return false };
    let Some(if_expr) = f.tree.first_child(body).filter(|&c| f.tree.k(c) == K::If) else { return false };
    let Some(cond) = f.tree.child(if_expr, K::Condition).and_then(|c| f.tree.first_child(c)) else { return false };
    if f.tree.k(cond) != K::IsExpr || f.op_kind(cond) != T::Is {
        return false;
    }
    let Some(lhs) = f.tree.first_child(cond).filter(|&c| f.tree.k(c) == K::NameRef) else { return false };
    let Some(param_name) = f.name(param) else { return false };
    if unquote(f.text(lhs)) != unquote(param_name) {
        return false;
    }
    let Some(tr) = f.tree.child(cond, K::TypeReference) else { return false };
    let ty = cx.type_of_ref(tr);
    if ty::fq_of(&ty) != Some(ce_fq) {
        return false;
    }
    let Some(then_expr) = f.tree.child(if_expr, K::Then).and_then(|t| f.tree.first_child(t)) else { return false };
    if f.tree.k(then_expr) != K::DotQualified {
        return false;
    }
    let Some((recv, sel)) = qualified_parts(f, then_expr) else { return false };
    f.text(recv) == b"currentCoroutineContext()" && f.text(sel) == b"ensureActive()"
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Try]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.k(n) == K::Call {
            if callee_name(f, n).map(unquote) != Some(b"runCatching") {
                return;
            }
            let Ok(cands) = cx.call_cands(n) else { return };
            if cands.is_empty() || !cands.iter().all(is_run_catching_cand) {
                return;
            }
            if has_suspend_calls_in_subtree(cx, n, Some(n)) {
                let target = f.tree.first_child(n).unwrap_or(n);
                out.node(f, target, RUN_CATCHING_MSG);
            }
            return;
        }
        // `K::Try`
        if !is_parent_fn_suspend(cx, n) {
            return;
        }
        let Some(try_block) = f.tree.first_child(n).filter(|&b| f.tree.k(b) == K::Block) else { return };
        if !has_suspend_calls_in_subtree(cx, try_block, Some(try_block)) {
            return;
        }
        let Some(ce_fq) = cancellation_exception_fq(cx) else { return };
        for catch_node in f.tree.children(n) {
            if f.tree.k(catch_node) != K::Catch {
                continue;
            }
            let Some(param) = f.tree.child(catch_node, K::ValueParameterList).and_then(|l| f.tree.first_child(l)) else { continue };
            if !is_cancellation_exception_or_super(cx, param, &ce_fq) {
                continue;
            }
            let rethrown_cleanly = exception_was_rethrown(cx, catch_node, param) && !does_anything_else_before_rethrowing(f, catch_node);
            if !rethrown_cleanly && !exception_checked_and_ensure_active(cx, catch_node, param, &ce_fq) {
                out.node(f, catch_node, TRY_CATCH_MSG);
            }
            return;
        }
    }
}
