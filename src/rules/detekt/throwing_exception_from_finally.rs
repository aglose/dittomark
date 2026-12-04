//! detekt `ThrowingExceptionFromFinally` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ThrowingExceptionFromFinally.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ThrowingExceptionFromFinally",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Do not throw an exception within a finally statement. This can discard exceptions and is confusing.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Finally]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let mut nested = None;
        for d in tree.descendants(n) {
            if tree.k(d) == K::Throw {
                // `visitFinallySection` does not call `super`: a finally section inside another
                // is not visited itself, and its `throw`s are the outer one's descendants, so
                // each is reported once.
                if *nested.get_or_insert_with(|| strict_parent(f, n, K::Finally).is_some()) {
                    return;
                }
                out.node(f, d, MSG);
            }
        }
    }
}
