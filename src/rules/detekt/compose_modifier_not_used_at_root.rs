//! compose-rules' `ModifierNotUsedAtRoot` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierNotUsedAtRoot",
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

const MSG: &str = "The main Modifier of a @Composable should be applied once as a first modifier in the chain to the root-most layout in the component implementation.\nYou should move the modifier usage to the appropriate parent Composable.\nSee https://mrmans0n.github.io/compose-rules/rules/#modifiers-should-be-used-at-the-top-most-layout-of-the-component for more information.";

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
        // Only the main modifier: the parameter `modifierParameter` picks must be `modifier`.
        let Some(modifier) = cx::modifier_parameter(f, n, &self.types) else { return };
        if f.name(modifier) != Some(b"modifier") {
            return;
        }
        let Some(code) = body_block(f, n) else { return };
        let modifiers = cx::obtain_all_modifier_names(f, code, b"modifier");
        for c in f.tree.descendants(code) {
            if f.tree.k(c) != K::Call || !cx::callee_starts_upper(f, c) {
                continue;
            }
            let args = cx::arguments_using_modifiers(f, c, &modifiers, &self.types);
            if args.is_empty() {
                continue;
            }
            // The modifier names that a function or lambda between the call and the composable
            // takes as parameters.
            let mut shadowed: Vec<&[u8]> = Vec::new();
            let mut p = f.tree.parent_of(c);
            while let Some(a) = p {
                if a == n {
                    break;
                }
                if cx::is_function_kind(f.tree.k(a)) {
                    for vp in value_params(f, a) {
                        for name in cx::param_names(f, vp) {
                            if modifiers.contains(&name) {
                                shadowed.push(name);
                            }
                        }
                    }
                }
                p = f.tree.parent_of(a);
            }
            let usage = args
                .iter()
                .copied()
                .find(|&arg| {
                    let Some(e) = cx::arg_expr(f, arg) else { return true };
                    let e = deparenthesize(f, e);
                    match f.tree.k(e) {
                        k if cx::is_reference(k) => !shadowed.contains(&f.text(e)),
                        K::DotQualified => !shadowed.contains(&f.text(cx::root_expression(f, e))),
                        _ => true,
                    }
                })
                .unwrap_or(args[0]);
            if cx::is_fully_shadowed(f, c, &modifiers, n, &self.types) {
                continue;
            }
            // A call above it (below the body) that emits content, before any denylisted one.
            let mut emits_above = false;
            let mut p = f.tree.parent_of(c);
            while let Some(a) = p {
                if a == code {
                    break;
                }
                if f.tree.k(a) == K::Call {
                    if self.emitters.in_denylist(f, a) {
                        break;
                    }
                    if self.emitters.call_emits(f, a) {
                        emits_above = true;
                        break;
                    }
                }
                p = f.tree.parent_of(a);
            }
            if emits_above {
                out.node(f, usage, MSG);
            }
        }
    }
}
