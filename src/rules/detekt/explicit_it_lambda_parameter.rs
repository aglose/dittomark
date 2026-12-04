//! detekt `ExplicitItLambdaParameter` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ExplicitItLambdaParameter.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExplicitItLambdaParameter",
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
        // Exactly one parameter, named `it` (a destructuring parameter has no name).
        let mut params = value_params(f, n);
        let Some(only) = params.next() else { return };
        if params.next().is_some() || f.name(only) != Some(b"it") {
            return;
        }
        let message = if f.tree.child(only, K::TypeReference).is_none() {
            "This explicit usage of `it` as the lambda parameter name can be omitted."
        } else {
            "`it` should not be used as name for a lambda parameter."
        };
        // `Entity.from(lambdaExpression)`: the lambda, which starts where its literal does.
        let lambda = f.tree.parent_of(n).unwrap_or(n);
        out.node(f, lambda, message);
    }
}
