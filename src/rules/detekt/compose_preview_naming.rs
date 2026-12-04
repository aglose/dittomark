//! compose-rules' `PreviewNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//! Option the rule reads all the same (ComposeKtConfig): `previewNamingStrategy` (`suffix`, the
//! default and the fallback for any other value; `prefix`; `anywhere`).

use super::compose_parameter_naming::{has_preview_wrapper, is_composable, is_preview, report_at_name, safe_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PreviewNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const PREVIEW_DOES_NOT_START_WITH_PREVIEW: &str = "Preview functions should have `Preview` as prefix, per your project's configuration.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-previews-properly for more information.";
const PREVIEW_DOES_NOT_END_WITH_PREVIEW: &str = "Preview functions should have `Preview` as suffix, per your project's configuration.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-previews-properly for more information.";
const PREVIEW_DOES_NOT_CONTAIN_PREVIEW: &str = "Preview functions should contain `Preview` in their names, per your project's configuration.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-previews-properly for more information.";

#[derive(Clone, Copy, PartialEq)]
enum Strategy {
    Suffix,
    Prefix,
    Anywhere,
}

pub struct Rule {
    strategy: Strategy,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { strategy: Strategy::Suffix };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        // Any other value is `suffix`.
        self.strategy = match cfg.str("previewNamingStrategy", "suffix").as_str() {
            "prefix" => Strategy::Prefix,
            "anywhere" => Strategy::Anywhere,
            _ => Strategy::Suffix,
        };
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !is_composable(f, n) || !is_preview(f, n) || has_preview_wrapper(f, n) {
            return;
        }
        let name = safe_name(f, n);
        let msg = match self.strategy {
            Strategy::Suffix if !name.ends_with(b"Preview") => PREVIEW_DOES_NOT_END_WITH_PREVIEW,
            Strategy::Prefix if !name.starts_with(b"Preview") => PREVIEW_DOES_NOT_START_WITH_PREVIEW,
            Strategy::Anywhere if !name.windows(7).any(|w| w == b"Preview") => PREVIEW_DOES_NOT_CONTAIN_PREVIEW,
            _ => return,
        };
        report_at_name(f, n, out, msg.to_string());
    }
}
