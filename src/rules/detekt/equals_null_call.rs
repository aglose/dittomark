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
        if !is_equals_null(f, n) {
            return;
        }
        // detekt does not visit the inside of a call it reports. The only place a reported call
        // can hold another is an annotation on a type argument (`equals<@A(x.equals(null)) T>(null)`).
        let tree = f.tree;
        let mut p = tree.parent_of(n);
        while let Some(a) = p {
            if tree.k(a) == K::Call && is_equals_null(f, a) {
                return;
            }
            p = tree.parent_of(a);
        }
        out.node(f, n, "Equals() method is called with null as parameter. Consider using == to compare to null.");
    }
}

/// The call's callee text is `equals`, and it has exactly one argument whose text is `null`.
fn is_equals_null(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    // The callee's text is `equals`, as written: also `super.equals(null)`'s and a bare
    // `equals(null)`, but not `` `equals`(null) ``.
    let Some(callee) = tree.first_child(n) else { return false };
    if tree.k(callee) != K::NameRef || f.text(callee) != b"equals" {
        return false;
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
                    return false;
                }
            }
            K::LambdaArgument => return false,
            _ => {}
        }
    }
    arg.map_or(false, |a| f.text(a) == b"null")
}
