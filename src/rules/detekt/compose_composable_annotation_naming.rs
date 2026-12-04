//! compose-rules' `ComposableAnnotationNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_common::{annotation_callee_text, annotation_entries, contains, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ComposableAnnotationNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "Composable annotations (e.g. tagged with `@ComposableTargetMarker`) should have the `Composable` suffix.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-composable-annotations-properly for more information.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    // `visitClass`: every KtClass, enum entries included: the parser takes the soft keyword
    // `annotation` before an entry's name as a modifier (`@ComposableTargetMarker annotation A,`),
    // and `isAnnotation()` asks only for that modifier.
    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !f.has_modifier(n, Soft::Annotation) {
            return;
        }
        if !annotation_entries(f, n).any(|e| contains(annotation_callee_text(f, e), b"ComposableTargetMarker")) {
            return;
        }
        // `nameAsSafeName`: a class without a name is `<no name provided>`, which is reported too.
        if !f.name(n).map_or(false, |name| name.ends_with(b"Composable")) {
            report_at_name(f, n, out, MSG);
        }
    }
}
