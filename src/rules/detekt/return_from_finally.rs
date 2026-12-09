//! detekt `ReturnFromFinally` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ReturnFromFinally.kt
//! Default options: {"ignoreLabeled": false}
//!
//! A rule of the second pass. For every `try` with a `finally` section detekt says two things.
//!
//! 1. The syntactic one. Every `return` anywhere under the finally block (lambdas, local
//!    functions and object expressions included) is reported when the nearest callable declaration
//!    around the `return` (a function, a lambda's function literal, a constructor, a property, a
//!    parameter) is one whose body holds the `finally` block, which is to say that the `return`
//!    leaves a function that the `try` is in and not one declared inside the `finally` block. With
//!    `ignoreLabeled` a `return@label` is left out. A `return` under two `try`s' finally blocks is
//!    reported once for each.
//! 2. The typed one, at the `finally` section: when the `try` is used as an expression, the
//!    finally block has a statement, and the block's type is the `try`'s own type and not `Unit`,
//!    "the contents of the finally block do not affect the result of the expression".
//!
//! The typed one is the compiler's `isUsedAsExpression` and two types for equality, which the
//! compiler gets with the `try`'s expected type applied (a declared `Unit` or a nullable type
//! changes the `try`'s type; a literal takes the expected number type). This code says yes only
//! where it can see both: the `try` is a property's initializer, a function's expression body, a
//! `return`'s operand, or the branch of an `if`, `when` or `try` that is one; when a type is
//! declared there the `try`'s type has to be that type. A `try` as the last statement of a lambda
//! (whose expected result may be `Unit`), an argument, an operand and the like is left alone.

use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty, TyArg};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ReturnFromFinally",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_labeled: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { ignore_labeled: false }
    }
}

const RETURN_MESSAGE: &str = "Do not return within a finally statement. This can discard exceptions.";
const TYPE_MESSAGE: &str = "Contents of the finally block do not affect the result of the expression.";

/// Whether `inner` is inside `outer` (a strict descendant).
fn inside(f: &KtFile, outer: u32, inner: u32) -> bool {
    outer < inner && inner < f.tree.end[outer as usize]
}

/// `returnStmts.parentOfType<KtCallableDeclaration>()` and `blockExpression.isInsideOf(the
/// statements of its body)`: whether this `return` leaves a function the finally block is in the
/// body of.
fn leaves_enclosing_function(f: &KtFile, fin: u32, ret: u32) -> bool {
    let Some(target) = f.tree.ancestor(ret, &[K::Fun, K::FunctionLiteral, K::SecondaryConstructor, K::PrimaryConstructor, K::Property, K::ValueParameter]) else { return false };
    // A callable declared inside the finally block (or being the one that has it) is not it.
    if !inside(f, target, fin) {
        return false;
    }
    match f.tree.k(target) {
        K::Fun | K::SecondaryConstructor => match body_expression(f, target) {
            Some(body) => body == fin || inside(f, body, fin),
            None => false,
        },
        K::FunctionLiteral => f.tree.child(target, K::Block).is_some_and(|b| inside(f, b, fin)),
        // What detekt's helper gives for a declaration without a body is the declaration itself.
        _ => true,
    }
}

/// Whether the type is fully known: no unknown part anywhere.
fn known(t: &Ty) -> bool {
    match t {
        Ty::Class { args, .. } => args.iter().all(|a: &TyArg| known(&a.ty)),
        Ty::Param { .. } => true,
        Ty::Unknown => false,
    }
}

/// What the compiler expects of a `try` that is used as an expression: `Some(None)` no type,
/// `Some(Some(t))` that type, `None` that this code cannot tell whether it is used as one (or
/// which type is expected of it).
fn expected_of(cx: &mut Sem, e: u32) -> Option<Option<Ty>> {
    let f = cx.f;
    let p = f.tree.parent_of(e)?;
    match f.tree.k(p) {
        K::Parenthesized | K::Labeled | K::Annotated if f.tree.last_child(p) == Some(e) => expected_of(cx, p),
        K::Property if initializer(f, p) == Some(e) => match declared_type(f, p) {
            Some(t) => Some(Some(cx.type_of_ref(t))),
            None => Some(None),
        },
        K::Fun if f.tree.k(e) != K::Block && body_expression(f, p) == Some(e) => match return_type(f, p) {
            Some(t) => Some(Some(cx.type_of_ref(t))),
            None => Some(None),
        },
        K::Return if f.tree.first_child(p) == Some(e) => {
            // An unlabeled `return` leaves the nearest `fun`; its declared type is what is expected.
            let fun = f.tree.ancestor(p, &[K::Fun])?;
            let lambda_between = f.tree.ancestor(p, &[K::FunctionLiteral]).is_some_and(|l| inside(f, fun, l));
            if lambda_between {
                return None;
            }
            Some(Some(cx.type_of_ref(return_type(f, fun)?)))
        }
        K::Then | K::Else if f.tree.last_child(p) == Some(e) => expected_of(cx, f.tree.parent_of(p)?),
        K::WhenEntry if f.tree.last_child(p) == Some(e) => expected_of(cx, f.tree.parent_of(p)?),
        K::Block if f.tree.last_child(p) == Some(e) => {
            let owner = f.tree.parent_of(p)?;
            match f.tree.k(owner) {
                K::Then | K::Else | K::WhenEntry | K::Try => expected_of(cx, p),
                K::Catch => expected_of(cx, f.tree.parent_of(owner)?),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The type of a block as detekt asks for it: the type of its last statement.
fn block_type(cx: &mut Sem, block: u32) -> Option<Ty> {
    let f = cx.f;
    let last = f.tree.last_child(block)?;
    if !is_expression(f.tree.k(last)) {
        return None;
    }
    Some(cx.type_of(last))
}

fn typed_finding(cx: &mut Sem, tr: u32, fin: u32) -> bool {
    let f = cx.f;
    let Some(block) = f.tree.child(fin, K::Block) else { return false };
    if f.tree.first_child(block).is_none() {
        return false;
    }
    let Some(expected) = expected_of(cx, tr) else { return false };
    let Some(fin_ty) = block_type(cx, block) else { return false };
    let try_ty = cx.type_of(tr);
    if !known(&fin_ty) || !known(&try_ty) || !matches!(fin_ty, Ty::Class { .. }) || ty::is_class(&fin_ty, "kotlin.Unit") {
        return false;
    }
    if let Some(e) = expected {
        if !known(&e) || e != try_ty {
            return false;
        }
    }
    fin_ty == try_ty
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_labeled = cfg.bool("ignoreLabeled", false);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Try]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(fin) = f.tree.child(n, K::Finally) else { return };
        if typed_finding(cx, n, fin) {
            out.node(f, fin, TYPE_MESSAGE);
        }
        for r in fin + 1..f.tree.end[fin as usize] {
            if f.tree.k(r) != K::Return || (self.ignore_labeled && f.tree.child(r, K::LabelQualifier).is_some()) {
                continue;
            }
            if leaves_enclosing_function(f, fin, r) {
                out.node(f, r, RETURN_MESSAGE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's option, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. (The fixture test of every type rule runs the default options.)
    /// Needs `GREENLIGHT_TEST_CLASSPATH`, as that test does.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("return_from_finally::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ReturnFromFinally");
        for (name, allowed) in [("ignore-labeled", 14)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["ReturnFromFinally".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["ReturnFromFinally"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
