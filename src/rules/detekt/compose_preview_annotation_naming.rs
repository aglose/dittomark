//! compose-rules' `PreviewAnnotationNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_common::{is_preview, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PreviewAnnotationNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const PREVIEW_ANNOTATION_DOES_NOT_START_WITH_PREVIEW: &str = "MultiPreview annotations should start with `Preview` as prefix.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-multipreview-annotations-properly for more information.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        // `KtEnumEntry` is a `KtClass`: `visitEnumEntry` defaults to `visitClass`, so an entry with
        // an `annotation` modifier is one too.
        &[K::Class, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `visitClass`: an `annotation class` (or enum entry) carrying a preview annotation.
        if !f.has_modifier(n, Soft::Annotation) || !is_preview(f, n) {
            return;
        }
        // `nameAsSafeName`: a class without a name is `<no name provided>`.
        let name = f.name(n).unwrap_or(b"<no name provided>");
        if !name.starts_with(b"Preview") {
            report_at_name(f, n, out, PREVIEW_ANNOTATION_DOES_NOT_START_WITH_PREVIEW.to_string());
        }
    }
}
