//! compose-rules' `StateParam` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_parameter_naming::{matches_generic, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "StateParam",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const STATE_PARAMETER_IN_COMPOSE: &str = "State shouldn't be used as a parameter in a @Composable function, as it encourages components that are not fully stateless.\n\
Instead, pass the snapshot state value and provide event callbacks for changes.\n\
See https://github.com/androidx/androidx/blob/androidx-main/compose/docs/compose-component-api-guidelines.md#statet-as-a-parameter for more information.";

/// The type reference's whole text (annotations included) against
/// `(State<.*>|(Int|Float|Double|Long)State)\??`: a qualified `State`, `MutableState` or an
/// annotated type does not match, nor does one with a line break inside the angle brackets.
fn is_state_type(text: &[u8]) -> bool {
    let t = text.strip_suffix(b"?").unwrap_or(text);
    matches!(t, b"IntState" | b"FloatState" | b"DoubleState" | b"LongState") || matches_generic(text, b"State")
}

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
        if !super::compose_parameter_naming::is_composable(f, n) {
            return;
        }
        for p in value_params(f, n) {
            if f.tree.child(p, K::TypeReference).map_or(false, |t| is_state_type(f.text(t))) {
                report_at_name(f, p, out, STATE_PARAMETER_IN_COMPOSE.to_string());
            }
        }
    }
}
