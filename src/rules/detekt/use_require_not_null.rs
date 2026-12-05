//! detekt `UseRequireNotNull` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseRequireNotNull.kt
//! Default options: {}
//!
//! A rule of the second pass, shared in its one function with UseCheckNotNull. detekt visits every
//! call expression and reports it when
//!
//! - its first value argument (a trailing lambda is one, but then it is no comparison) is, as
//!   written, a `!=` expression one of whose sides has the text `null` (not `!==`, and not in
//!   parentheses); and
//! - the call resolves to the one function `kotlin.require` (either overload).
//!
//! The syntax is looked at first, so that only the few calls that pass it are asked about, whatever
//! name they are written with (an import alias counts).
//!
//! The only question for the resolver is which functions the call may mean; the rule reports when
//! every one of them is that function, and is silent when the call is unresolved or may also mean
//! a project's own `require`. The finding is the call expression, which starts at its callee.

use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseRequireNotNull",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `isCallingWithNonNullCheckArgument(kotlin.<name>)`.
pub(crate) fn calls_with_non_null_check(cx: &mut Sem, call: u32, name: &str) -> bool {
    let f = cx.f;
    let Some(arg) = value_args(f, call).next() else { return false };
    let Some(e) = arg_expression(f, arg) else { return false };
    if f.tree.k(e) != K::Binary || f.op_kind(e) != T::ExclEq {
        return false;
    }
    let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (Some(l), Some(r)) = (kids.next(), kids.next()) else { return false };
    if f.text(l) != b"null" && f.text(r) != b"null" {
        return false;
    }
    match cx.call_cands(call) {
        Ok(c) => !c.is_empty() && c.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && c.sig.recv.is_none() && &*c.sig.owner == "kotlin" && &*c.sig.name == name),
        Err(_) => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        if calls_with_non_null_check(cx, n, "require") {
            out.node(cx.f, n, "Use requireNotNull() instead of require() for checking not-null.");
        }
    }
}
