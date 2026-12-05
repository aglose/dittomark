//! detekt `UnusedUnaryOperator` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/UnusedUnaryOperator.kt
//! Default options: {}
//!
//! A rule of the second pass (detekt runs it only with full analysis). `+ x` or `- x` that
//! starts a line, whose value (with the binary expressions it is the left end of: `+ 3 + 4`) is
//! not used, and whose operator resolves to no function: the line was meant to continue the
//! expression above (`val x = 1 + 2` / `+ 3`). "This '+ 3' is not used".
//!
//! The compiler resolves the operator to no symbol only where it folds it into a constant: a
//! sign before an `Int` literal, parenthesized or not (the real detekt reports `- (3)` and
//! `+ 0x10`, and not `- 3L` or `- 3.0`). On any other operand it calls `unaryPlus` or `unaryMinus`, and
//! detekt reports nothing. Whether the value is used is decided from where the expression
//! stands: a statement of a block that is not its last, or the last of a function's block body,
//! of an `init` block or of a loop's body. Anywhere else (the last statement of a lambda, of an
//! `if` or `when` branch, …) the value may be used, and nothing is reported (detekt reports the
//! last statement of a lambda whose result is `Unit`: a miss here).

use crate::rules::prelude::*;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnusedUnaryOperator",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// Whether a statement's value is certainly not used.
fn unused(f: &KtFile, stmt: u32) -> bool {
    let Some(block) = f.tree.parent_of(stmt).filter(|&b| f.tree.k(b) == K::Block) else { return false };
    let last = statements(f, block).last();
    if last != Some(stmt) {
        return true;
    }
    // The last statement of a block whose value is never used: a function's block body, an
    // `init` block, a loop's body.
    match f.tree.parent_of(block).map(|p| (p, f.tree.k(p))) {
        Some((_, K::Fun | K::ClassInitializer)) => true,
        Some((body, K::Body)) => f.tree.parent_of(body).is_some_and(|l| matches!(f.tree.k(l), K::For | K::While | K::DoWhile)),
        _ => false,
    }
}

/// An `Int` literal, which the compiler folds a sign into (`-1`, `+ 0x10`, `- (3)`); not a
/// `Long`, unsigned or floating-point one, whose sign is a call of `unaryMinus`.
fn int_literal(f: &KtFile, e: u32) -> bool {
    let e = deparenthesize(f, e);
    f.tree.k(e) == K::IntConst && !f.text(e).last().is_some_and(|c| matches!(c, b'L' | b'l' | b'u' | b'U'))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Prefix]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if !matches!(f.op_kind(n), T::Plus | T::Minus) {
            return;
        }
        let Some(base) = f.tree.children(n).find(|&c| f.tree.k(c) != K::OperationRef) else { return };
        if !int_literal(f, base) {
            return;
        }
        if !f.tok(f.tree.tok_start[n as usize]).nl_before() {
            return;
        }
        let mut outer = n;
        while let Some(p) = f.tree.parent_of(outer).filter(|&p| f.tree.k(p) == K::Binary) {
            outer = p;
        }
        if unused(f, outer) {
            out.node(f, n, format!("This '{}' is not used", f.text_str(outer)));
        }
    }
}
