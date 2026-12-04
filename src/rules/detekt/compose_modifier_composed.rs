//! compose-rules' `ModifierComposed` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_common as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierComposed",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    types: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { types: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "Using composed for modifiers is not recommended anymore, due to the performance issues it creates.\nYou should consider migrating this modifier to be based on Modifier.Node instead.\nSee https://mrmans0n.github.io/compose-rules/rules/#avoid-modifier-extension-factory-functions for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
    }

    // `visitFunction` on every `KtFunction`; only a named function can have a receiver.
    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_modifier_receiver(f, n, &self.types) || cx::is_composable(f, n) {
            return;
        }
        let is_composed = |e: u32| f.tree.k(e) == K::Call && cx::callee_text(f, e) == Some(b"composed");
        match body_expression(f, n) {
            Some(b) if f.tree.k(b) == K::Block => {
                // A `return composed { … }` among the block's own statements.
                let returns = f.tree.children(b).filter(|&s| f.tree.k(s) == K::Return).any(|r| {
                    f.tree.children(r).find(|&c| f.tree.k(c) != K::LabelQualifier).map_or(false, is_composed)
                });
                if returns {
                    cx::report_at_name(f, n, out, MSG);
                }
            }
            Some(e) if is_composed(e) => cx::report_at_name(f, n, out, MSG),
            _ => {}
        }
    }
}
