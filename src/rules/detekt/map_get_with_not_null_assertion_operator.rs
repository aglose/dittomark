//! detekt `MapGetWithNotNullAssertionOperator` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/MapGetWithNotNullAssertionOperator.kt
//! Default options: {}
//!
//! A rule of the second pass. `m.get(k)!!` or `m[k]!!` where:
//!
//! - `m` is a variable read or a call (a function's or a constructor's) whose declared type is
//!   `Map` or a class with `Map` among its supertypes (detekt asks the symbol's return type: a
//!   local `val` without a type has the one inferred from its initializer);
//! - and `get` resolves to a function declared as `get(key: K): V?`, the type parameters of
//!   `Map` (a project's `Container<K, V>.get(key: K)` on a value not of a map type does not
//!   count, nor an extension `get` that wins over `Map.get` by its argument).
//!
//! Where the resolver does not know the receiver's declared type or which `get` is called,
//! nothing is reported.

use crate::rules::prelude::*;
use crate::sem::infer::Cand;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MapGetWithNotNullAssertionOperator",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "map.get() with not-null assertion operator (!!)";
const MAP: &str = "kotlin.collections.Map";

fn is_param(t: &Ty, name: &str) -> bool {
    matches!(t, Ty::Param { name: n, .. } if &**n == name)
}

/// `get(key: K): V?` as declared.
fn is_map_get(c: &Cand) -> bool {
    c.sig.kind == SigKind::Fun && &*c.sig.name == "get" && c.sig.params.len() == 1 && is_param(&c.sig.params[0].ty, "K") && is_param(&c.sig.ret, "V")
}

/// Whether the receiver is a variable read or a call whose declared type is a map type.
fn receiver_is_map(cx: &mut Sem, recv: u32) -> bool {
    let f = cx.f;
    // `a.b.m`, `a.f()`: the selector is what is resolved.
    let e = match f.tree.k(recv) {
        K::DotQualified | K::SafeQualified => match qualified_parts(f, recv) {
            Some((_, sel)) => sel,
            None => return false,
        },
        _ => recv,
    };
    let t = match f.tree.k(e) {
        K::NameRef => cx.plain_type(e),
        K::Call => cx.call_type(e),
        _ => return false,
    };
    // A Java value's type is flexible: not certain to be read as a class type here.
    if !matches!(t, Ty::Class { null: Null::NotNull | Null::Nullable, .. }) {
        return false;
    }
    matches!(cx.as_super(&ty::erase_params(&t), MAP), Ok(Some(_)))
}

/// `m[k]`: the member `get` the index calls, when it is certain and is `Map.get`.
fn index_is_map_get(cx: &mut Sem, access: u32, recv: u32) -> bool {
    let f = cx.f;
    let Some(indices) = f.tree.child(access, K::Indices) else { return false };
    let idx: Vec<u32> = f.tree.children(indices).collect();
    if idx.len() != 1 {
        return false;
    }
    let t = cx.type_of(recv);
    if !matches!(t, Ty::Class { null: Null::NotNull, .. }) {
        return false;
    }
    let (mems, complete) = cx.members(&t, "get");
    let gets: Vec<Cand> = mems.into_iter().filter(|m| m.sig.kind == SigKind::Fun && m.sig.recv.is_none() && m.sig.params.len() == 1).map(|m| Cand { sig: m.sig, env: m.env, recv: None }).collect();
    if !complete || gets.len() != 1 || !is_map_get(&gets[0]) {
        return false;
    }
    // The member applies only when the index is a `K`; otherwise an extension `get` is called.
    let key = ty::subst(&gets[0].sig.params[0].ty, &gets[0].env);
    let it = cx.type_of(idx[0]);
    let (Ty::Class { fq: kfq, .. }, Ty::Class { null: Null::NotNull, .. }) = (&key, &it) else { return false };
    let kfq = kfq.clone();
    matches!(cx.as_super(&ty::erase_params(&it), &kfq), Ok(Some(_)))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Postfix]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.op_kind(n) != T::ExclExcl {
            return;
        }
        let Some(base) = f.tree.first_child(n) else { return };
        let ok = match f.tree.k(base) {
            K::DotQualified => {
                let Some((recv, sel)) = qualified_parts(f, base) else { return };
                if f.tree.k(sel) != K::Call || callee_name(f, sel) != Some(b"get") || !receiver_is_map(cx, recv) {
                    return;
                }
                match cx.call_cands(sel) {
                    Ok(cands) => !cands.is_empty() && cands.iter().all(is_map_get),
                    Err(_) => false,
                }
            }
            K::ArrayAccess => {
                let Some(recv) = f.tree.first_child(base) else { return };
                receiver_is_map(cx, recv) && index_is_map_get(cx, base, recv)
            }
            _ => false,
        };
        if ok {
            out.node(f, n, MESSAGE);
        }
    }
}
