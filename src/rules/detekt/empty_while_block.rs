//! detekt `EmptyWhileBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyWhileBlock.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyWhileBlock",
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
        &[K::While]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `expression.body`: the expression inside the loop's body container (none for `while (…);`).
        let Some(block) = f.tree.child(n, K::Body).and_then(|b| f.tree.first_child(b)) else { return };
        if !is_empty_block(f, block) {
            return;
        }
        out.node(f, block, EMPTY_BLOCK);
    }
}
