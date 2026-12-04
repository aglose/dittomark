//! compose-rules' `ModifierNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_common as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierNaming",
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

const ALONE: &str = "Modifier parameters should be called `modifier`.\nSee https://mrmans0n.github.io/compose-rules/rules/#naming-modifiers-properly for more information.";
const MULTIPLE: &str = "Modifier parameters should be called `modifier` or end in `Modifier` if there are more than one in the same @Composable.\nSee https://mrmans0n.github.io/compose-rules/rules/#naming-modifiers-properly for more information.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.types = cx::modifier_type_names(cfg);
    }

    // `visitComposable`: every `KtFunction` with a `@Composable` annotation (constructors too; a
    // lambda's function literal never carries one).
    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        let count = value_params(f, n).filter(|&p| cx::is_modifier_param(f, p, &self.types)).count();
        if count == 1 {
            let p = value_params(f, n).find(|&p| cx::is_modifier_param(f, p, &self.types)).unwrap();
            if f.name(p) != Some(b"modifier") {
                cx::report_at_name(f, p, out, ALONE);
            }
        } else if count > 1 {
            for p in value_params(f, n).filter(|&p| cx::is_modifier_param(f, p, &self.types)) {
                let valid = f.name(p).map_or(false, |name| String::from_utf8_lossy(name).to_lowercase().ends_with("modifier"));
                if !valid {
                    cx::report_at_name(f, p, out, MULTIPLE);
                }
            }
        }
    }
}
