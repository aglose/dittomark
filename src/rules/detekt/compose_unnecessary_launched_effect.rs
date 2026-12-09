//! compose-rules' `UnnecessaryLaunchedEffect` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   allowedCallReceiverTypes: 
//!   allowedCallNames: 
//!
//! Not ported: the detekt flavour declares this rule `RequiresAnalysisApi`, so detekt runs it only in
//! `--analysis-mode full`, where what it reports depends on symbol resolution against the
//! classpath (resolved call targets, expression types). In detekt's default light mode, the mode
//! of greenlight's oracles, it never runs and reports nothing, which is what greenlight does with the
//! rule off. Measured with detekt 2.0.0-alpha.6 and the plugin: no finding in light mode, findings
//! in full mode.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryLaunchedEffect",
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
