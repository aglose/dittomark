//! detekt `EmptyInitBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyInitBlock.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::{is_empty_block, EMPTY_BLOCK};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyInitBlock",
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
        &[K::ClassInitializer]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `initializer.body`: its block.
        let Some(block) = f.tree.child(n, K::Block) else { return };
        if !is_empty_block(f, block) {
            return;
        }
        // detekt's `visitClassInitializer` does not call super, so its visitor never descends into
        // an initializer: an `init` nested in another (in a local class or an object literal) is
        // never looked at.
        if f.tree.ancestor(n, &[K::ClassInitializer]).is_some() {
            return;
        }
        out.node(f, block, EMPTY_BLOCK);
    }
}
