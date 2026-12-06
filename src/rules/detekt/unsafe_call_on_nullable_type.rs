//! detekt `UnsafeCallOnNullableType` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnsafeCallOnNullableType.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt reports every `a!!` where the type of `a`, smart casts
//! applied, is marked nullable (`String?`, `T?`; not a type from Java without an annotation, not
//! a `String?` the flow has shown not to be `null`). The resolver's flow typing answers that
//! (`Sem::flow_type`); unknown is silent.

use crate::rules::prelude::*;
use crate::sem::flow::Nn;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnsafeCallOnNullableType",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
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
        if cx.flow_type(base).nn != Nn::Nullable {
            return;
        }
        out.node(f, n, "Calling !! on a nullable type will throw a NullPointerException at runtime in case the value is null. It should be avoided.");
    }
}
