//! compose-rules' `LambdaParameterEventTrailing` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   contentEmitters / contentEmittersDenylist / customModifiers: (none)
//!
//! The original's checks are side-effect free; they run here cheapest first.

use super::compose_common::{
    has_default_value, is_composable, is_composable_function, is_lambda, is_modifier_param, modifier_type_names, Emitters, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LambdaParameterEventTrailing",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Lambda parameters in a @Composable that are for events (e.g. onClick, onChange, etc) and are required (they don't have a default value) should not be used as the trailing parameter.\n\
Composable functions that emit content usually reserve the trailing lambda syntax for the content slot, and that can lead to an assumption that other composables can be used in that lambda.\n\
See https://mrmans0n.github.io/compose-rules/rules/#avoid-using-the-trailing-lambda-for-event-lambdas-in-ui-composables for more information.";

pub struct Rule {
    emitters: Emitters,
    /// `modifierTypeNames`: `Modifier`, `GlanceModifier` and `customModifiers`.
    modifier_types: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { emitters: Emitters::default(), modifier_types: Vec::new() };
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
        self.modifier_types = modifier_type_names(cfg);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable_function(f, n) {
            return;
        }
        let Some(trailing) = value_params(f, n).last() else { return };
        // A function type (or a nullable one), not `@Composable`, without a default, named `on…`.
        let Some(tr) = declared_type(f, trailing) else { return };
        if !is_lambda(f, tr, &[]) || is_composable(f, tr) || has_default_value(f, trailing) {
            return;
        }
        if !f.name(trailing).map_or(false, |s| s.starts_with(b"on")) {
            return;
        }
        // A modifier parameter, and content emitted.
        if !value_params(f, n).any(|p| is_modifier_param(f, p, &self.modifier_types)) {
            return;
        }
        if !self.emitters.function_emits_content(f, n) {
            return;
        }
        report_at_name(f, trailing, out, MSG);
    }
}
