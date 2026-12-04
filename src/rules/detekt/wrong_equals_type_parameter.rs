//! detekt `WrongEqualsTypeParameter` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/WrongEqualsTypeParameter.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "WrongEqualsTypeParameter",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

use super::equals_with_hash_code_exist::has_correct_equals_parameter;

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if f.name(n) != Some(b"equals") || is_top_level(f, n) {
            return;
        }
        // Exactly one parameter, and its type is not written `Any?` or `kotlin.Any?`.
        let mut params = value_params(f, n);
        if params.next().is_none() || params.next().is_some() || has_correct_equals_parameter(f, n) {
            return;
        }
        // detekt's visitor does not descend into a function, nor into an interface (whatever is
        // nested in it): the functions there are never looked at.
        let mut cur = tree.parent_of(n);
        while let Some(a) = cur {
            match tree.k(a) {
                K::Fun => return,
                K::Class if is_interface(f, a) => return,
                _ => {}
            }
            cur = tree.parent_of(a);
        }
        out.name(f, n, "equals() methods should only take one parameter of type Any?.");
    }
}
