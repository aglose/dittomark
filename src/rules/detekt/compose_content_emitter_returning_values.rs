//! compose-rules' `ContentEmitterReturningValues` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   contentEmitters / contentEmittersDenylist: (none)
//!
//! The original counts, for every composable of the file with a block body and no receiver, the
//! content it emits (`uiEmitterCount`), then refines the counts until they settle
//! (`refineComposableToEmissionCountMapping`), and reports those left above zero that return a
//! value. Quirks kept: each refining pass *replaces* a count with the number of the body's
//! direct call statements that emit or call a composable of the file (by name, the last one in
//! breadth-first order winning) whose count is above zero, so content emitted only inside an
//! `if` or a loop drops out after the first pass.

use super::compose_common::{bfs_key, has_block_body, has_receiver_type, is_composable_function, refine_emission_counts, report_at_name, returns_value, ui_emitter_count, Emitters};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ContentEmitterReturningValues",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Composable functions should either emit content into the composition or return a value, but not both.\n\
If a composable should offer additional control surfaces to its caller, those control surfaces or callbacks should be provided as parameters to the composable function by the caller.\n\
See https://mrmans0n.github.io/compose-rules/rules/#do-not-emit-content-and-return-a-result for more information.";

pub struct Rule {
    emitters: Emitters,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { emitters: Emitters::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.emitters = Emitters::from_config(cfg);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let candidate = |n: u32| {
            matches!(f.tree.k(n), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor)
                && is_composable_function(f, n)
                && has_block_body(f, n)
                && !has_receiver_type(f, n)
        };
        // Only a composable that returns a value can be reported: without one, nothing to count.
        if !(0..f.tree.len()).any(|n| candidate(n) && returns_value(f, n)) {
            return;
        }
        let mut funs: Vec<(u32, u32)> = (0..f.tree.len()).filter(|&n| candidate(n)).map(|n| bfs_key(f, n)).collect();
        funs.sort_unstable();
        let mut mapping: Vec<(u32, i64)> = funs.into_iter().map(|(_, fun)| (fun, ui_emitter_count(f, &self.emitters, fun))).collect();
        refine_emission_counts(f, &self.emitters, &mut mapping);
        for &(fun, count) in &mapping {
            if count > 0 && returns_value(f, fun) {
                report_at_name(f, fun, out, MSG);
            }
        }
    }
}
