//! compose-rules' `CompositionLocalNaming` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//!
//! The original visits the file and checks every `KtProperty` in it; here each property is a node.

use super::compose_common::{declares_composition_local, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CompositionLocalNaming",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MSG: &str = "CompositionLocals should be named using the `Local` prefix as an adjective, followed by a descriptive noun.\n\
See https://mrmans0n.github.io/compose-rules/rules/#naming-compositionlocals-properly for more information.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !declares_composition_local(f, n) {
            return;
        }
        // `nameIdentifier?.text`: the name as written, so a backticked name never starts with it.
        if f.name_node(n).map_or(false, |nm| f.text(nm).starts_with(b"Local")) {
            return;
        }
        report_at_name(f, n, out, MSG);
    }
}
