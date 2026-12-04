//! compose-rules' `RememberMissing` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_parameter_naming::{callee_text, is_composable_function};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RememberMissing",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const METHODS_THAT_NEED_REMEMBERING: &[&str] = &[
    "derivedStateOf",
    "mutableStateOf",
    // Primitives
    "mutableIntStateOf",
    "mutableFloatStateOf",
    "mutableDoubleStateOf",
    "mutableLongStateOf",
    // Primitive Lists
    "mutableIntListOf",
    "mutableLongListOf",
    "mutableFloatListOf",
    // Primitive Sets
    "mutableIntSetOf",
    "mutableLongSetOf",
    "mutableFloatSetOf",
    // Primitive Maps
    "mutableIntIntMapOf",
    "mutableIntLongMapOf",
    "mutableIntFloatMapOf",
    "mutableLongIntMapOf",
    "mutableLongLongMapOf",
    "mutableLongFloatMapOf",
    "mutableFloatIntMapOf",
    "mutableFloatLongMapOf",
    "mutableFloatFloatMapOf",
];

fn error_message(name: &str) -> String {
    format!(
        "Using `{name}` in a @Composable function without it being inside of a remember function.\n\
If you don't remember the state instance, a new state instance will be created when the function is recomposed.\n\
See https://mrmans0n.github.io/compose-rules/rules/#state-should-be-remembered-in-composables for more information."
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

    /// As RememberContentMissing: each state factory call walks up and is reported once for every
    /// enclosing composable function with no `remember…` / `retain` call between the two.
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(callee) = callee_text(f, n) else { return };
        if !(callee.starts_with(b"mutable") || callee == b"derivedStateOf") {
            return;
        }
        let Some(&name) = METHODS_THAT_NEED_REMEMBERING.iter().find(|m| m.as_bytes() == callee) else { return };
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
