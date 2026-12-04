//! detekt `ExplicitGarbageCollectionCall` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/ExplicitGarbageCollectionCall.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExplicitGarbageCollectionCall",
    origin: Origin::Detekt,
    set: "potential-bugs",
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

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `getCallNameExpression()`: the callee, if it is a plain name. `textMatches`: as written,
        // so a name in backticks is not it.
        let Some(callee) = tree.first_child(n) else { return };
        if tree.k(callee) != K::NameRef || !matches!(f.text(callee), b"gc" | b"runFinalization") {
            return;
        }
        // `getReceiverExpression()` of a callee: the receiver of the qualified expression whose
        // selector this call is (`a.gc()`, `a?.gc()`).
        let Some(parent) = tree.parent_of(n) else { return };
        if !matches!(tree.k(parent), K::DotQualified | K::SafeQualified) {
            return;
        }
        let Some(receiver) = tree.first_child(parent) else { return };
        if receiver == n {
            return;
        }
        // The receiver's text, exactly: `java.lang.System`, `(System)` or a receiver with a space
        // or comment in it are not reported.
        let text = f.text(receiver);
        if text != b"System" && text != b"Runtime.getRuntime()" {
            return;
        }
        // detekt's `visitCallExpression` does not call super, so a call inside another call (in
        // its arguments or its trailing lambda: `run { System.gc() }`) is never visited.
        if tree.ancestor(n, &[K::Call]).is_some() {
            return;
        }
        out.node(f, n, format!("An explicit call to the Garbage Collector as in {} should not be made.", f.text_str(receiver)));
    }
}
