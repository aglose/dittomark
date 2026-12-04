//! compose-rules' `ViewModelInjection` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//! Option the rule reads all the same (ComposeKtConfig): `viewModelFactories` (added to the
//! default factory names).

use super::compose_parameter_naming::{callee_text, config_list, defined_in_interface, is_composable, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ViewModelInjection",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_KNOWN_VIEW_MODEL_FACTORIES: &[&str] = &[
    "viewModel",          // AAC VM
    "weaverViewModel",    // Weaver (Twitter in-house)
    "hiltViewModel",      // Hilt
    "injectedViewModel",  // Whetstone
    "mavericksViewModel", // Mavericks
    "tangleViewModel",    // Tangle (Anvil extensions)
    "metroViewModel",     // Metro (expected name)
    "anvilViewModel",     // Anvil (expected name)
];

const KNOWN_NAVIGATION_CALL_EXPRESSIONS: &[&[u8]] = &[b"composable", b"NavHost"];

fn error_message(factory_name: &str) -> String {
    format!(
        "Implicit dependencies of composables should be made explicit.\n\
Usages of {factory_name} to acquire a ViewModel should be done in composable default parameters, so that it is more testable and flexible.\n\
See https://mrmans0n.github.io/compose-rules/rules/#viewmodels for more information."
    )
}

pub struct Rule {
    view_model_factories: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { view_model_factories: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.view_model_factories = config_list(cfg, "viewModelFactories");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    /// The original takes every property anywhere in a composable's block body (nested
    /// functions, lambdas and classes included) whose direct child is a call to a known factory,
    /// unless a `composable(…)` / `NavHost(…)` call lies between that call and the body. Here
    /// each property walks up to the bodies around it, and is reported once for each composable
    /// function (not an override, not declared in an interface) whose body it is in.
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `findDirectChildrenByClass<KtCallExpression>()`: the initializer, when it is a plain call.
        let Some(call) = tree.children(n).find(|&c| tree.k(c) == K::Call) else { return };
        let Some(callee) = callee_text(f, call) else { return };
        let known = DEFAULT_KNOWN_VIEW_MODEL_FACTORIES.iter().any(|d| d.as_bytes() == callee)
            || self.view_model_factories.iter().any(|d| d.as_bytes() == callee);
        if !known {
            return;
        }
        let mut navigation = false;
        let mut cur = tree.parent_of(call);
        while let Some(a) = cur {
            let parent = tree.parent_of(a);
            match tree.k(a) {
                K::Call if !navigation => {
                    navigation = callee_text(f, a).map_or(false, |c| KNOWN_NAVIGATION_CALL_EXPRESSIONS.contains(&c));
                }
                K::Block if !navigation => {
                    if let Some(fun) = parent.filter(|&p| matches!(tree.k(p), K::Fun | K::SecondaryConstructor)) {
                        if is_composable(f, fun) && !is_override(f, fun) && !defined_in_interface(f, fun) {
                            report_at_name(f, n, out, error_message(std::str::from_utf8(callee).unwrap_or("")));
                        }
                    }
                }
                _ => {}
            }
            cur = parent;
        }
    }
}
