//! compose-rules' `PreviewPublic` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_parameter_naming::{is_composable, is_preview, is_public, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PreviewPublic",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const COMPOSABLES_PREVIEW_SHOULD_NOT_BE_PUBLIC: &str = "Composables annotated with @Preview that are used only for previewing the UI should not be public.\n\
See https://mrmans0n.github.io/compose-rules/rules/#preview-composables-should-not-be-public for more information.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `isPublic` is the compiler's: a local function is never public, whatever its modifiers.
        if is_composable(f, n) && is_preview(f, n) && is_public(f, n) {
            report_at_name(f, n, out, COMPOSABLES_PREVIEW_SHOULD_NOT_BE_PUBLIC.to_string());
        }
    }
}
