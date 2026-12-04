//! detekt `GlobalCoroutineUsage` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/GlobalCoroutineUsage.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "GlobalCoroutineUsage",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: false,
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
        &[K::DotQualified]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some((receiver, selector)) = qualified_parts(f, n) else { return };
        // The receiver's text is exactly `GlobalScope`: a qualified `kotlinx.coroutines.GlobalScope`
        // is not reported.
        if tree.k(receiver) != K::NameRef || f.text(receiver) != b"GlobalScope" {
            return;
        }
        // `getCalleeExpressionIfAny()`: the selector's callee if it is a call, the selector itself
        // if it is a bare name (so `GlobalScope.launch` without a call is reported too).
        let callee = match tree.k(selector) {
            K::NameRef => selector,
            K::Call => match tree.first_child(selector) {
                Some(c) => c,
                None => return,
            },
            _ => return,
        };
        if matches!(f.text(callee), b"launch" | b"async") {
            out.node(f, n, "This use of GlobalScope should be replaced by `CoroutineScope` or `coroutineScope`.");
        }
    }
}
