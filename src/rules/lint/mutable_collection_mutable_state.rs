//! androidx Compose runtime lint's `MutableCollectionMutableStateDetector`.
//!
//! Source: https://github.com/androidx/androidx/blob/androidx-main/compose/runtime/runtime-lint/src/main/java/androidx/compose/runtime/lint/MutableCollectionMutableStateDetector.kt
//! Issues:
//! - MutableCollectionMutableState: Creating a MutableState object with a mutable collection type
//!   (kotlin-semantic)
//!
//! A call of the runtime's `mutableStateOf` whose `T` (the type argument of the call's type
//! `MutableState<T>`, as the compiler infers it, expected type included) is a mutable
//! collection: the class, or failing that its supertypes, checked in lint's order: a Guava
//! `com.google.common.collect.Immutable…` (no), `kotlin.collections.MutableCollection` /
//! `MutableMap` (yes), `kotlin.collections.Collection` / `Map` (no), `java.util.Collection` /
//! `Map` (yes). Java's collections are read as Kotlin's mutable ones, as lint's
//! `lowerBoundIfFlexible` does. Reported at the callee's name.
//!
//! `T` is known when the resolver infers it (a type argument written at the call, a value
//! whose type is known with no expected type or a written one), and when nothing outside the
//! call constrains it (`compose_runtime::unconstrained`: a statement, a receiver, the
//! initializer or delegate of a property without a written type, the result of `remember { }`
//! and the like, the expression body of a getter without a written type), or only bounds it from
//! above: the delegate of a `val` with a written type (only `getValue` constrains `T`), or a
//! written expected type `Any` or `State<X>` (`out`). The compiler then picks the value's type
//! (measured: `val s: State<List<Int>> = mutableStateOf(mutableListOf())` is reported, a `var`
//! delegate with a written type is not).
//!
//! Not reported (lint does report them; unknown is silent):
//! - a `T` that is a type parameter bounded by a mutable collection (`fun <T : MutableList<Int>>
//!   f(x: T) = mutableStateOf(x)`): lint reads the bound among the supertypes;
//! - a call whose `T` a generic callee's parameter, or a lambda's result, decides
//!   (`takesAny(mutableStateOf(…))`, `run { mutableStateOf(…) }`, `list.map { mutableStateOf(…) }`,
//!   `val l = { mutableStateOf(…) }`, `by lazy { mutableStateOf(…) }`, a lambda whose function type
//!   is written) where the resolver cannot tell.

use super::compose_runtime::{call_expression, unconstrained};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};

pub const IMPLEMENTED: bool = true;

pub static MUTABLE_COLLECTION_MUTABLE_STATE: RuleMeta = RuleMeta {
    id: "MutableCollectionMutableState",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MUTABLE_COLLECTION_MUTABLE_STATE];

pub static UNPORTED: &[(&str, &str)] = &[];

const NAME: &[u8] = b"mutableStateOf";
const RUNTIME: &str = "androidx.compose.runtime";
const GUAVA_IMMUTABLE: &str = "com.google.common.collect.Immutable";
const KOTLIN_MUTABLE: &[&str] = &["kotlin.collections.MutableCollection", "kotlin.collections.MutableMap"];
const KOTLIN_READ_ONLY: &[&str] = &["kotlin.collections.Collection", "kotlin.collections.Map"];
const JAVA_MUTABLE: &[&str] = &["java.util.Collection", "java.util.Map"];

#[derive(Default)]
pub struct Check;

/// lint's `isMutableCollection` for the class `fq`: `None` when its supertypes are not all known.
fn is_mutable_collection(cx: &mut Typed, fq: &str) -> Option<bool> {
    // `this` first, then the supertypes, each in the same order.
    let own = |q: &str| -> Option<bool> {
        if q.starts_with(GUAVA_IMMUTABLE) {
            Some(false)
        } else if KOTLIN_MUTABLE.contains(&q) {
            Some(true)
        } else if KOTLIN_READ_ONLY.contains(&q) {
            Some(false)
        } else if JAVA_MUTABLE.contains(&q) {
            Some(true)
        } else {
            None
        }
    };
    if let Some(b) = own(fq) {
        return Some(b);
    }
    let lin = cx.sem.lin(fq);
    if !lin.complete {
        return None;
    }
    let supers: Vec<&str> = lin.items.iter().filter_map(ty::fq_of).collect();
    if supers.iter().any(|q| q.starts_with(GUAVA_IMMUTABLE)) {
        return Some(false);
    }
    if supers.iter().any(|q| KOTLIN_MUTABLE.contains(q)) {
        return Some(true);
    }
    if supers.iter().any(|q| KOTLIN_READ_ONLY.contains(q)) {
        return Some(false);
    }
    Some(supers.iter().any(|q| JAVA_MUTABLE.contains(q)))
}

/// The expression of the `value` argument (the first positional one, or the one so named).
fn value_arg(f: &KtFile, call: u32) -> Option<u32> {
    let mut named = false;
    for a in value_args(f, call) {
        match f.tree.child(a, K::ValueArgumentName) {
            Some(n) if f.text(n) == b"value" => return arg_expression(f, a),
            Some(_) => named = true,
            // A positional argument after a named one: its place is not its index.
            None if named => return None,
            None => return arg_expression(f, a),
        }
    }
    None
}

/// Whether the call's expression is the delegate of a `val` whose type is written.
fn typed_val_delegate(f: &KtFile, e: u32) -> bool {
    let Some(d) = f.tree.parent_of(e).filter(|&d| f.tree.k(d) == K::PropertyDelegate) else { return false };
    let Some(prop) = f.tree.parent_of(d).filter(|&p| f.tree.k(p) == K::Property) else { return false };
    f.own_token(prop, T::Val).is_some() && declared_type(f, prop).is_some()
}

/// Whether the call's expression is the expression body of a getter, neither it nor its
/// property having a written type: the getter's type is the call's.
fn untyped_getter_body(f: &KtFile, e: u32) -> bool {
    getter_body_of(f, e).is_some_and(|p| declared_type(f, p).is_none())
}

/// The property whose getter (without a type of its own) has the call's expression as its
/// expression body.
fn getter_body_of(f: &KtFile, e: u32) -> Option<u32> {
    let acc = f.tree.parent_of(e).filter(|&a| f.tree.k(a) == K::PropertyAccessor)?;
    if body_block(f, acc).is_some() || body_expression(f, acc) != Some(e) || f.tree.child(acc, K::TypeReference).is_some() {
        return None;
    }
    let at = match f.tree.child(acc, K::ModifierList) {
        Some(l) => f.tree.tok_end[l as usize],
        None => f.tree.tok_start[acc as usize],
    };
    if f.tok(at).soft() != Soft::Get {
        return None;
    }
    f.tree.parent_of(acc).filter(|&p| f.tree.k(p) == K::Property)
}

/// Whether a type written where the call stands leaves `T` to the value: `Any` and
/// `State<X>` (`out`) bound it from above only, and the compiler picks the value's type.
fn upper_bound_only(cx: &mut Typed, e: u32) -> bool {
    let f = cx.f;
    let t = match getter_body_of(f, e).and_then(|p| declared_type(f, p)) {
        // A getter's body: its property's type.
        Some(tr) => cx.sem.type_of_ref(tr),
        None => match cx.sem.expected_type(e) {
            Ok(Some(t)) => t,
            _ => return false,
        },
    };
    matches!(ty::fq_of(&t), Some("kotlin.Any" | "androidx.compose.runtime.State"))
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
        let Some(name) = callee_name(f, call) else { return };
        if name != NAME && !imported(f, name).is_some_and(|p| p.ends_with(b".mutableStateOf")) {
            return;
        }
        let Ok(cands) = cx.sem.call_cands(call) else { return };
        if cands.is_empty() || !cands.iter().all(|c| !c.sig.member && &*c.sig.name == "mutableStateOf" && &*c.sig.owner == RUNTIME && c.sig.tparams.len() == 1) {
            return;
        }
        // `T` as every candidate binds it.
        let mut t: Option<Ty> = None;
        for c in cands.iter() {
            let env = cx.sem.infer_env(call, c, true);
            let tp = &c.sig.tparams[0];
            let Some((_, bound)) = env.iter().find(|(n, _)| **n == **tp) else {
                t = None;
                break;
            };
            match &t {
                None => t = Some(bound.clone()),
                Some(o) if o == bound => {}
                Some(_) => return,
            }
        }
        let t = match t {
            Some(t) => t,
            None => {
                let e = call_expression(f, call);
                if f.tree.child(call, K::TypeArgumentList).is_some() || !(unconstrained(f, e) || typed_val_delegate(f, e) || untyped_getter_body(f, e) || upper_bound_only(cx, e)) {
                    return;
                }
                let Some(v) = value_arg(f, call) else { return };
                cx.sem.type_of(v)
            }
        };
        let Some(fq) = ty::fq_of(&t) else { return };
        let fq = fq.to_string();
        if is_mutable_collection(cx, &fq) != Some(true) {
            return;
        }
        let at = f.tree.first_child(call).map_or_else(|| f.span(call).0, |c| f.span(c).0);
        out.report(&MUTABLE_COLLECTION_MUTABLE_STATE, call, at, "Creating a MutableState object with a mutable collection type");
    }
}
