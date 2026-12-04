//! compose-rules' `ComposableNestingDepth` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   active: false (opt-in)
//!   composableNestingDepthThreshold: 3
//!   contentEmitters / contentEmittersDenylist: (none)

use super::compose_composable_annotation_naming::{report_at_name, fun_body_expression, is_composable_function, Emitters};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComposableNestingDepth",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "This @Composable function nests content emitters more deeply than the configured threshold. Extract inner sections into dedicated private @Composable functions to keep the structure readable.\n\
See https://mrmans0n.github.io/compose-rules/rules/#avoid-deeply-nested-composables for more information.";

pub struct Rule {
    threshold: i64,
    emitters: Emitters,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { threshold: 3, emitters: Emitters::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.threshold = cfg.int("composableNestingDepthThreshold", 3);
        self.emitters = Emitters::from_config(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable_function(f, n) {
            return;
        }
        let Some(body) = fun_body_expression(f, n) else { return };
        let tree = f.tree;
        let base = i64::from(tree.k(body) == K::Call && self.emitters.call_emits_content(f, body));
        let mut deepest: Option<i64> = None;
        for c in body..tree.end[body as usize] {
            if tree.k(c) != K::Call {
                continue;
            }
            // The call's ancestors up to the body (all of them, when the body is the call itself:
            // `parents.takeWhile { it != body }` then never meets the body).
            let mut nested_declaration = false;
            let mut emitting_ancestors = 0;
            let mut cur = tree.parent_of(c);
            while let Some(a) = cur {
                if a == body {
                    break;
                }
                match tree.k(a) {
                    K::Fun | K::Class | K::ObjectDeclaration | K::EnumEntry => {
                        nested_declaration = true;
                        break;
                    }
                    K::Call if self.emitters.call_emits_content(f, a) => emitting_ancestors += 1,
                    _ => {}
                }
                cur = tree.parent_of(a);
            }
            if nested_declaration || !self.emitters.call_emits_content(f, c) {
                continue;
            }
            let d = base + emitting_ancestors;
            deepest = Some(deepest.map_or(d, |x| x.max(d)));
        }
        if deepest.map_or(false, |d| d > self.threshold) {
            report_at_name(f, n, out, MSG);
        }
    }
}
