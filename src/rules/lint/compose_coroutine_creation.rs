//! androidx Compose runtime lint's `ComposableCoroutineCreationDetector`.
//!
//! Source: https://github.com/androidx/androidx/blob/androidx-main/compose/runtime/runtime-lint/src/main/java/androidx/compose/runtime/lint/ComposableCoroutineCreationDetector.kt
//! Issues:
//! - CoroutineCreationDuringComposition: Calls to `async` or `launch` should happen inside a
//!   LaunchedEffect and not composition (kotlin-semantic)
//!
//! A call named `async`, `launch` or `launchIn` (by an import alias too) that resolves to a
//! top-level function of package `kotlinx.coroutines` or `kotlinx.coroutines.flow`, in
//! composition (`composable::in_composition`), reported at the callee's name with the
//! declaration's own name.
//!
//! Not ported: lint's package test (`isInPackageName`) also takes a member of a class declared
//! in one of the two packages; dittomark reports top-level functions only (the libraries
//! declare no such member under these names).

use super::composable::in_composition;
use super::types::Typed;
use crate::rules::android::imports;
use crate::rules::prelude::*;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static COROUTINE_CREATION_DURING_COMPOSITION: RuleMeta = RuleMeta {
    id: "CoroutineCreationDuringComposition",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&COROUTINE_CREATION_DURING_COMPOSITION];

pub static UNPORTED: &[(&str, &str)] = &[];

/// lint's `getApplicableMethodNames()`.
const NAMES: &[&[u8]] = &[b"async", b"launch", b"launchIn"];

const PACKAGES: &[&str] = &["kotlinx.coroutines", "kotlinx.coroutines.flow"];

#[derive(Default)]
pub struct Check;

/// Whether a callee's name may stand for one of `NAMES`: written so, or an import alias of a
/// declaration so named.
fn may_name(f: &KtFile, name: &[u8]) -> bool {
    NAMES.contains(&name)
        || imports(f).any(|i| i.alias == Some(name) && NAMES.iter().any(|n| i.path.ends_with(n) && i.path.get(i.path.len().wrapping_sub(n.len() + 1)) == Some(&b'.')))
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        if !may_name(f, f.text(callee)) {
            return;
        }
        let name = cx.for_all_callees(call, |_, c| {
            let s = &c.sig;
            let hit = s.kind == SigKind::Fun && !s.member && PACKAGES.contains(&&*s.owner) && NAMES.contains(&s.name.as_bytes());
            Some(hit.then(|| s.name.clone()))
        });
        let Some(Some(name)) = name else { return };
        if in_composition(cx, call) != Some(true) {
            return;
        }
        out.report(&COROUTINE_CREATION_DURING_COMPOSITION, call, f.span(callee).0, &format!("Calls to {name} should happen inside a LaunchedEffect and not composition"));
    }
}
