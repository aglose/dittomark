//! compose-rules' `RememberContentMissing` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_parameter_naming::{callee_text, is_composable_function};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RememberContentMissing",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

fn error_message(name: &str) -> String {
    format!(
        "Using `{name}` in a @Composable function without it being remembered can cause visual problems, as the content would be recycled when detached from the composition.\n\
See https://mrmans0n.github.io/compose-rules/rules/#movable-content-should-be-remembered for more information."
    )
}

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    /// The original walks every composable function down to its `movableContentOf` /
    /// `movableContentWithReceiverOf` calls (nested functions, lambdas and classes included) and
    /// reports those with no `remember…` / `retain` call between them and the function. Here
    /// each such call walks up instead, and is reported once for every enclosing composable
    /// function it is not remembered in, as the original does (a call in a composable nested in
    /// another is reported twice).
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let name = match callee_text(f, n) {
            Some(b"movableContentOf") => "movableContentOf",
            Some(b"movableContentWithReceiverOf") => "movableContentWithReceiverOf",
            _ => return,
        };
        let mut remembered = false;
        let mut cur = f.tree.parent_of(n);
        while let Some(a) = cur {
            match f.tree.k(a) {
                K::Call if !remembered => {
                    remembered = callee_text(f, a).map_or(false, |c| c.starts_with(b"remember") || c == b"retain");
                }
                _ if !remembered && is_composable_function(f, a) => out.node(f, n, error_message(name)),
                _ => {}
            }
            cur = f.tree.parent_of(a);
        }
    }
}
