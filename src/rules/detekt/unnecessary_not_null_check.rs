//! detekt `UnnecessaryNotNullCheck` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnnecessaryNotNullCheck.kt
//! Default options: {}
//!
//! A rule of the second pass. Reports `kotlin.requireNotNull(x, ...)` and
//! `kotlin.checkNotNull(x, ...)` when `x` is known not to be nullable (smart casts applied, and
//! not a Java platform type).

use crate::rules::prelude::*;
use crate::sem::flow::Nn;
use crate::sem::name_b;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryNotNullCheck",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn first_arg_expr(f: &KtFile, call: u32) -> Option<u32> {
    if let Some(a) = value_args(f, call).next() {
        return arg_expression(f, a);
    }
    f.tree.child(call, K::LambdaArgument).and_then(|a| arg_expression(f, a))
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
        let Some(callee) = f.tree.first_child(n).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
        if !matches!(name_b(f.text(callee)), b"requireNotNull" | b"checkNotNull") {
            return;
        }
        let Some(first_arg) = first_arg_expr(f, n) else { return };
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty()
            || !cands
                .iter()
                .all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin" && matches!(&*c.sig.name, "requireNotNull" | "checkNotNull"))
        {
            return;
        }
        if cx.flow_type(n).nn == Nn::Nullable {
            return;
        }
        if cx.flow_type(first_arg).nn != Nn::NotNull {
            return;
        }
        out.node(f, n, format!("Using `{}` on non-null `{}` is unnecessary", f.text_str(callee), f.text_str(first_arg)));
    }
}
