//! detekt `SleepInsteadOfDelay` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/SleepInsteadOfDelay.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression and every callable reference
//! and reports the ones that mean `java.lang.Thread.sleep` (any of its overloads; a callable
//! reference only as a value argument, `Thread::sleep`), when the nearest of the following
//! around it says that suspending is allowed there. Walking up from the expression, the first
//! of these that qualifies decides, whatever is further out:
//!
//! - a function (a named or an anonymous one): it qualifies, and suspending is allowed when it is
//!   `suspend`;
//! - a value argument: it qualifies when the call it is an argument of resolves to one function,
//!   which is not inline or whose parameter for the argument is `noinline` or `crossinline`;
//!   suspending is allowed when that parameter's type is a suspend function type. A call that does
//!   not resolve does not qualify, and the walk goes on;
//! - a lambda that is, with no argument between, inside a property: it qualifies, and suspending is
//!   allowed when the property's type is a suspend function type.
//!
//! The questions for the resolver are, then: which function a call is (`Thread.sleep`, or not),
//! whether a call's function is inline, and the type of the parameter an argument goes to. Where
//! one cannot be answered, the rule says nothing. Whether a project function is inline, and its
//! parameters `noinline` or `crossinline`, is read from its declaration; for a function of a
//! library the class files say whether it is inline but not which parameters are `noinline` or
//! `crossinline`, so an inline function of the standard library is looked through only when it is
//! on a list of those known to have none.

use crate::classpath::{self as cp, Callable};
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclId};
use crate::sem::ty::{self, Ty};
use crate::sem::infer::{Cand, Qual};
use crate::sem::{Cls, SParam, Sem, Sig, SigKind};
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SleepInsteadOfDelay",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "This use of Thread.sleep() inside a suspend function should be replaced by delay().";
const THREAD: &str = "java.lang.Thread";

/// The inline functions of the standard library none of whose function parameters is `noinline`
/// or `crossinline`: a lambda passed to one of them runs in the caller.
const PLAIN_INLINE: &[&str] = &[
    "let", "run", "with", "apply", "also", "takeIf", "takeUnless", "repeat", "use", "synchronized", "map", "mapIndexed", "mapNotNull", "flatMap", "filter", "filterNot", "forEach", "forEachIndexed", "onEach", "any", "all", "none", "count", "fold", "reduce", "first", "firstOrNull", "last", "lastOrNull", "find", "findLast",
    "sumOf", "runCatching", "getOrElse", "onSuccess", "onFailure", "buildString", "buildList", "groupBy", "associate", "associateBy", "partition", "takeWhile", "dropWhile", "mapValues", "mapKeys", "getOrPut", "maxByOrNull", "minByOrNull", "maxBy", "minBy", "maxOf", "minOf", "sumBy", "zip", "associateWith", "indexOfFirst", "indexOfLast", "runningFold", "runningReduce", "flatMapIndexed", "onEachIndexed", "ifEmpty", "ifBlank", "mapIndexedNotNull", "filterIndexed", "foldIndexed", "reduceOrNull", "firstNotNullOf", "List", "MutableList",
];
const PLAIN_PACKAGES: &[&str] = &["kotlin", "kotlin.collections", "kotlin.text", "kotlin.io", "kotlin.sequences"];

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

/// Whether the candidates are all `java.lang.Thread.sleep`: yes, no, or unknown.
fn all_sleep(cands: &[Cand]) -> Option<bool> {
    let sleeps = cands.iter().filter(|c| &*c.sig.owner == THREAD && &*c.sig.name == "sleep" && c.sig.flags & flag::STATIC != 0).count();
    if cands.is_empty() {
        None
    } else if sleeps == cands.len() {
        Some(true)
    } else if sleeps == 0 {
        Some(false)
    } else {
        None
    }
}

/// The library's own description of a function: the one with this signature.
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

/// What a project function's declaration says: whether it is `inline`, and for each parameter
/// whether it is `noinline` or `crossinline`.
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
    if node as usize >= ws.tree.len() as usize || ws.tree.k(node) != K::Fun {
        return None;
    }
    Some(read(&f))
}

/// Whether the argument is the one the candidate's parameter `index` takes, and which parameter
/// that is.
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

/// `isSuspendFunctionType` of a type: `None` where it cannot be told.
fn is_suspend_type(t: &Ty) -> Option<bool> {
    match t {
        Ty::Class { suspend_fn, fq, .. } => Some(*suspend_fn || fq.starts_with("kotlin.coroutines.SuspendFunction")),
        _ => None,
    }
}

/// What a value argument decides: `Some(None)` it does not qualify (the walk goes on),
/// `Some(Some(allowed))` it qualifies and suspending is (not) allowed, `None` unknown. For a
/// callable reference argument `want_long` is also asked whether the parameter's type is a
/// function of one `Long`.
fn argument(cx: &mut Sem, arg: u32, want_long: bool) -> Option<Option<bool>> {
    let f = cx.f;
    let call = if f.tree.k(arg) == K::LambdaArgument {
        f.tree.parent_of(arg)?
    } else {
        let list = f.tree.parent_of(arg).filter(|&l| f.tree.k(l) == K::ValueArgumentList)?;
        f.tree.parent_of(list)?
    };
    if f.tree.k(call) != K::Call {
        return None;
    }
    let cands = cx.call_cands(call).ok()?;
    if cands.is_empty() {
        return None;
    }
    let mut decided: Option<Option<bool>> = None;
    for c in &cands {
        let one: Option<bool> = match c.sig.kind {
            // Not a `KaNamedFunctionSymbol`.
            SigKind::Ctor => {
                if decided.is_some_and(|d| d.is_some()) {
                    return None;
                }
                decided.get_or_insert(None);
                continue;
            }
            SigKind::Prop => return None,
            SigKind::Fun => {
                let idx = param_index(f, arg, &c.sig.params)?;
                let pt = ty::subst(&c.sig.params[idx].ty, &c.env);
                if want_long {
                    let ok = ty::fn_parts(&pt).is_some_and(|(r, ps, _)| r.is_none() && ps.len() == 1 && ty::is_class(ps[0], "kotlin.Long"));
                    if !ok {
                        return None;
                    }
                }
                // Does it qualify?
                let nearest = if c.sig.owner.is_empty() {
                    // A local function or a value of a function type.
                    true
                } else if let Some(id) = c.sig.decl {
                    let (inline, flags) = project_inline(cx, id)?;
                    !inline || flags.get(idx).copied()?
                } else {
                    let lib = lib_callable(cx, &c.sig)?;
                    if lib.flags & cp::callable_flags::INLINE == 0 {
                        true
                    } else if &*c.sig.owner == "kotlin" && &*c.sig.name == "suspend" {
                        // `inline fun <R> suspend(noinline block: suspend () -> R)`.
                        true
                    } else if PLAIN_PACKAGES.contains(&&*c.sig.owner) && PLAIN_INLINE.contains(&&*c.sig.name) {
                        false
                    } else {
                        return None;
                    }
                };
                if nearest {
                    Some(is_suspend_type(&pt)?)
                } else {
                    None
                }
            }
        };
        match decided {
            None => decided = Some(one),
            Some(d) if d == one => {}
            Some(_) => return None,
        }
    }
    decided
}

/// Whether suspending is allowed where `n` is, by the nearest qualifying ancestor: `None` when
/// that cannot be told.
fn suspend_allowed(cx: &mut Sem, n: u32, want_long: bool) -> Option<bool> {
    let f = cx.f;
    let mut a = f.tree.parent_of(n);
    while let Some(x) = a {
        match f.tree.k(x) {
            K::Fun => return Some(f.has_modifier(x, Soft::Suspend)),
            K::Lambda => {
                // A property around it, with no argument in between.
                let mut q = f.tree.parent_of(x);
                while let Some(y) = q {
                    match f.tree.k(y) {
                        K::ValueArgument | K::LambdaArgument => break,
                        K::Property => {
                            let t = match declared_type(f, y) {
                                Some(t) => cx.type_of_ref(t),
                                None => match initializer(f, y) {
                                    Some(e) => cx.type_of(e),
                                    None => return None,
                                },
                            };
                            return is_suspend_type(&t);
                        }
                        _ => {}
                    }
                    q = f.tree.parent_of(y);
                }
            }
            K::ValueArgument | K::LambdaArgument => {
                // For the reference itself `want_long` is asked once, of the nearest argument.
                match argument(cx, x, want_long && f.tree.parent_of(n) == Some(x))? {
                    Some(allowed) => return Some(allowed),
                    None => {}
                }
            }
            _ => {}
        }
        a = f.tree.parent_of(x);
    }
    Some(false)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::CallableRef]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let is_ref = f.tree.k(n) == K::CallableRef;
        if is_ref {
            // Only as a value argument.
            if !f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::ValueArgument) {
                return;
            }
            let Some(name) = f.tree.last_child(n).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
            if unquote(f.text(name)) != b"sleep" {
                return;
            }
            // `Thread::sleep`, `java.lang.Thread::sleep`: the left side is the class.
            let Some(lhs) = f.tree.first_child(n).filter(|&c| c != name) else { return };
            match cx.qualifier(lhs) {
                Qual::Class(c) if *c == *THREAD => {}
                _ => return,
            }
        } else {
            let Some(name) = callee_name(f, n) else { return };
            if unquote(name) != b"sleep" {
                return;
            }
            let Ok(cands) = cx.call_cands(n) else { return };
            if all_sleep(&cands) != Some(true) {
                return;
            }
        }
        if suspend_allowed(cx, n, is_ref) == Some(true) {
            out.node(f, n, MESSAGE);
        }
    }
}
