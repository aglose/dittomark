//! detekt `UseCheckOrError` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseCheckOrError.kt
//! Default options: {}
//!
//! A rule of the second pass, though almost all of it is syntax. detekt visits every `throw` (and
//! does not go into the one it visits: a `throw` inside a `throw` is not looked at) and reports it
//! when it is not the only statement of a lambda and
//!
//! - the first call expression below it, in document order, is named `IllegalStateException`
//!   (the text of the callee, whatever the name means: `kotlin.`, `java.lang.` and any other
//!   qualifier are part of the dot expression, not of the callee; an alias or a class of that
//!   name written in the project counts too);
//! - that call has no argument (a trailing lambda is one), or one that is a string: a string
//!   template, or an expression whose type is `kotlin.String`, nullable or not.
//!
//! The one question for the resolver is the type of that single argument. It is yes, no, or
//! unknown; unknown is silent. Two answers of the compiler are not the resolver's:
//!
//! - a Java declaration's `String!` is no string (a flexible type is no class type for the
//!   Analysis API), so `System.getenv("x")` as the argument is not reported;
//! - a member whose result is a type parameter, called on a receiver with a use-site projection
//!   (`Array<out String>`, `MutableList<out String>`), has a captured type, which is no string:
//!   `rest[0]` is not reported. Where the receiver has any projection, nothing is said.

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty, Variance};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseCheckOrError",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `isOnlyExpressionInLambda()`.
fn is_only_expression_in_lambda(f: &KtFile, n: u32) -> bool {
    let Some(block) = f.tree.parent_of(n) else { return false };
    f.tree.k(block) == K::Block && f.tree.children(block).count() == 1 && f.tree.parent_of(block).is_some_and(|p| f.tree.k(p) == K::FunctionLiteral)
}

/// Whether the type of `e` may be a captured one: some receiver in the expression has a
/// projected argument.
fn may_be_captured(cx: &mut Sem, e: u32) -> bool {
    let f = cx.f;
    let e = deparenthesize(f, e);
    let (recv, call) = match f.tree.k(e) {
        K::ArrayAccess => (f.tree.first_child(e), None),
        K::DotQualified | K::SafeQualified => (f.tree.first_child(e), f.tree.last_child(e).filter(|&s| f.tree.k(s) == K::Call)),
        K::Call => (cx.call_receiver(e), Some(e)),
        _ => (None, None),
    };
    // An extension's type argument is inferred from the receiver's, with the projection approximated.
    if let Some(Ok(cands)) = call.map(|c| cx.call_cands(c)) {
        if !cands.is_empty() && cands.iter().all(|c| !c.sig.member) {
            return false;
        }
    }
    let Some(r) = recv else { return false };
    match cx.type_of(r) {
        Ty::Class { args, .. } => args.iter().any(|a| a.variance != Variance::Inv),
        Ty::Param { .. } => true,
        Ty::Unknown => true,
    }
}

/// Whether the argument expression is a string for detekt: yes, no, or unknown (`None`).
pub(crate) fn is_string(cx: &mut Sem, e: u32) -> Option<bool> {
    if cx.f.tree.k(e) == K::StringTemplate {
        return Some(true);
    }
    match cx.type_of(e) {
        Ty::Class { fq, null, .. } => match null {
            Null::Platform => Some(false),
            _ if &*fq == "kotlin.String" => {
                if may_be_captured(cx, e) {
                    None
                } else {
                    Some(true)
                }
            }
            _ => Some(false),
        },
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Throw]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        // detekt's `visitThrowExpression` does not visit what is inside the `throw`.
        if f.tree.ancestor(n, &[K::Throw]).is_some() || is_only_expression_in_lambda(f, n) {
            return;
        }
        // `findDescendantOfType<KtCallExpression>()?.firstChild?.text == "IllegalStateException"`
        let Some(call) = f.tree.descendants(n).find(|&d| f.tree.k(d) == K::Call) else { return };
        if f.tree.first_child(call).map(|c| f.text(c)) != Some(b"IllegalStateException") {
            return;
        }
        let mut args: Vec<u32> = value_args(f, call).collect();
        let lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
        if args.len() + lambdas > 1 {
            return;
        }
        if let Some(a) = args.pop() {
            let Some(e) = arg_expression(f, a) else { return };
            if is_string(cx, e) != Some(true) {
                return;
            }
        } else if lambdas == 1 {
            // A lambda is no string.
            return;
        }
        out.node(f, n, "Use check() or error() instead of throwing an IllegalStateException.");
    }
}
