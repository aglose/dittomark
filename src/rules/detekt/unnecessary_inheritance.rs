//! detekt `UnnecessaryInheritance` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnnecessaryInheritance.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryInheritance",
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
        // `visitClassOrObject`. An enum entry is a class too, but its "supertype" is the empty
        // callee before its arguments, whose text is never `Any()`.
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(list) = f.tree.child(n, K::SuperTypeList) else { return };
        for entry in f.tree.children(list) {
            // The entry's text as written: `Any ()` or `kotlin.Any()` is not reported.
            let msg = match f.text(entry) {
                b"Any()" => "Unnecessary inheritance of 'Any'.",
                b"Object()" => "Unnecessary inheritance of 'Object'.",
                _ => continue,
            };
            // detekt's `visitClassOrObject` does not call `super`, so nothing inside a class,
            // an object (an object literal too) or an enum entry is ever visited: only classes
            // and objects that are not inside another one are checked.
            if f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration, K::EnumEntry]).is_some() {
                return;
            }
            // `Entity.atName`: the name, or for a declaration without one (an object literal, a
            // companion object) the declaration itself, which starts at its comments, except
            // inside an object literal, where the parser binds no comments.
            if f.name_node(n).is_some() {
                out.name(f, n, msg);
            } else if f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral) {
                out.node(f, n, msg);
            } else {
                out.at(n, psi_start(f, n), msg);
            }
        }
    }
}
