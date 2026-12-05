//! detekt `UnnecessaryBracesAroundTrailingLambda` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/movelambdaout/UnnecessaryBracesAroundTrailingLambda.kt
//! and `MoveLambdaOutsideParenthesesInspection.kt` there (the IDE's inspection, copied)
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression and reports the ones whose last
//! argument is a lambda written inside the parentheses that could be written after them. A call
//! is one when
//!
//! - it has no lambda argument after the parentheses, its last argument is not named, and not
//!   more than one of its arguments is a lambda (a lambda is `{ … }`, behind labels and annotations, not
//!   parentheses) and the last one is;
//! - the lambda is not labelled twice and the call is not inside a delegation (`: I by C1("", { })`);
//! - its callee is not a plain name (`foo { } ({ })`: a call of a call), or the call resolves to
//!   a function, constructor or `invoke` whose last parameter is not a `vararg`, whose last
//!   parameter's type is a function type (suspend, or with a receiver) or a type parameter, and
//!   of whose parameters exactly as many have such a type as the call has lambda arguments and
//!   callable references among its arguments.
//!
//! The finding is the callee's name, or the whole call when the callee is not a name. The one
//! question for the resolver is the parameter list of the function the call means; every
//! candidate the resolver finds has to give the same answer, and a call it cannot resolve is not
//! reported.

use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryBracesAroundTrailingLambda",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Braces around trailing lambda can be removed.";

/// `unpackFunctionLiteral()`: the lambda behind labels and annotations (not parentheses).
fn unpack(f: &KtFile, mut e: u32) -> Option<u32> {
    loop {
        match f.tree.k(e) {
            K::Lambda => return Some(e),
            K::Labeled | K::Annotated => e = f.tree.last_child(e)?,
            _ => return None,
        }
    }
}

/// Whether a parameter's type is a function type (suspend and extension ones too) or a type
/// parameter; `None` for a type this code does not know.
fn is_function_or_param(t: &Ty) -> Option<bool> {
    match t {
        Ty::Unknown => None,
        Ty::Param { .. } => Some(true),
        Ty::Class { fq, args, .. } => {
            if fq.starts_with("kotlin.reflect.") {
                return Some(false);
            }
            Some(ty::is_fn_class(fq) && !args.is_empty())
        }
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
        let f = cx.f;
        if f.tree.child(n, K::LambdaArgument).is_some() {
            return;
        }
        let args: Vec<u32> = value_args(f, n).collect();
        let Some(&last) = args.last() else { return };
        if is_named_arg(f, last) {
            return;
        }
        let exprs: Vec<Option<u32>> = args.iter().map(|&a| arg_expression(f, a)).collect();
        let lambdas = exprs.iter().filter(|e| e.and_then(|e| unpack(f, e)).is_some()).count();
        if lambdas != 1 {
            return;
        }
        let Some(lambda) = exprs.last().copied().flatten().and_then(|e| unpack(f, e)) else { return };
        if f.tree.ancestor(n, &[K::DelegatedSuperTypeEntry]).is_some() {
            return;
        }
        // `a@ b@ { }`: the lambda's label is itself labelled.
        if let Some(l1) = f.tree.parent_of(lambda).filter(|&p| f.tree.k(p) == K::Labeled && f.tree.last_child(p) == Some(lambda)) {
            if f.tree.parent_of(l1).is_some_and(|l2| f.tree.k(l2) == K::Labeled && f.tree.last_child(l2) == Some(l1)) {
                return;
            }
        }
        let callee = f.tree.first_child(n).filter(|&c| f.tree.k(c) == K::NameRef);
        let Some(callee) = callee else {
            // A callee that is not a name is not resolved: any such call qualifies.
            out.node(f, n, MESSAGE);
            return;
        };
        let refs = exprs.iter().filter(|e| e.is_some_and(|e| f.tree.k(e) == K::CallableRef)).count();
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() {
            return;
        }
        let callee_name = String::from_utf8_lossy(f.text(callee)).trim_matches('`').to_string();
        for c in &cands {
            if !matches!(c.sig.kind, SigKind::Fun | SigKind::Ctor) {
                return;
            }
            // `value(…)` that calls an `invoke` operator: the compiler is asked about the name, which
            // is the value, and its type is no function type: it gives no parameters.
            if c.sig.kind == SigKind::Fun && *c.sig.name != *callee_name {
                return;
            }
            match c.sig.params.last() {
                Some(p) if !p.vararg => {}
                _ => return,
            }
            let mut fn_like = 0;
            let mut last_is = false;
            for (i, p) in c.sig.params.iter().enumerate() {
                let Some(is) = is_function_or_param(&p.ty) else { return };
                if is {
                    fn_like += 1;
                }
                if i + 1 == c.sig.params.len() {
                    last_is = is;
                }
            }
            if !last_is || fn_like != lambdas + refs {
                return;
            }
        }
        out.node(f, callee, MESSAGE);
    }
}
