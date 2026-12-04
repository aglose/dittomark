//! compose-rules' `MutableParams` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use crate::rules::prelude::*;
use super::compose_missing_non_restartable_composable as cx;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MutableParams",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Using mutable objects as state in Compose will cause your users to see incorrect or stale data in your app.\nMutable objects that are not observable, such as ArrayList<T> or a mutable data class, cannot be observed by Compose to trigger recomposition when they change.\nSee https://mrmans0n.github.io/compose-rules/rules/#do-not-use-inherently-mutable-types-as-parameters for more information.";

/// `KnownMutableCommonTypesRegex`: `Name<.*>\??` for these…
const GENERIC: &[&[u8]] = &[
    b"MutableSet", b"ArraySet", b"HashSet", b"MutableList", b"ArrayList", b"SparseArray", b"SparseArrayCompat",
    b"LongSparseArray", b"MutableMap", b"HashMap", b"Hashtable", b"MutableStateFlow", b"MutableSharedFlow",
    b"PublishSubject", b"BehaviorSubject", b"ReplaySubject", b"PublishRelay", b"BehaviorRelay", b"ReplayRelay",
];
/// …and `Name\??` for these.
const PLAIN: &[&[u8]] = &[b"SparseBooleanArray", b"SparseIntArray"];

/// Whether `text` matches `name<.*>\??` in full (java.util.regex: `.` matches no line terminator).
pub(crate) fn matches_generic(text: &[u8], name: &[u8]) -> bool {
    let Some(rest) = text.strip_prefix(name).and_then(|r| r.strip_prefix(b"<")) else { return false };
    let inner = match rest.strip_suffix(b">?") {
        Some(i) => i,
        None => match rest.strip_suffix(b">") {
            Some(i) => i,
            None => return false,
        },
    };
    let s = String::from_utf8_lossy(inner);
    !s.chars().any(|c| matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'))
}

/// Whether `text` matches `name\??` in full.
pub(crate) fn matches_plain(text: &[u8], name: &[u8]) -> bool {
    text.strip_prefix(name).map_or(false, |r| r.is_empty() || r == b"?")
}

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
            if GENERIC.iter().any(|g| matches_generic(t, g)) || PLAIN.iter().any(|g| matches_plain(t, g)) {
                out.name(f, p, MSG);
            }
        }
    }
}
