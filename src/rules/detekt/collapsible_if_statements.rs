//! detekt `CollapsibleIfStatements` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/CollapsibleIfStatements.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CollapsibleIfStatements",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Two if statements which could be collapsed were detected. These statements can be merged to improve readability.";

/// Whether a node is a `KtExpression` in the compiler's tree: the expressions, and also every
/// declaration, a parameter, a function literal and an operator reference. Not the containers
/// (`Then`, `Condition`, argument and parameter lists, label qualifiers), types or annotations.
fn is_kt_expression(k: K) -> bool {
    is_expression(k)
        || matches!(
            k,
            K::Class
                | K::ObjectDeclaration
                | K::Property
                | K::DestructuringDeclaration
                | K::DestructuringEntry
                | K::TypeAlias
                | K::PrimaryConstructor
                | K::SecondaryConstructor
                | K::ClassInitializer
                | K::EnumEntry
                | K::PropertyAccessor
                | K::ValueParameter
                | K::TypeParameter
                | K::FunctionLiteral
                | K::OperationRef
        )
}

/// `KtIfExpression.else == null`: no `else`, or an `else` with nothing after it.
#[inline]
fn has_no_else(f: &KtFile, iff: u32) -> bool {
    f.tree.child(iff, K::Else).map_or(true, |e| f.tree.first_child(e).is_none())
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // Not the body of an `if`, an `else` or a loop (`KtContainerNodeForControlStructureBody`).
        if tree.parent_of(n).map_or(false, |p| matches!(tree.k(p), K::Then | K::Else | K::Body)) {
            return;
        }
        let Some(then) = tree.child(n, K::Then).and_then(|t| tree.first_child(t)) else { return };
        // The branch's only expression child is an `if` without `else`.
        //
        // Quirk: detekt asks this of the branch whatever it is, not only of a block, so
        // `if (a) (if (b) x)`, `if (a) return if (b) x` and `if (a) l@ if (b) x` are reported
        // too: each has the inner `if` as its only expression child. `if (a) if (b) x` is not:
        // an `if`'s children are containers, not expressions.
        let mut kids = tree.children(then).filter(|&c| is_kt_expression(tree.k(c)));
        let Some(only) = kids.next() else { return };
        if tree.k(only) != K::If || kids.next().is_some() {
            return;
        }
        if has_no_else(f, only) && has_no_else(f, n) {
            out.node(f, n, MESSAGE);
            if let Some((s, e)) = super::empty_if_block::empty_semi_sig(f, n) {
                out.sig_span(s, e);
            }
        }
    }
}
