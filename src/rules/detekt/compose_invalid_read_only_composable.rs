//! compose-rules' `InvalidReadOnlyComposable` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//!
//! This rule exists only in the detekt flavour (rules/detekt/.../InvalidReadOnlyComposableCheck.kt) and implements
//! `RequiresAnalysisApi`: it decides from resolved calls and symbols (Kotlin Analysis API), not
//! from syntax. detekt runs such rules only in `--analysis-mode full` (with the project's
//! classpath); in its default light mode, which is how the detekt CLI, the Gradle `detekt` task
//! and the oracles run, the rule is never run and reports nothing. greenlight has no type
//! resolution, so it reproduces light mode: the rule is known, configurable and silent.
//! Measured: the fixture of the original's own tests (cases that report in full mode) gets no
//! finding from detekt 2.0.0-alpha.6 in light mode.

use crate::rules::prelude::*;

/// Off: detekt runs this rule only in full analysis mode (it needs the Analysis API to resolve
/// calls); in the default light mode it reports nothing. Its logic is kept for when greenlight can.
pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "InvalidReadOnlyComposable",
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
}
