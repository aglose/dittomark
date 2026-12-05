//! detekt `RedundantSuspendModifier` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/RedundantSuspendModifier.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every named function that has the `suspend` modifier
//! and a body, is not `override` or `actual`, is not `open` and whose modality is not open (a
//! member of an interface that is not private is), and reports the modifier when no expression
//! under the function (its parameters' defaults, its body and everything declared or written in
//! it, nested functions, lambdas and classes included) "has a suspend call". Of the expressions
//! the compiler is asked about only some count: a call expression, a name, an operation
//! reference (`+`, `in`, an infix function's name), an indexing expression, a `for` loop and a
//! property. A call counts when it resolves, without error, to a function that is suspend (a call
//! of a value of a suspend function type is a call of its `invoke`), a name when it is
//! `kotlin.coroutines.coroutineContext`, a `for` loop when its `iterator`, `hasNext` or `next`
//! is suspend.
//!
//! The finding is the `suspend` modifier. detekt reports a function whose calls it cannot resolve
//! (an unresolved call is not a suspend call to it); this rule cannot, because the call it cannot
//! resolve may be one:
//!
//! - every call under the function must be resolved to functions none of which is suspend (a
//!   candidate for an overloaded call that is suspend makes it unknown), a value of a function type
//!   that is not a suspend type, or a local function that is not suspend;
//! - indexing, `for` loops and operators are asked for the function they mean, by the type of what
//!   they apply to when it is known, and a suspend function of the project's or of a library the
//!   file imports with the name of the operator, where it is not;
//! - a name `coroutineContext` and any construct not understood make the function unknown.
//!
//! detekt does not go into a function it visits (`visitNamedFunction` does not call `super`), so
//! a function declared inside another function's body is never looked at.

use crate::classpath::Null;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::flag;
use crate::sem::ty::{self, Ty};
use crate::sem::{Local, Sem, SigKind};
use std::collections::HashSet;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RedundantSuspendModifier",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule {
    /// The names of the project's suspend declarations, worked out when first asked.
    project: OnceLock<HashSet<Box<str>>>,
}

/// What is known of the file's functions.
struct FileInfo<'r> {
    project: &'r HashSet<Box<str>>,
    /// The names of the functions of the file that are `suspend`, wherever they are declared.
    suspend_names: HashSet<Vec<u8>>,
    /// The names of the local functions (declared in a block).
    local_funs: HashSet<Vec<u8>>,
}

fn unquote(b: &[u8]) -> &[u8] {
    if b.len() >= 2 && b[0] == b'`' && b[b.len() - 1] == b'`' {
        &b[1..b.len() - 1]
    } else {
        b
    }
}

/// The first token of a modifier list that is the given modifier keyword (not one inside an
/// annotation's arguments).
fn modifier_token(f: &KtFile, list: u32, m: Soft) -> Option<u32> {
    let tree = f.tree;
    let mut t = tree.tok_start[list as usize];
    let end = tree.tok_end[list as usize];
    let mut kids = tree.children(list);
    let mut next_kid = kids.next();
    while t < end {
        if let Some(kid) = next_kid {
            if t >= tree.tok_start[kid as usize] {
                t = tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        if f.tok(t).soft() == m {
            return Some(t);
        }
        t += 1;
    }
    None
}

impl FileInfo<'_> {
    /// Whether a function (or operator) of this name may be suspend: one of the project's, one of
    /// this file's, or one that the file's imports and package offer, or one it cannot tell.
    fn name_may_suspend(&self, cx: &mut Sem, name: &str) -> bool {
        if self.project.contains(name) || self.suspend_names.contains(name.as_bytes()) {
            return true;
        }
        let fs = cx.fs;
        let sc = cx.scan_scopes(fs, name);
        sc.unknown_explicit || sc.unknown_star || sc.levels.iter().any(|l| l.iter().any(|s| s.flags & flag::SUSPEND != 0))
    }

    /// Whether `name` applied to a value of type `t` (with `arity` arguments) is certainly not a
    /// suspend function: its members that fit say so, or, where it has none (an extension), no
    /// function of that name that may be in scope is suspend.
    ///
    /// For a type that is not known, `lenient` asks only whether any function of that name may be
    /// suspend: an operator of a library type this code cannot see is not looked for.
    fn operator_ok(&self, cx: &mut Sem, t: &Ty, name: &str, arity: usize, lenient: bool) -> bool {
        if !matches!(t, Ty::Class { .. }) {
            return lenient && !matches!(t, Ty::Param { .. }) && !self.name_may_suspend(cx, name);
        }
        let (mems, complete) = cx.members(t, name);
        if !complete {
            return false;
        }
        let fitting: Vec<_> = mems.iter().filter(|m| m.sig.kind == SigKind::Fun && m.sig.recv.is_none() && m.sig.params.len() == arity).collect();
        if fitting.is_empty() {
            return !mems.iter().any(|m| m.sig.kind != SigKind::Fun) && !self.name_may_suspend(cx, name);
        }
        fitting.iter().all(|m| m.sig.flags & flag::SUSPEND == 0)
    }
}

/// The operand expressions of an operation reference: the one whose function is meant (the
/// receiver) and how many arguments it takes, with the names of the functions it may mean.
fn operator_of(f: &KtFile, opref: u32) -> Option<(u32, usize, Vec<&'static str>)> {
    let p = f.tree.parent_of(opref)?;
    let operands: Vec<u32> = f.tree.children(p).filter(|&c| c != opref && is_expression(f.tree.k(c))).collect();
    let text = f.text(opref);
    match f.tree.k(p) {
        K::Binary => {
            let (l, r) = (*operands.first()?, *operands.get(1)?);
            let names: &[&'static str] = match text {
                b"+" => &["plus"],
                b"-" => &["minus"],
                b"*" => &["times"],
                b"/" => &["div"],
                b"%" => &["rem"],
                b".." => &["rangeTo"],
                b"..<" => &["rangeUntil"],
                b"<" | b">" | b"<=" | b">=" => &["compareTo"],
                b"+=" => &["plusAssign", "plus"],
                b"-=" => &["minusAssign", "minus"],
                b"*=" => &["timesAssign", "times"],
                b"/=" => &["divAssign", "div"],
                b"%=" => &["remAssign", "rem"],
                b"in" | b"!in" => return Some((r, 1, vec!["contains"])),
                // Not a call of a function that can be suspend.
                b"==" | b"!=" | b"===" | b"!==" | b"&&" | b"||" | b"?:" | b"=" | b"?." | b"." | b"as" | b"as?" | b"is" | b"!is" | b"->" => return None,
                // An infix function's name.
                _ => return Some((l, 1, vec![])),
            };
            Some((l, 1, names.to_vec()))
        }
        K::Prefix | K::Postfix => {
            let e = *operands.first()?;
            let names: &[&'static str] = match (f.tree.k(p), text) {
                (_, b"++") => &["inc"],
                (_, b"--") => &["dec"],
                (K::Prefix, b"-") => &["unaryMinus"],
                (K::Prefix, b"+") => &["unaryPlus"],
                (K::Prefix, b"!") => &["not"],
                _ => return None,
            };
            Some((e, 0, names.to_vec()))
        }
        K::WhenConditionInRange => {
            let e = *operands.first()?;
            Some((e, 1, vec!["contains"]))
        }
        _ => None,
    }
}

/// Whether the call of a function-typed value or of a local function (`block()`, `local()`) is
/// certainly not a suspend call.
fn invoke_ok(cx: &mut Sem, info: &FileInfo, call: u32, name: &[u8]) -> bool {
    if info.suspend_names.contains(name) {
        return false;
    }
    if info.local_funs.contains(name) {
        return true;
    }
    if cx.call_receiver(call).is_some() {
        return false;
    }
    let plain = |t: &Ty| matches!(t, Ty::Class { suspend_fn: false, null: Null::NotNull | Null::Nullable, .. }) && ty::fn_parts(t).is_some();
    match cx.resolve_value(call, name) {
        Val::Local(Local::Fun(_)) => true,
        Val::Local(Local::Class(_) | Local::Field) => false,
        Val::Local(l) => {
            let t = cx.local_type(l);
            plain(&t)
        }
        Val::Member(m) => plain(&ty::subst(&m.sig.ret, &m.env)),
        Val::Top(sigs) => !sigs.is_empty() && sigs.iter().all(|s| s.kind == SigKind::Prop && plain(&s.ret)),
        _ => false,
    }
}

/// Whether the call is certainly not a suspend call.
fn call_ok(cx: &mut Sem, info: &FileInfo, call: u32) -> bool {
    let f = cx.f;
    let Some(name) = callee_name(f, call) else { return false };
    // `block.invoke()` of a suspend function type: the type's `invoke` is not marked suspend.
    if let Some(recv) = cx.call_receiver(call) {
        if matches!(cx.type_of(recv), Ty::Class { suspend_fn: true, .. }) {
            return false;
        }
    }
    let Ok(cands) = cx.call_cands(call) else { return false };
    if cands.is_empty() {
        return false;
    }
    for c in &cands {
        if c.sig.flags & flag::SUSPEND != 0 {
            return false;
        }
        if c.sig.kind == SigKind::Fun && c.sig.owner.is_empty() && !invoke_ok(cx, info, call, unquote(name)) {
            return false;
        }
    }
    true
}

/// Whether an indexing expression is certainly not a call of a suspend function.
fn index_ok(cx: &mut Sem, info: &FileInfo, access: u32) -> bool {
    let f = cx.f;
    let Some(array) = f.tree.first_child(access) else { return false };
    let Some(indices) = f.tree.child(access, K::Indices) else { return false };
    let n = f.tree.children(indices).count();
    let (mut read, mut write) = (true, false);
    if let Some(p) = f.tree.parent_of(access) {
        if matches!(f.tree.k(p), K::Binary) && f.tree.first_child(p) == Some(access) {
            match f.op_kind(p) {
                T::Eq => (read, write) = (false, true),
                T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq => (read, write) = (true, true),
                _ => {}
            }
        } else if matches!(f.tree.k(p), K::Prefix | K::Postfix) && matches!(f.op_kind(p), T::PlusPlus | T::MinusMinus) {
            write = true;
        }
    }
    let t = cx.type_of(array);
    (!read || info.operator_ok(cx, &t, "get", n, false)) && (!write || info.operator_ok(cx, &t, "set", n + 1, false))
}

/// Whether a `for` loop is certainly not suspending: its `iterator`, `hasNext` and `next`.
fn for_ok(cx: &mut Sem, info: &FileInfo, lp: u32) -> bool {
    let f = cx.f;
    let Some(range) = f.tree.child(lp, K::LoopRange).and_then(|r| f.tree.first_child(r)) else { return false };
    let t = cx.type_of(range);
    let Ty::Class { fq, .. } = &t else { return false };
    // The extensions of the standard library that make a map or a text iterable are not suspend.
    let ext = matches!(cx.as_super(&ty::cls(fq), "kotlin.collections.Map"), Ok(Some(_))) || matches!(cx.as_super(&ty::cls(fq), "kotlin.CharSequence"), Ok(Some(_)));
    if ext {
        return !info.suspend_names.contains(&b"iterator"[..]) && !info.project.contains("iterator");
    }
    let (mems, complete) = cx.members(&t, "iterator");
    if !complete {
        return false;
    }
    let its: Vec<_> = mems.iter().filter(|m| m.sig.kind == SigKind::Fun && m.sig.recv.is_none() && m.sig.params.is_empty()).collect();
    if its.is_empty() || its.iter().any(|m| m.sig.flags & flag::SUSPEND != 0) {
        return false;
    }
    let mut ret: Option<Ty> = None;
    for m in &its {
        let r = ty::subst(&m.sig.ret, &m.env);
        match &ret {
            None => ret = Some(r),
            Some(p) if *p == r => {}
            Some(_) => return false,
        }
    }
    let Some(it) = ret else { return false };
    if !matches!(it, Ty::Class { .. }) {
        return false;
    }
    for name in ["hasNext", "next"] {
        let (mems, complete) = cx.members(&it, name);
        let fits: Vec<_> = mems.iter().filter(|m| m.sig.kind == SigKind::Fun && m.sig.params.is_empty()).collect();
        if !complete || fits.is_empty() || fits.iter().any(|m| m.sig.flags & flag::SUSPEND != 0) {
            return false;
        }
    }
    true
}

/// Whether nothing under the function is, or may be, a suspend call.
fn all_ok(cx: &mut Sem, info: &FileInfo, fun: u32) -> bool {
    let f = cx.f;
    for r in fun + 1..f.tree.end[fun as usize] {
        let ok = match f.tree.k(r) {
            K::Call => call_ok(cx, info, r),
            K::NameRef => unquote(f.text(r)) != b"coroutineContext",
            K::ArrayAccess => index_ok(cx, info, r),
            K::For => for_ok(cx, info, r),
            K::PropertyDelegate => ["getValue", "setValue", "provideDelegate"].iter().all(|n| !info.name_may_suspend(cx, n)),
            K::OperationRef => match operator_of(f, r) {
                None => true,
                Some((recv, arity, names)) if names.is_empty() => {
                    // An infix function: its name is the operation reference's.
                    let name = String::from_utf8_lossy(unquote(f.text(r))).to_string();
                    let t = cx.type_of(recv);
                    let stdlib = matches!(name.as_str(), "to" | "until" | "downTo" | "step" | "shl" | "shr" | "ushr" | "and" | "or" | "xor" | "zip");
                    info.operator_ok(cx, &t, &name, arity, stdlib)
                }
                Some((recv, arity, names)) => {
                    let t = cx.type_of(recv);
                    names.iter().all(|n| info.operator_ok(cx, &t, n, arity, true))
                }
            },
            _ => true,
        };
        if !ok {
            return false;
        }
    }
    true
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        // detekt's `visitNamedFunction` does not visit what is inside the function it is given:
        // a function declared in another function's body, in a local class or lambda there
        // included, is never looked at.
        let nested = |n: u32| {
            let mut p = f.tree.parent_of(n);
            while let Some(a) = p {
                if f.tree.k(a) == K::Fun && f.name(a).is_some() {
                    return true;
                }
                p = f.tree.parent_of(a);
            }
            false
        };
        let funs: Vec<u32> = (0..f.tree.len()).filter(|&n| f.tree.k(n) == K::Fun && f.name(n).is_some() && f.has_modifier(n, Soft::Suspend) && !nested(n)).collect();
        if funs.is_empty() {
            return;
        }
        let project = self.project.get_or_init(|| {
            let mut names = HashSet::new();
            for file in &cx.w.files {
                for d in &file.decls {
                    if d.flags & flag::SUSPEND != 0 {
                        names.insert(d.name.clone());
                    }
                }
            }
            names
        });
        let mut info = FileInfo { project, suspend_names: HashSet::new(), local_funs: HashSet::new() };
        for n in 0..f.tree.len() {
            if f.tree.k(n) != K::Fun {
                continue;
            }
            let Some(name) = f.name(n) else { continue };
            if f.has_modifier(n, Soft::Suspend) {
                info.suspend_names.insert(unquote(name).to_vec());
            }
            if f.tree.parent_of(n).is_some_and(|p| !matches!(f.tree.k(p), K::File | K::ClassBody)) {
                info.local_funs.insert(unquote(name).to_vec());
            }
        }
        for fun in funs {
            let Some(list) = f.tree.child(fun, K::ModifierList) else { continue };
            let Some(suspend) = modifier_token(f, list, Soft::Suspend) else { continue };
            if body_block(f, fun).is_none() && body_expression(f, fun).is_none() {
                continue;
            }
            if f.has_modifier(fun, Soft::Override) || f.has_modifier(fun, Soft::Actual) || f.has_modifier(fun, Soft::Open) {
                continue;
            }
            // A member of an interface is open, unless it is private.
            let in_interface = f.tree.parent_of(fun).filter(|&b| f.tree.k(b) == K::ClassBody).and_then(|b| f.tree.parent_of(b)).is_some_and(|c| f.tree.k(c) == K::Class && is_interface(f, c));
            if in_interface && !f.has_modifier(fun, Soft::Private) {
                continue;
            }
            if !all_ok(cx, &info, fun) {
                continue;
            }
            out.tok(f, fun, suspend, "Function has redundant `suspend` modifier.");
        }
    }
}
