//! detekt `EqualsNullCall` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/EqualsNullCall.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EqualsNullCall",
    origin: Origin::Detekt,
    set: "style",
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
        // The callee's text is `equals`, as written: also `super.equals(null)`'s and a bare
        // `equals(null)`, but not `` `equals`(null) ``.
        let Some(callee) = tree.first_child(n) else { return };
        if tree.k(callee) != K::NameRef || f.text(callee) != b"equals" {
            return;
        }
        // Exactly one argument, trailing lambdas counted, and its text is `null`: not
        // `other = null`, not `(null)`.
        let mut arg = None;
        for c in tree.children(n) {
            match tree.k(c) {
                K::ValueArgumentList => {
                    let mut args = tree.children(c).filter(|&a| tree.k(a) == K::ValueArgument);
                    arg = args.next();
                    if args.next().is_some() {
                        return;
                    }
                }
                K::LambdaArgument => return,
                _ => {}
            }
        }
        if arg.map_or(false, |a| f.text(a) == b"null") {
            out.node(f, n, "Equals() method is called with null as parameter. Consider using == to compare to null.");
        }
    }
}
