//! detekt `UseCheckNotNull` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseCheckNotNull.kt
//! Default options: {}
//!
//! UseRequireNotNull for `kotlin.check`: a call whose first value argument is, as written, a `!=`
//! expression with a side whose text is `null`, and which resolves to the one function
//! `kotlin.check`. See use_require_not_null.rs for the reading and for what the resolver is asked.

use crate::rules::detekt::use_require_not_null::calls_with_non_null_check;
use crate::rules::prelude::*;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseCheckNotNull",
    origin: Origin::Detekt,
    set: "standard-library",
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
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        if calls_with_non_null_check(cx, n, "check") {
            out.node(cx.f, n, "Use checkNotNull() instead of check() for checking not-null.");
        }
    }
}
