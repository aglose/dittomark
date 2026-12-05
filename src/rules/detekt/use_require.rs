//! detekt `UseRequire` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseRequire.kt
//! Default options: {}
//!
//! The sibling of UseCheckOrError, and like it a rule of the second pass of which almost all is
//! syntax. detekt visits every `throw` (and does not go into the one it visits) and reports it
//! when
//!
//! - the first call expression below it, in document order, is named `IllegalArgumentException`
//!   (the text of the callee, whatever the name means);
//! - it is not one of several statements of a block;
//! - it is the body of an `if`, an `else`, or of a loop, or the only statement of a block that is
//!   (a `when` branch is no such body: the compiler's tree has no container node there);
//! - that call has no argument (a trailing lambda is one), or one that is a string, which is the
//!   one question for the resolver (see UseCheckOrError, whose answer is shared): yes, no, or
//!   unknown, and unknown is silent.

use crate::rules::detekt::use_check_or_error::is_string;
use crate::rules::prelude::*;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseRequire",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `isEnclosedByConditionalStatement()` after `hasMoreExpressionsInBlock()` was false.
fn enclosed_by_conditional(f: &KtFile, n: u32) -> bool {
    let Some(p) = f.tree.parent_of(n) else { return false };
    let body = |c: u32| matches!(f.tree.k(c), K::Then | K::Else | K::Body);
    match f.tree.k(p) {
        K::Block => f.tree.parent_of(p).is_some_and(body),
        k => matches!(k, K::Then | K::Else | K::Body),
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
        if f.tree.ancestor(n, &[K::Throw]).is_some() {
            return;
        }
        let Some(call) = f.tree.descendants(n).find(|&d| f.tree.k(d) == K::Call) else { return };
        if f.tree.first_child(call).map(|c| f.text(c)) != Some(b"IllegalArgumentException") {
            return;
        }
        if let Some(p) = f.tree.parent_of(n) {
            if f.tree.k(p) == K::Block && f.tree.children(p).count() > 1 {
                return;
            }
        }
        if !enclosed_by_conditional(f, n) {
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
            return;
        }
        out.node(f, n, "Use require() instead of throwing an IllegalArgumentException.");
    }
}
