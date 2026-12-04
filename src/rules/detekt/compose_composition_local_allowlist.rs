//! compose-rules' `CompositionLocalAllowlist` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   allowedCompositionLocals: (none)
//!
//! The original visits the file and checks every `KtProperty` in it; here each property is a node.

use super::compose_common::{cfg_set, declares_composition_local, in_set, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CompositionLocalAllowlist",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "CompositionLocals are implicit dependencies and creating new ones should be avoided.\n\
See https://mrmans0n.github.io/compose-rules/rules/#compositionlocals for more information.";

pub struct Rule {
    allowed: Vec<String>,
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
        self.allowed = cfg_set(cfg, "allowedCompositionLocals");
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !declares_composition_local(f, n) {
            return;
        }
        // `nameIdentifier?.text`: the name as written, backticks included.
        if f.name_node(n).map_or(false, |nm| in_set(&self.allowed, f.text(nm))) {
            return;
        }
        report_at_name(f, n, out, MSG);
    }
}
