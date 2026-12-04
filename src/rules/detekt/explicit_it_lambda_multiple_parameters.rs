//! detekt `ExplicitItLambdaMultipleParameters` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ExplicitItLambdaMultipleParameters.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExplicitItLambdaMultipleParameters",
    origin: Origin::Detekt,
    set: "style",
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

    fn kinds(&self) -> &'static [K] {
        &[K::FunctionLiteral]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `KtLambdaExpression.valueParameters` are its function literal's. A destructuring
        // parameter has no name but counts as a parameter.
        let (mut count, mut it) = (0u32, false);
        for p in value_params(f, n) {
            count += 1;
            it |= f.name(p) == Some(b"it");
        }
        if it && count > 1 {
            // `Entity.from(lambdaExpression)`: the lambda, which starts where its literal does.
            let lambda = f.tree.parent_of(n).unwrap_or(n);
            out.node(f, lambda, "`it` should not be used as name for a lambda parameter.");
        }
    }
}
