//! detekt `EmptyFinallyBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyFinallyBlock.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyFinallyBlock",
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
        &[K::Finally]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `finallySection.finalExpression`: its block.
        let Some(block) = f.tree.child(n, K::Block) else { return };
        if !is_empty_block(f, block) {
            return;
        }
        out.node(f, block, EMPTY_BLOCK);
    }
}
