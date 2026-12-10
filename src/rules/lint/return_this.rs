//! lint's `ReturnThisDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ReturnThisDetector.kt`.
//! Issues:
//! - ReturnThis: Method must return `this` (kotlin-semantic)
//!
//! A check of the second pass (`types`): flags methods annotated with `@ReturnThis` (directly
//! or inherited) whose return statements or expression body do not return `this`.

use super::types::{Callee, Origin as From, Typed};
use crate::rules::prelude::*;
use crate::sem::stub::DeclId;

pub const IMPLEMENTED: bool = true;

pub static RETURN_THIS: RuleMeta = RuleMeta {
    id: "ReturnThis",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RETURN_THIS];

pub static UNPORTED: &[(&str, &str)] = &[];

const ANN: &str = "androidx.annotation.ReturnThis";
const ANNOTATIONS: &[&str] = &[ANN];
const MSG: &str = "This method should `return this` (because it has been annotated with `@ReturnThis`)";

#[derive(Default)]
pub struct Check;

fn strip_parens(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        if let Some(inner) = f.tree.first_child(e) {
            e = inner;
        } else {
            break;
        }
    }
    e
}

fn find_decl_by_node(cx: &Typed, node: u32) -> Option<DeclId> {
    let fi = cx.sem.w.files.iter().position(|fs| fs.file == cx.sem.fs.file)? as u32;
    let di = cx.sem.w.files[fi as usize].decls.iter().position(|d| d.node == node)? as u32;
    Some((fi, di))
}

/// Whether `expr` is `this` or might legitimately evaluate to `this` (e.g., a call/variable/if
/// that requires flow analysis). Returns `true` ONLY when `expr` is clearly NOT `this`
/// (a constructor call, literal, `null`, etc.).
fn is_definitely_not_this(f: &KtFile, expr: u32) -> bool {
    let e = strip_parens(f, expr);
    match f.tree.k(e) {
        K::This => false,
        K::Null | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::StringTemplate => true,
        K::Call => {
            // A constructor call (`Builder()`) or non-`this` call is not `this`; stay silent
            // on calls that might be `@ReturnThis` helpers unless it's clearly a constructor.
            let Some(callee) = f.tree.first_child(e).filter(|&c| f.tree.k(c) == K::NameRef) else {
                return false;
            };
            f.text_str(callee).chars().next().is_some_and(|c| c.is_uppercase())
        }
        _ => false,
    }
}

fn collect_direct_returns(f: &KtFile, node: u32, out: &mut Vec<u32>) {
    let tree = f.tree;
    for child in tree.children(node) {
        match tree.k(child) {
            K::Return => out.push(child),
            // Don't descend into nested functions, lambdas, or classes/objects.
            K::Fun | K::Lambda | K::FunctionLiteral | K::Class | K::ObjectDeclaration | K::ObjectLiteral => {}
            _ => collect_direct_returns(f, child, out),
        }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ANNOTATIONS]
    }

    fn sem_node(&self, cx: &mut Typed, fun: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(name_node) = tree.child(fun, K::Name) else { return };
        let name = f.text_str(name_node).trim_matches('`');
        if !cx.may_be_annotated(name, ANNOTATIONS) {
            return;
        }
        let Some(id) = find_decl_by_node(cx, fun) else { return };
        let sig = cx.sem.proj_sig(id);
        let callee = Callee { sig, env: Default::default() };
        let Some(ctx) = cx.context(&callee) else { return };
        let Some(infos) = cx.relevant(&ctx, ANNOTATIONS) else { return };
        if !infos.iter().any(|i| i.origin == From::Method && i.fq() == ANN) {
            return;
        }

        if let Some(block) = tree.child(fun, K::Block) {
            let mut returns = Vec::new();
            collect_direct_returns(f, block, &mut returns);
            for ret in returns {
                // Skip labeled returns (`return@foo`).
                if tree.child(ret, K::LabelQualifier).is_some() {
                    continue;
                }
                if let Some(expr) = tree.last_child(ret) {
                    if is_definitely_not_this(f, expr) {
                        out.report(&RETURN_THIS, ret, f.span(ret).0, MSG);
                    }
                }
            }
        } else if let Some(expr) = tree.last_child(fun) {
            // Expression-body function (`fun badExpr(): Builder = Builder()`).
            if !matches!(tree.k(expr), K::ValueParameterList | K::TypeReference | K::Name)
                && is_definitely_not_this(f, expr)
            {
                out.report(&RETURN_THIS, fun, f.span(fun).0, MSG);
            }
        }
    }
}
