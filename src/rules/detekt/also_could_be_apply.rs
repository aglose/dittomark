//! detekt `AlsoCouldBeApply` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/AlsoCouldBeApply.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "AlsoCouldBeApply",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `KtLambdaArgument.getLambdaExpression()`: the lambda, under any labels and annotations (but
/// not parentheses).
fn unpack_function_literal(f: &KtFile, mut e: u32) -> Option<u32> {
    loop {
        match f.tree.k(e) {
            K::Lambda => return Some(e),
            K::Labeled | K::Annotated => e = f.tree.last_child(e)?,
            _ => return None,
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(callee) = tree.first_child(n) else { return };
        if f.text(callee) != b"also" {
            return;
        }
        // `lambdaArguments.singleOrNull()`, else `valueArguments.singleOrNull()` (the arguments in
        // parentheses and the trailing lambdas together), which must then be a bare lambda.
        let (mut lambdas, mut args) = (0u32, 0u32);
        let (mut lambda_arg, mut any_arg) = (0u32, 0u32);
        for c in tree.children(n) {
            match tree.k(c) {
                K::LambdaArgument => {
                    lambdas += 1;
                    args += 1;
                    lambda_arg = c;
                    any_arg = c;
                }
                K::ValueArgumentList => {
                    for a in tree.children(c) {
                        if tree.k(a) == K::ValueArgument {
                            args += 1;
                            any_arg = a;
                        }
                    }
                }
                _ => {}
            }
        }
        let mut lambda = None;
        if lambdas == 1 {
            lambda = arg_expression(f, lambda_arg).and_then(|e| unpack_function_literal(f, e));
        }
        if lambda.is_none() && args == 1 {
            lambda = arg_expression(f, any_arg).filter(|&e| tree.k(e) == K::Lambda);
        }
        let Some(lambda) = lambda else { return };
        let Some(block) = tree.child(lambda, K::FunctionLiteral).and_then(|fl| tree.child(fl, K::Block)) else { return };
        let mut any = false;
        for s in tree.children(block) {
            any = true;
            if !matches!(tree.k(s), K::DotQualified | K::SafeQualified) {
                return;
            }
            if tree.first_child(s).map(|r| f.text(r)) != Some(b"it") {
                return;
            }
        }
        if any {
            out.node(f, callee, "When an `also` block contains only `it`-started expressions, simplify it to the `apply` block.");
        }
    }
}
