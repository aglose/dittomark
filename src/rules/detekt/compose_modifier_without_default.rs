//! compose-rules' `ModifierWithoutDefault` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierWithoutDefault",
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

const MSG: &str = "This @Composable function has a modifier parameter but it doesn't have a default value.\nSee https://mrmans0n.github.io/compose-rules/rules/#modifiers-should-have-default-parameters for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        if cx::defined_in_interface(f, n)
            || f.has_modifier(n, Soft::Actual)
            || f.has_modifier(n, Soft::Override)
            || f.has_modifier(n, Soft::Abstract)
            || f.has_modifier(n, Soft::Open)
            || cx::is_modifier_receiver(f, n, &self.types)
        {
            return;
        }
        for p in value_params(f, n) {
            if cx::is_modifier_param(f, p, &self.types) && f.own_token(p, T::Eq).is_none() {
                out.name(f, p, MSG);
            }
        }
    }
}
