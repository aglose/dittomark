//! compose-rules' `ComposableNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   allowedComposableFunctionNames: (none)
//!
//! The rule's class is `Naming`. Its own `isSuppressed("ComposableNaming")` check (a
//! `@Suppress("ComposableNaming")` on the function or around it) is a subset of what detekt's
//! suppression, applied by the engine, already does for this id.

use super::compose_composable_annotation_naming::{report_at_name, cfg_set, fun_name, has_block_body, has_receiver_type, is_composable_function, returns_value};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComposableNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const CAPITALIZED: &str = "Composable functions that return Unit should start with an uppercase letter.\n\
They are considered declarative entities that can be either present or absent in a composition and therefore follow the naming rules for classes.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-composable-functions-properly for more information.";

const LOWERCASE: &str = "Composable functions that return a value should start with a lowercase letter.\n\
While useful and accepted outside of @Composable functions, this factory function convention has drawbacks that set inappropriate expectations for callers when used with @Composable functions.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-composable-functions-properly for more information.";

pub struct Rule {
    allowed: Vec<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        // A pattern Kotlin's Regex rejects makes the original throw; here it never matches.
        self.allowed = cfg_set(cfg, "allowedComposableFunctionNames").iter().filter_map(|p| Regex::new(p).ok()).collect();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable_function(f, n) || !has_block_body(f, n) {
            return;
        }
        if f.has_modifier(n, Soft::Operator) || f.has_modifier(n, Soft::Override) {
            return;
        }
        let Some(name) = fun_name(f, n).filter(|s| !s.is_empty()) else { return };
        let Ok(name) = std::str::from_utf8(name) else { return };
        // `functionName.first()` is a UTF-16 unit: a character outside the BMP is a surrogate,
        // neither upper nor lower case.
        let first = name.chars().next().unwrap();
        let (upper, lower) = if (first as u32) > 0xFFFF { (false, false) } else { (java::is_upper_case(first), java::is_lower_case(first)) };
        if returns_value(f, n) {
            if upper && !self.allowed.iter().any(|r| r.matches(name)) {
                report_at_name(f, n, out, LOWERCASE);
            }
        } else if lower && !has_receiver_type(f, n) {
            report_at_name(f, n, out, CAPITALIZED);
        }
    }
}
