//! compose-rules' `MissingNonRestartableComposable` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   ignoresPreviews: true
//!
//! This rule is `RequiresAnalysisApi` in the detekt flavour (rules/detekt/.../
//! MissingNonRestartableComposableCheck.kt): it asks the Analysis API whether the function and
//! the call it delegates to return `Unit`, are `@Composable` symbols and have no ineligible
//! contract. detekt's command line runs in `--analysis-mode light` unless told otherwise, and in
//! light mode it does not run rules that require the Analysis API at all, so the rule reports
//! nothing; that is what greenlight reproduces (measured: the upstream test cases report under
//! `--analysis-mode full` and not under the default).

use crate::rules::prelude::*;

/// Off: detekt runs this rule only in full analysis mode (it needs the Analysis API to resolve
/// calls); in the default light mode it reports nothing. Its logic is kept for when greenlight can.
pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "MissingNonRestartableComposable",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }
    // Runs only under `--analysis-mode full`, which greenlight does not model: nothing to report.
}
