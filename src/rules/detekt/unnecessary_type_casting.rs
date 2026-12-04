//! detekt `UnnecessaryTypeCasting` (performance).
//!
//! detekt source: detekt-rules-performance/src/main/kotlin/dev/detekt/rules/performance/UnnecessaryTypeCasting.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryTypeCasting",
    origin: Origin::Detekt,
    set: "performance",
    default_active: false,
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

    fn kinds(&self) -> &'static [K] {
        &[K::BinaryWithType]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(operation) = tree.child(n, K::OperationRef) else { return };
        if f.first_tok(operation).kind != T::AsSafe {
            return;
        }
        // `x as? T != null` or `null != x as? T`: the cast is directly a side of the comparison
        // (not in parentheses), the other side is written `null`.
        let Some(parent) = tree.parent_of(n) else { return };
        if tree.k(parent) != K::Binary || f.op_kind(parent) != T::ExclEq {
            return;
        }
        if !tree.children(parent).any(|c| tree.k(c) == K::Null) {
            return;
        }
        out.node(f, operation, "Unnecessary type casting, which can cause perf issues. Use type checking instead.");
    }
}
