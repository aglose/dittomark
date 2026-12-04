//! compose-rules' `MutableStateParam` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MutableStateParam",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "MutableState shouldn't be used as a parameter in a @Composable function, as it promotes joint ownership over a state between a component and its user.\nIf possible, consider making the component stateless and concede the state change to the caller. If mutation of the parent’s owned property is required in the component, consider creating a ComponentState class with the domain specific meaningful field that is backed by mutableStateOf().\nSee https://mrmans0n.github.io/compose-rules/rules/#do-not-use-mutablestate-as-a-parameter for more information.";

/// The alternatives of `MutableStateRegex` other than `MutableState<.*>`, each followed by `\??`.
const PLAIN: &[&[u8]] = &[
    b"MutableIntState", b"MutableFloatState", b"MutableDoubleState", b"MutableLongState", b"MutableIntList",
    b"MutableLongList", b"MutableFloatList", b"MutableIntSet", b"MutableLongSet", b"MutableFloatSet", b"MutableIntIntMap",
    b"MutableIntLongMap", b"MutableIntFloatMap", b"MutableLongIntMap", b"MutableLongLongMap", b"MutableLongFloatMap",
    b"MutableFloatIntMap", b"MutableFloatLongMap", b"MutableFloatFloatMap",
];

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !cx::is_composable(f, n) {
            return;
        }
        for p in value_params(f, n) {
            let Some(t) = cx::param_type_text(f, p) else { continue };
            if super::compose_mutable_params::matches_generic(t, b"MutableState")
                || PLAIN.iter().any(|g| super::compose_mutable_params::matches_plain(t, g))
            {
                out.name(f, p, MSG);
            }
        }
    }
}
