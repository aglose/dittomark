//! compose-rules' `ModifierReused` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierReused",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    types: Vec<String>,
    emitters: cx::Emitters,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { types: Vec::new(), emitters: cx::Emitters::default() };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "Modifiers should only be used once and by the root level layout of a Composable. This is true even if appended to or with other modifiers e.g. 'modifier.fillMaxWidth()'.\nUse Modifier (with a capital 'M') to construct a new Modifier that you can pass to other composables.\nSee https://mrmans0n.github.io/compose-rules/rules/#dont-re-use-modifiers for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
        self.emitters = cx::Emitters::from_cfg(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        let Some(code) = body_block(f, n) else { return };
        let mut initial: Vec<&[u8]> = Vec::new();
        for p in value_params(f, n).filter(|&p| cx::is_modifier_param(f, p, &self.types)) {
            if let Some(name) = f.name(p) {
                if !initial.contains(&name) {
                    initial.push(name);
                }
            }
        }
        if initial.is_empty() || !self.emitters.function_emits(f, n) {
            return;
        }
        for name in initial {
            let names = cx::obtain_all_modifier_names(f, code, name);
            let uses = |c: u32| cx::is_using_modifiers(f, c, &names, &self.types) && !cx::is_fully_shadowed(f, c, &names, n, &self.types);
            // Reported once per modifier parameter (`distinct()` is per name).
            let mut reported: Vec<u32> = Vec::new();
            for c in f.tree.descendants(code) {
                if f.tree.k(c) != K::Call || !cx::callee_starts_upper(f, c) || !uses(c) {
                    continue;
                }
                // `walkBackwards` up to the body: the call, each of its ancestors below the body,
                // and the earlier siblings of each; the calls among them that use the modifier.
                // (Its special case for a single use followed by an early `return` never changes
                // a set of one, so it is left out.)
                let mut hits: Vec<u32> = Vec::new();
                let mut x = c;
                while x != code {
                    let Some(parent) = f.tree.parent_of(x) else { break };
                    for s in f.tree.children(parent) {
                        if s > x {
                            break;
                        }
                        if f.tree.k(s) == K::Call && !hits.contains(&s) && uses(s) {
                            hits.push(s);
                        }
                    }
                    x = parent;
                }
                if hits.len() > 1 {
                    for h in hits {
                        if !reported.contains(&h) {
                            reported.push(h);
                            out.node(f, h, MSG);
                        }
                    }
                }
            }
        }
    }
}
