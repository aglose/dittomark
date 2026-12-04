//! detekt `ThrowingExceptionInMain` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ThrowingExceptionInMain.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ThrowingExceptionInMain",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "The main method should not throw an exception.";

/// detekt's `hasAnnotation("JvmStatic", "kotlin.jvm.JvmStatic")`: it compares the last name of
/// each annotation's type, so any `@….JvmStatic` matches (and the qualified name never does
/// anything). The entries are the modifier list's, including those grouped in `@[…]`.
fn has_jvm_static(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let Some(list) = tree.child(decl, K::ModifierList) else { return false };
    let is_jvm_static = |entry: u32| {
        let user_type = tree.child(entry, K::TypeReference).and_then(|t| tree.first_child(t)).filter(|&t| tree.k(t) == K::UserType);
        let name = user_type.and_then(|u| tree.children(u).filter(|&c| tree.k(c) == K::NameRef).last());
        name.map_or(false, |n| {
            let t = f.text(n);
            t == b"JvmStatic" || t == b"`JvmStatic`"
        })
    };
    tree.children(list).any(|c| match tree.k(c) {
        K::AnnotationEntry => is_jvm_static(c),
        K::Annotation => tree.children(c).any(|e| tree.k(e) == K::AnnotationEntry && is_jvm_static(e)),
        _ => false,
    })
}

/// `KtPsiUtil.isLocal` for a member function of a class or object: whether, on the way up to
/// the file, the compiler's `getEnclosingElementForLocalDeclaration` finds something that makes
/// the declaration local. That is a block (unless it is a lambda's body), an initializer (a
/// class's `init`, or a script's top-level statement), a property or function (unless it is
/// itself a member of an object literal; and one at a script's top level is local too), a
/// parameter, or a supertype entry; a value argument does not count for a member. The walk
/// stops, not local, at the file or at a script's block. So a member of an object literal is
/// local almost wherever the literal is written; the exception is a literal in the arguments of
/// an annotation on a class, where nothing on the way up counts.
fn is_local_member(f: &KtFile, fun: u32) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(fun);
    while let Some(c) = cur {
        let parent = tree.parent_of(c);
        let pk = parent.map(|p| tree.k(p));
        if pk == Some(K::Script) {
            return false;
        }
        match tree.k(c) {
            K::ClassInitializer | K::ScriptInitializer | K::ValueParameter => return true,
            K::Property | K::Fun | K::FunctionLiteral | K::PrimaryConstructor | K::SecondaryConstructor => {
                if pk == Some(K::File) {
                    return true;
                }
                if pk == Some(K::ClassBody) {
                    let owner = parent.and_then(|p| tree.parent_of(p));
                    let in_object_literal = owner.map_or(false, |o| tree.k(o) == K::ObjectDeclaration && tree.parent_of(o).map(|l| tree.k(l)) == Some(K::ObjectLiteral));
                    if !in_object_literal {
                        return true;
                    }
                }
                if pk == Some(K::Block) && parent.and_then(|p| tree.parent_of(p)).map(|g| tree.k(g)) == Some(K::Script) {
                    return true;
                }
            }
            K::Block if pk != Some(K::FunctionLiteral) => return true,
            K::DelegatedSuperTypeEntry | K::SuperTypeCallEntry => {
                // The class or object whose supertype this is, unless that is an object literal.
                if let Some(class) = parent.and_then(|p| tree.parent_of(p)) {
                    if matches!(tree.k(class), K::Class | K::ObjectDeclaration | K::EnumEntry) && tree.parent_of(class).map(|l| tree.k(l)) != Some(K::ObjectLiteral) {
                        return true;
                    }
                }
            }
            // An enum entry's arguments are a supertype call entry in the compiler's tree.
            K::ValueArgumentList if pk == Some(K::EnumEntry) => return true,
            _ => {}
        }
        cur = parent;
    }
    false
}

/// detekt's `isMainFunction()`, after the name has been checked.
pub(crate) fn is_main(f: &KtFile, fun: u32) -> bool {
    let tree = f.tree;
    // `isPublicNotOverridden()`: no `override`, and the visibility modifier, if there is one,
    // is `public`. Of several visibility modifiers the compiler takes the first in its own
    // order (private, public, internal, protected), not the first written: `public internal`
    // is public, `public private` is not. (And the function is not local: see below.)
    if let Some(list) = tree.child(fun, K::ModifierList) {
        if f.modifier_list_has(list, Soft::Override) || f.modifier_list_has(list, Soft::Private) {
            return false;
        }
        if !f.modifier_list_has(list, Soft::Public) && (f.modifier_list_has(list, Soft::Internal) || f.modifier_list_has(list, Soft::Protected)) {
            return false;
        }
    }
    // No parameters, or one `Array<String>` or `vararg … String`, by the type's text.
    let mut params = value_params(f, fun);
    match (params.next(), params.next()) {
        (None, _) => {}
        (Some(p), None) => {
            let ty = tree.child(p, K::TypeReference).map(|t| f.text(t));
            if !(ty == Some(b"Array<String>") || (ty == Some(b"String") && f.has_modifier(p, Soft::Vararg))) {
                return false;
            }
        }
        _ => return false,
    }
    // Top level (a script's functions are in its block, so never top level), or a `@JvmStatic`
    // member of an object.
    match tree.parent_of(fun) {
        Some(p) if tree.k(p) == K::File => true,
        Some(p) if tree.k(p) == K::ClassBody => {
            tree.parent_of(p).map_or(false, |o| tree.k(o) == K::ObjectDeclaration)
                && has_jvm_static(f, fun)
                // Quirk: the compiler's `isPublic` is false for a local declaration, whatever
                // its modifiers, and the members of an object literal are local.
                && !is_local_member(f, fun)
        }
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.name(n) != Some(b"main") || !is_main(f, n) {
            return;
        }
        let Some(body) = body_expression(f, n) else { return };
        let tree = f.tree;
        if tree.k(body) != K::Throw && !tree.descendants(body).any(|d| tree.k(d) == K::Throw) {
            return;
        }
        // Quirk: `visitNamedFunction` does not call `super`, so a function inside another
        // function (here: a member of an object declared in a function body) is never visited.
        if strict_parent(f, n, K::Fun).is_some() {
            return;
        }
        out.name(f, n, MSG);
    }
}
