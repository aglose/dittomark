//! detekt `EmptyIfBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyIfBlock.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyIfBlock",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

/// `EmptyRule.checkThenBodyForLoneSemicolon`: the `if` expression's next sibling in the
/// compiler's tree is a `;` token.
///
/// That is narrower and odder than "a semicolon comes next", in three ways.
///
/// - The `;` must be a child of the same element as the `if`, which depends on where Kotlin's
///   parser consumes it: in a block, after a statement; in a function or accessor with an
///   expression body, after the body (`parseFunctionBody`); in a member or top-level property,
///   after the initializer (`parseProperty`, not for local properties; destructuring declarations
///   included, which the parser accepts at top level and in a class); and in the `then` branch
///   of an enclosing `if`, when `; else` follows (`parseIf`). Anywhere else (a loop's body, a
///   `when` entry, a local property, under a label, an annotation or an operator) the `;` follows
///   an enclosing element instead and the `if` has no next sibling.
/// - Nothing may lie between: whitespace and comments are siblings too. `if (a) b() ;` has no
///   lone semicolon, `if (a) b();` has one.
/// - Unless the `if` ends in a missing branch or loop body (`if (a) ;`, `if (a) b else ;`,
///   `if (a) while (c) ;`, `if (a) x = if (c) ;`): the parser closes that empty element, and
///   every element ending with it, right before the `;`, so whitespace and comments before the
///   `;` end up inside the `if`.
pub(super) fn lone_semicolon_follows(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let next = tree.tok_end[n as usize];
    if next as usize >= f.toks().len() {
        return false;
    }
    let semi = f.tok(next);
    if semi.kind != T::Semi {
        return false;
    }
    let Some(parent) = tree.parent_of(n) else { return false };
    let sibling = match tree.k(parent) {
        K::Block | K::Fun | K::PropertyAccessor => true,
        // A destructuring declaration goes through `parseProperty` too.
        K::Property | K::DestructuringDeclaration => !is_local(f, parent),
        // The `;` of `if (x) <this if>; else …`, which belongs to the enclosing `if`.
        K::Then => tree.parent_of(parent).map_or(false, |outer| next < tree.tok_end[outer as usize]),
        _ => false,
    };
    if !sibling {
        return false;
    }
    // The last node of the subtree is an empty branch or body, sitting where the `if` ends.
    let last = tree.end[n as usize] - 1;
    let ends_empty = matches!(tree.k(last), K::Then | K::Else | K::Body) && tree.tok_end[last as usize] <= tree.tok_start[last as usize] && tree.tok_start[last as usize] == next;
    ends_empty || semi.start == f.span(n).1
}

/// Signature span end for a control-structure node whose empty `Then`/`Else`/`Body` container sits
/// right before a `;` token (so Kotlin PSI includes whitespace between the header/keyword and `;`).
pub(super) fn empty_semi_sig(f: &KtFile, n: u32) -> Option<(u32, u32)> {
    let tree = f.tree;
    let next = tree.tok_end[n as usize];
    if (next as usize) >= f.toks().len() || f.tok(next).kind != T::Semi {
        return None;
    }
    let last = tree.end[n as usize] - 1;
    let ends_empty = matches!(tree.k(last), K::Then | K::Else | K::Body)
        && tree.tok_end[last as usize] <= tree.tok_start[last as usize]
        && tree.tok_start[last as usize] == next;
    let semi_start = f.tok(next).start;
    if ends_empty && semi_start > f.span(n).1 {
        Some((psi_start(f, n), semi_start))
    } else {
        None
    }
}

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `expression.then`: the expression in the `then` container, absent in `if (a) ;` and
        // `if (a) else b`.
        match tree.child(n, K::Then).and_then(|t| tree.first_child(t)) {
            Some(then) => {
                if is_empty_block(f, then) {
                    out.node(f, then, EMPTY_BLOCK);
                }
            }
            // No `then` expression: detekt reports the whole `if`, but only if a `;` is its next
            // sibling. So `if (a) ;` is reported and `if (a) ; else b` is not (that `;` is inside
            // the `if`), unless another one follows: `if (a) ; else b;`.
            None => {
                if lone_semicolon_follows(f, n) {
                    out.node(f, n, "This if block is empty and can be removed.");
                    if let Some((s, e)) = empty_semi_sig(f, n) {
                        out.sig_span(s, e);
                    }
                }
            }
        }
    }
}
