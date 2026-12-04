//! compose-rules' `MultipleEmitters` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_common as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MultipleEmitters",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    emitters: cx::Emitters,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { emitters: cx::Emitters::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "Composable functions should only be emitting content into the composition from one source at their top level.\nSee https://mrmans0n.github.io/compose-rules/rules/#do-not-emit-multiple-pieces-of-content for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.emitters = cx::Emitters::from_config(cfg);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        // The file's named functions in breadth-first order (`findAllChildrenByClass`): the
        // order decides which of two composables with one name the refinement passes use.
        let mut keyed: Vec<(u32, u32)> = (0..tree.len())
            .filter(|&c| {
                tree.k(c) == K::Fun
                    && cx::is_composable(f, c)
                    // `hasBlockBody()`: no `=` (a function without a body counts too).
                    && f.own_token(c, T::Eq).is_none()
                    && !cx::has_any_context_arguments(f, c)
                    && receiver_type(f, c).is_none()
            })
            .map(|c| cx::bfs_key(f, c))
            .collect();
        keyed.sort_unstable();
        let composables: Vec<u32> = keyed.into_iter().map(|(_, c)| c).collect();
        if composables.is_empty() {
            return;
        }
        let mut mapping: Vec<(u32, i64)> = composables.iter().map(|&c| (c, cx::ui_emitter_count(f, &self.emitters, c))).collect();
        let direct: Vec<u32> = mapping.iter().filter(|(_, v)| *v > 1).map(|(c, _)| *c).collect();
        for &c in &direct {
            cx::report_at_name(f, c, out, MSG);
        }
        cx::refine_emission_counts(f, &self.emitters, &mut mapping);
        for &(c, v) in &mapping {
            if v > 1 && !direct.contains(&c) {
                cx::report_at_name(f, c, out, MSG);
            }
        }
    }
}
