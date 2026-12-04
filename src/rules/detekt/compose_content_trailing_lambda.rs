//! compose-rules' `ContentTrailingLambda` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   treatAsLambda / treatAsComposableLambda: (none)

use super::compose_common::{cfg_set, is_composable_function, is_composable_lambda, LambdaTypes, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ContentTrailingLambda",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "A @Composable `content` parameter should be moved to be the trailing lambda in a composable function.\n\
See https://mrmans0n.github.io/compose-rules/rules/#slots-for-main-content-should-be-the-trailing-lambda for more information.";

pub struct Rule {
    treat_as_lambda: Vec<String>,
    treat_as_composable_lambda: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { treat_as_lambda: Vec::new(), treat_as_composable_lambda: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.treat_as_lambda = cfg_set(cfg, "treatAsLambda");
        self.treat_as_composable_lambda = cfg_set(cfg, "treatAsComposableLambda");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable_function(f, n) {
            return;
        }
        // `filter { name == "content" }.singleOrNull { composable lambda }`: exactly one.
        let mut types: Option<LambdaTypes> = None;
        let mut candidate = None;
        let mut last = None;
        for p in value_params(f, n) {
            last = Some(p);
            if f.name(p) != Some(b"content") {
                continue;
            }
            let Some(tr) = declared_type(f, p) else { continue };
            let lt: &LambdaTypes = types.get_or_insert_with(|| LambdaTypes::of(f, &self.treat_as_lambda, &self.treat_as_composable_lambda));
            if is_composable_lambda(f, tr, lt) {
                if candidate.is_some() {
                    return;
                }
                candidate = Some(p);
            }
        }
        if let Some(c) = candidate {
            if Some(c) != last {
                report_at_name(f, c, out, MSG);
            }
        }
    }
}
