//! detekt `UseEmptyCounterpart` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseEmptyCounterpart.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression whose callee is written as
//! `arrayOf`, `listOf`, `listOfNotNull`, `mapOf`, `sequenceOf` or `setOf`, asks the compiler for
//! the one function the call resolves to, and reports it when that is the standard library's
//! function of the name (`kotlin.arrayOf`, `kotlin.collections.listOf`, ...) and the call has no
//! value argument at all (a trailing lambda is one). The finding is the call expression, which
//! starts at its callee: `kotlin.collections.listOf()` is reported at `listOf`.
//!
//! The resolver answers which functions the call may mean; the rule reports when every one of
//! them is that standard library function, and says nothing when the call is unresolved, or may
//! also mean a function of the project's.

use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseEmptyCounterpart",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `(name, package, the counterpart)`.
const FUNCTIONS: &[(&str, &str, &str)] = &[
    ("arrayOf", "kotlin", "emptyArray"),
    ("listOf", "kotlin.collections", "emptyList"),
    ("listOfNotNull", "kotlin.collections", "emptyList"),
    ("mapOf", "kotlin.collections", "emptyMap"),
    ("sequenceOf", "kotlin.sequences", "emptySequence"),
    ("setOf", "kotlin.collections", "emptySet"),
];

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = callee_name(f, n).and_then(|b| std::str::from_utf8(b).ok()) else { return };
        let Some(&(_, pkg, counterpart)) = FUNCTIONS.iter().find(|e| e.0 == name) else { return };
        // `valueArguments` holds the trailing lambda too.
        if value_args(f, n).next().is_some() || f.tree.children(n).any(|c| f.tree.k(c) == K::LambdaArgument) {
            return;
        }
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && c.sig.recv.is_none() && &*c.sig.owner == pkg && &*c.sig.name == name) {
            return;
        }
        out.node(f, n, format!("{name} can be replaced with {counterpart}"));
    }
}
