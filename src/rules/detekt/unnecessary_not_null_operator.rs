//! detekt `UnnecessaryNotNullOperator` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnnecessaryNotNullOperator.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt reports every `a!!` the compiler warns about
//! (`UNNECESSARY_NOT_NULL_ASSERTION`): the type of `a` where it stands, smart casts applied,
//! cannot be `null`. The resolver's flow typing answers that (`Sem::flow_type`); unknown is
//! silent.

use crate::rules::prelude::*;
use crate::sem::flow::{compiler_suppressed, Nn};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryNotNullOperator",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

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
        // (No warning of the compiler, nothing to report: `@Suppress` of it is the compiler's.)
        if !cx.may_be_not_null(base) || cx.flow_type(base).nn != Nn::NotNull || compiler_suppressed(f, n, "UNNECESSARY_NOT_NULL_ASSERTION") {
            return;
        }
        out.node(f, n, format!("{} contains an unnecessary not-null (!!) operators", f.text_str(n)));
    }
}
