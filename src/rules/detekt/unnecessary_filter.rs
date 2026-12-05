//! detekt `UnnecessaryFilter` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UnnecessaryFilter.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression and reports a `filter` call
//! (the function of kotlin.collections, kotlin.sequences or kotlin.text) with one lambda as its
//! argument when the call that follows it needs no filter:
//!
//! - the call that follows is the selector of the qualified expression the `filter` call (with its
//!   receiver) is the receiver of: `list.filter { ... }.count()`; or
//! - the `filter` call (with its receiver) is the initializer of a property, the properties after
//!   it mention its name exactly once (a reference that resolves to the property), and that one
//!   is the receiver of a qualified expression that is itself the initializer of a property or
//!   returned (`val x = list.filter { ... }; return x.count()`).
//!
//! A following call with an argument (a trailing lambda is one) does not count. The following
//! call (or property: `size`) is one of a table, by the function it resolves to: `List.size`
//! becomes `count`, `List.isEmpty` and kotlin.text's `isEmpty` become `none`, `isNotEmpty`
//! becomes `any`, and `count`, `any`, `none`, `first`, `firstOrNull`, `last`, `lastOrNull`,
//! `single` and `singleOrNull` of kotlin.collections, kotlin.sequences and kotlin.text stay as
//! they are. The finding is the `filter` call, and says `'<the call>' can be replaced by '<operator>
//! <the lambda>'`.
//!
//! The resolver answers which functions a call may mean; the rule reports when every one of them
//! is in the table. One thing is narrower than detekt: of the properties, only a local one is
//! followed (the references of a member or a top-level property are not looked for, so such a
//! `filter` is not reported).

use crate::rules::prelude::*;
use crate::sem::infer::{Cand, Val};
use crate::sem::ty::Ty;
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryFilter",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// The operator the call that follows a `filter` is replaced with, by the function it resolves
/// to: `owner` is the class of a member or the package of a top-level function.
fn operator(owner: &str, name: &str) -> Option<&'static str> {
    const SAME: &[&str] = &["count", "any", "none", "first", "firstOrNull", "last", "lastOrNull", "single", "singleOrNull"];
    match (owner, name) {
        ("kotlin.collections.List", "isEmpty") | ("kotlin.text", "isEmpty") => Some("none"),
        ("kotlin.collections" | "kotlin.text", "isNotEmpty") => Some("any"),
        ("kotlin.collections" | "kotlin.sequences" | "kotlin.text", n) => SAME.iter().copied().find(|&s| s == n),
        _ => None,
    }
}

/// Every function the call may mean is one that `pred` accepts (and there is one).
fn all_cands(cx: &mut Sem, call: u32, pred: impl Fn(&Cand) -> bool) -> bool {
    match cx.call_cands(call) {
        Ok(c) => !c.is_empty() && c.iter().all(pred),
        Err(_) => false,
    }
}

/// `lambda()`: the one lambda argument of a call, or the one value argument that is a lambda
/// (labelled or annotated or not, but not in parentheses).
fn lambda_of(f: &KtFile, call: u32) -> Option<u32> {
    let lambdas: Vec<u32> = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).collect();
    let arg = if lambdas.len() == 1 {
        f.tree.first_child(lambdas[0])?
    } else {
        let mut all = value_args(f, call).chain(lambdas.iter().copied());
        let (a, rest) = (all.next()?, all.next());
        if rest.is_some() {
            return None;
        }
        if f.tree.k(a) == K::ValueArgument {
            arg_expression(f, a)?
        } else {
            f.tree.first_child(a)?
        }
    };
    // `unpackFunctionLiteral()` looks through labels and annotations, not through parentheses.
    let mut e = arg;
    while matches!(f.tree.k(e), K::Labeled | K::Annotated) {
        e = f.tree.last_child(e)?;
    }
    (f.tree.k(e) == K::Lambda).then_some(e)
}

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

/// `getQualifiedExpressionForReceiver`: the qualified expression `n` is the receiver of.
fn receiver_of(f: &KtFile, n: u32) -> Option<u32> {
    let p = f.tree.parent_of(n)?;
    (is_qualified(f, p) && f.tree.first_child(p) == Some(n)).then_some(p)
}

/// `parentProperty`: the property `n` is the initializer of.
fn property_of(f: &KtFile, n: u32) -> Option<u32> {
    let p = f.tree.parent_of(n)?;
    (f.tree.k(p) == K::Property && initializer(f, p) == Some(n)).then_some(p)
}

/// `parentReturn`.
fn returned(f: &KtFile, n: u32) -> bool {
    f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::Return)
}

enum Ref {
    /// Certainly not the property.
    Other,
    This,
    Unknown,
}

/// What a name reference with the property's name means, as far as can be told.
fn classify(cx: &mut Sem, prop: u32, r: u32) -> Ref {
    let f = cx.f;
    let Some(p) = f.tree.parent_of(r) else { return Ref::Unknown };
    match f.tree.k(p) {
        K::UserType | K::ValueArgumentName => return Ref::Other,
        K::DotQualified | K::SafeQualified if f.tree.first_child(p) != Some(r) => return Ref::Other,
        // `x(...)` may invoke the property, `::x` may name it: not worked out.
        K::Call | K::CallableRef => return Ref::Unknown,
        _ => {}
    }
    match cx.resolve_value(r, f.text(r)) {
        Val::Local(Local::Var(n)) if n == prop => Ref::This,
        Val::Unknown(_) => Ref::Unknown,
        _ => Ref::Other,
    }
}

/// `nextCall`: the selector that follows, and the expression whose receiver it is.
fn next_call(cx: &mut Sem, q: u32) -> Option<(u32, u32)> {
    let f = cx.f;
    if let Some(p) = receiver_of(f, q) {
        return Some((f.tree.last_child(p)?, q));
    }
    let prop = property_of(f, q)?;
    // A member or top-level property can be named from anywhere: not followed.
    if !is_local(f, prop) {
        return None;
    }
    let name = f.name(prop)?;
    let scope = f.tree.parent_of(prop)?;
    let mut found: Vec<u32> = Vec::new();
    for r in f.tree.end[prop as usize]..f.tree.end[scope as usize] {
        if f.tree.k(r) != K::NameRef || f.text(r) != name {
            continue;
        }
        match classify(cx, prop, r) {
            Ref::Other => {}
            Ref::This => found.push(r),
            Ref::Unknown => return None,
        }
    }
    let [single] = found[..] else { return None };
    let qualified = receiver_of(f, single)?;
    if property_of(f, qualified).is_none() && !returned(f, qualified) {
        return None;
    }
    Some((f.tree.last_child(qualified)?, single))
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
        if callee_name(f, n) != Some(b"filter") {
            return;
        }
        let Some(lambda) = lambda_of(f, n) else { return };
        let is_filter = |c: &Cand| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.name == "filter" && matches!(&*c.sig.owner, "kotlin.collections" | "kotlin.sequences" | "kotlin.text");
        if !all_cands(cx, n, is_filter) {
            return;
        }
        let q = f.tree.parent_of(n).filter(|&p| is_qualified(f, p) && f.tree.last_child(p) == Some(n)).unwrap_or(n);
        let Some((next, recv)) = next_call(cx, q) else { return };
        let op = match f.tree.k(next) {
            K::Call => {
                if value_args(f, next).next().is_some() || f.tree.children(next).any(|c| f.tree.k(c) == K::LambdaArgument) {
                    return;
                }
                let Some(name) = callee_name(f, next).and_then(|b| std::str::from_utf8(b).ok()) else { return };
                if !all_cands(cx, next, |c| c.sig.kind == SigKind::Fun && &*c.sig.name == name && if c.sig.member { operator(&c.sig.owner, name).is_some() } else { c.sig.recv.is_some() && operator(&c.sig.owner, name).is_some() }) {
                    return;
                }
                // Every candidate is in the table; they must agree on the operator.
                let Ok(cands) = cx.call_cands(next) else { return };
                let mut ops: Vec<&str> = cands.iter().filter_map(|c| operator(&c.sig.owner, name)).collect();
                ops.dedup();
                let [op] = ops[..] else { return };
                op
            }
            K::NameRef if f.text(next) == b"size" => {
                // `List.size` is a member, which an extension cannot hide.
                match cx.type_of(recv) {
                    Ty::Class { fq, .. } if &*fq == "kotlin.collections.List" => "count",
                    _ => return,
                }
            }
            _ => return,
        };
        out.node(f, n, format!("'{}' can be replaced by '{} {}'", f.text_str(n), op, f.text_str(lambda)));
    }
}
