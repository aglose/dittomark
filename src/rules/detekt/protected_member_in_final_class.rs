//! detekt `ProtectedMemberInFinalClass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ProtectedMemberInFinalClass.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ProtectedMemberInFinalClass",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Member with protected visibility in final class is private. Consider using private or internal as modifier.";

impl Rule {
    /// detekt's `DeclarationVisitor.visitDeclaration`. It does not call `super`, so it looks at
    /// the declaration it is given and at nothing inside it.
    fn visit_declaration(&self, f: &KtFile, dcl: u32, out: &mut Sink) {
        let Some(list) = f.tree.child(dcl, K::ModifierList) else { return };
        if !f.modifier_list_has(list, Soft::Protected) || f.modifier_list_has(list, Soft::Override) {
            return;
        }
        // `isJvmFinalizeFunction`: `protected fun finalize()` (not an override, not private).
        if f.tree.k(dcl) == K::Fun
            && f.name(dcl) == Some(b"finalize")
            && value_params(f, dcl).next().is_none()
            && !f.modifier_list_has(list, Soft::Private)
        {
            return;
        }
        // `Entity.from(dcl)`: the declaration's start in the compiler's tree, comments included.
        out.at(dcl, psi_start(f, dcl), MSG);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        // `visitClass`: a `KtClass` is a class, an interface or an enum entry (with its body).
        &[K::Class, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // Nothing to look at without a primary constructor or a body.
        let mut ctor = None;
        let mut body = None;
        let mut modifiers = None;
        for c in tree.children(n) {
            match tree.k(c) {
                K::ModifierList => modifiers = Some(c),
                K::PrimaryConstructor => ctor = Some(c),
                K::ClassBody => body = Some(c),
                _ => {}
            }
        }
        if ctor.is_none() && body.is_none() {
            return;
        }
        // `hasModifiers`: not abstract, not open, not sealed, not an enum. These ask for the
        // keywords, except that `KtClass.isAbstract()` also holds for every interface.
        if tree.k(n) == K::Class && is_interface(f, n) {
            return;
        }
        if let Some(list) = modifiers {
            if f.modifier_list_has(list, Soft::Abstract)
                || f.modifier_list_has(list, Soft::Open)
                || f.modifier_list_has(list, Soft::Sealed)
                || f.modifier_list_has(list, Soft::Enum)
            {
                return;
            }
        }
        if let Some(ctor) = ctor {
            self.visit_declaration(f, ctor, out);
        }
        let Some(body) = body else { return };
        for c in tree.children(body) {
            if is_declaration(tree.k(c)) {
                self.visit_declaration(f, c, out);
            }
        }
        // `klass.companionObjects.forEach { it.accept(visitor) }`: the companion objects were
        // among the body's declarations already, so a `protected companion object` is reported
        // a second time, and detekt's report has it twice. (What is inside a companion object
        // is never looked at.)
        for c in tree.children(body) {
            if tree.k(c) == K::ObjectDeclaration && is_companion(f, c) {
                self.visit_declaration(f, c, out);
            }
        }
    }
}

/// `KtClassBody.declarations`: the `KtDeclaration`s among a class body's children.
fn is_declaration(k: K) -> bool {
    matches!(
        k,
        K::Class
            | K::ObjectDeclaration
            | K::Fun
            | K::Property
            | K::TypeAlias
            | K::SecondaryConstructor
            | K::ClassInitializer
            | K::EnumEntry
            | K::DestructuringDeclaration
    )
}
