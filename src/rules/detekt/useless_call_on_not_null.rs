//! detekt `UselessCallOnNotNull` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UselessCallOnNotNull.kt
//! Default options: {}
//!
//! A rule of the second pass. Two shapes:
//!
//! - `a.f()` or `a?.f()` where `f` is one of the standard library's `orEmpty` (collections,
//!   sequences, text), `isNullOrEmpty` (collections, text) or `isNullOrBlank`, and the type of
//!   `a` where it stands is not nullable: "Remove redundant call to orEmpty", or "Replace
//!   isNullOrEmpty with isEmpty". detekt asks the receiver's type with smart casts applied, and
//!   a Java value of a platform type (`String!`) is not reported.
//! - `listOfNotNull(…)` or `setOfNotNull(…)` none of whose arguments has a nullable type (of a
//!   spread argument, the array's element type): "Replace listOfNotNull with listOf".
//!
//! The call must resolve to the standard library's function, not a project's own of that name.
//! Where the resolver cannot tell (the call or an argument's type is unknown), nothing is
//! reported.

use crate::rules::prelude::*;
use crate::sem::flow::Nn;
use crate::sem::ty::Ty;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UselessCallOnNotNull",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// The functions called on a receiver: name, the packages declaring the one detekt means, and
/// what to call instead (`None`: remove the call).
const ON_RECEIVER: &[(&[u8], &[&str], Option<&str>)] = &[
    (b"orEmpty", &["kotlin.collections", "kotlin.sequences", "kotlin.text"], None),
    (b"isNullOrEmpty", &["kotlin.text", "kotlin.collections"], Some("isEmpty")),
    (b"isNullOrBlank", &["kotlin.text"], Some("isBlank")),
];

const OF_NOT_NULL: &[(&[u8], &str)] = &[(b"listOfNotNull", "listOf"), (b"setOfNotNull", "setOf")];

/// Whether the call certainly resolves to a top-level function `name` of one of `packages`:
/// every candidate the resolver keeps is one (overloads of one name in one package share
/// detekt's `callableId`).
fn resolves_to(cx: &mut Sem, call: u32, name: &str, packages: &[&str]) -> bool {
    let Ok(cands) = cx.call_cands(call) else { return false };
    !cands.is_empty() && cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.name == name && packages.contains(&&*c.sig.owner))
}

fn not_null(cx: &mut Sem, e: u32) -> bool {
    cx.may_be_not_null(e) && cx.flow_type(e).nn == Nn::NotNull
}

fn is_spread(f: &KtFile, arg: u32) -> bool {
    f.tok(f.tree.tok_start[arg as usize]).kind == T::Mul || (is_named_arg(f, arg) && f.own_token(arg, T::Mul).is_some())
}

/// An argument certainly not nullable: its type, or of a spread its array's element type.
fn arg_not_null(cx: &mut Sem, arg: u32) -> bool {
    let f = cx.f;
    let Some(e) = arg_expression(f, arg) else { return false };
    if !is_spread(f, arg) {
        return not_null(cx, e);
    }
    match cx.flow_type(e).ty {
        Ty::Class { fq, args, .. } if &*fq == "kotlin.Array" => {
            matches!(args.first().map(|a| &a.ty), Some(Ty::Class { null: crate::sem::ty::Null::NotNull, .. }))
        }
        // `IntArray` and the other primitive arrays hold no `null`.
        Ty::Class { fq, .. } => fq.starts_with("kotlin.") && fq.ends_with("Array") && &*fq != "kotlin.Array",
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::DotQualified, K::SafeQualified, K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.k(n) == K::Call {
            let Some(name) = callee_name(f, n) else { return };
            let Some(&(_, replacement)) = OF_NOT_NULL.iter().find(|(m, _)| *m == name) else { return };
            let name = std::str::from_utf8(name).unwrap_or_default();
            if !resolves_to(cx, n, name, &["kotlin.collections"]) {
                return;
            }
            let args: Vec<u32> = value_args(f, n).collect();
            if args.iter().all(|&a| arg_not_null(cx, a)) {
                out.node(f, n, format!("Replace {name} with {replacement}"));
            }
            return;
        }
        let Some((receiver, selector)) = qualified_parts(f, n) else { return };
        // `getCalleeExpressionIfAny`: the selector's callee, a call's or a name's.
        let (call, name) = match f.tree.k(selector) {
            K::Call => (selector, callee_name(f, selector)),
            _ => return,
        };
        let Some(name) = name else { return };
        let Some(&(_, packages, replacement)) = ON_RECEIVER.iter().find(|(m, _, _)| *m == name) else { return };
        let name = std::str::from_utf8(name).unwrap_or_default();
        if !not_null(cx, receiver) || !resolves_to(cx, call, name, packages) {
            return;
        }
        let message = match replacement {
            Some(r) => format!("Replace {name} with {r}"),
            None => format!("Remove redundant call to {name}"),
        };
        out.node(f, n, message);
    }
}
