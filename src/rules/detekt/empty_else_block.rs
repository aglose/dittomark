//! detekt `EmptyElseBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyElseBlock.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};
use super::empty_if_block::{empty_semi_sig, lone_semicolon_follows};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyElseBlock",
    origin: Origin::Detekt,
    set: "empty-blocks",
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
        &[K::If]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `expression.else`: the expression in the `else` container.
        match tree.child(n, K::Else).and_then(|e| tree.first_child(e)) {
            Some(els) => {
                if is_empty_block(f, els) {
                    out.node(f, els, EMPTY_BLOCK);
                }
            }
            // No `else` expression. detekt's
            //     expression.`else`?.addFindingIfBlockExprIsEmpty() ?: checkThenBodyForLoneSemicolon(…)
            // takes the right-hand side not only for `else ;` but for every `if` that has no
            // `else` at all, so an `if` statement directly followed by a `;` (`if (a) b();`) is
            // reported as an empty else block. Reproduced as is.
            None => {
                if lone_semicolon_follows(f, n) {
                    out.node(f, n, "This else block is empty and can be removed.");
                    if let Some((s, e)) = empty_semi_sig(f, n) {
                        out.sig_span(s, e);
                    }
                }
            }
        }
    }
}
