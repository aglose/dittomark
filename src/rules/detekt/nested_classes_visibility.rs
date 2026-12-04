//! detekt `NestedClassesVisibility` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/NestedClassesVisibility.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NestedClassesVisibility",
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
        // `visitClass`; an enum entry is a `KtClass` as well, but is never top-level.
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `klass.isTopLevel()`: the parent is the file. In a script the parent is the script's
        // block, so nothing in a `.kts` file is top-level.
        if !is_top_level(f, n) || f.path.ends_with(".kts") {
            return;
        }
        if is_interface(f, n) || !f.has_modifier(n, Soft::Internal) {
            return;
        }
        // Only the class's own declarations: detekt does not descend (no `super.visitClass`).
        for c in members(f, n) {
            // `KtClassOrObject`: classes, interfaces, objects, and enum entries, which
            // `isNoEnum` then leaves out again.
            if !matches!(f.tree.k(c), K::Class | K::ObjectDeclaration) {
                continue;
            }
            let Some(list) = f.tree.child(c, K::ModifierList) else { continue };
            if f.modifier_list_has(list, Soft::Public) && !f.modifier_list_has(list, Soft::Enum) && !f.modifier_list_has(list, Soft::Companion) {
                // `Entity.from(declaration)`: where the compiler's tree says it starts, which
                // is at the comments bound to it.
                out.at(c, psi_start(f, c), "The explicit public modifier still results in an internal nested class.");
            }
        }
    }
}
