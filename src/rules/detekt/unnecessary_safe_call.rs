//! detekt `UnnecessarySafeCall` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnnecessarySafeCall.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt reports every `a?.b` the compiler warns about
//! (`UNNECESSARY_SAFE_CALL`): the type of `a` where it stands, smart casts applied, cannot be
//! `null`. The resolver's flow typing answers that (`Sem::flow_type`); the rule reports where the
//! answer is "not null" and says nothing where it is unknown: a type from Java without an
//! annotation, a type parameter, a value whose stability is not certain, code after a call that
//! could not be resolved where a jump decided the answer. Where the compiler's warning is
//! suppressed (`@Suppress("UNNECESSARY_SAFE_CALL")`) there is none to report.

use crate::rules::prelude::*;
use crate::sem::flow::{compiler_suppressed, Nn};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessarySafeCall",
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
        &[K::SafeQualified]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(recv) = f.tree.first_child(n) else { return };
        if !cx.may_be_not_null(recv) || cx.flow_type(recv).nn != Nn::NotNull || compiler_suppressed(f, n, "UNNECESSARY_SAFE_CALL") {
            return;
        }
        out.node(f, n, format!("{} contains an unnecessary safe call operator", f.text_str(n)));
    }
}
