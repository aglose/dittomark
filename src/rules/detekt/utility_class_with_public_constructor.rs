//! detekt `UtilityClassWithPublicConstructor` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UtilityClassWithPublicConstructor.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UtilityClassWithPublicConstructor",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `KtPsiUtil.isLocal` for a constructor: whether, going up from it, something that makes a
/// declaration local comes before the file. A constructor is a "non-local callable" to that
/// function (`KtConstructor.isLocal()` is always false), so a value argument does not count and
/// a block counts only when it is not a lambda's body.
fn constructor_is_local(f: &KtFile, ctor: u32) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(ctor);
    while let Some(c) = cur {
        let parent = tree.parent_of(c);
        let pk = parent.map(|p| tree.k(p));
        match tree.k(c) {
            K::File => return false,
            K::ClassInitializer | K::ValueParameter => return true,
            // `KtProperty` or `KtFunction` (named functions, constructors, lambdas' literals).
            K::Property | K::Fun | K::PrimaryConstructor | K::SecondaryConstructor | K::FunctionLiteral => {
                if pk == Some(K::File) {
                    return true;
                }
                // A member, unless of an object literal (`isMemberOfObjectExpression`).
                if pk == Some(K::ClassBody) {
                    let owner = parent.and_then(|p| tree.parent_of(p));
                    let in_literal = owner.map_or(false, |o| {
                        tree.k(o) == K::ObjectDeclaration && tree.parent_of(o).map(|g| tree.k(g)) == Some(K::ObjectLiteral)
                    });
                    if !in_literal {
                        return true;
                    }
                }
            }
            K::Block if pk != Some(K::FunctionLiteral) => return true,
            K::DelegatedSuperTypeEntry | K::SuperTypeCallEntry => {
                // The class or object the supertype list belongs to, unless an object literal's.
                let owner = parent.and_then(|p| tree.parent_of(p));
                if let Some(o) = owner {
                    if matches!(tree.k(o), K::Class | K::ObjectDeclaration | K::EnumEntry) && tree.parent_of(o).map(|g| tree.k(g)) != Some(K::ObjectLiteral) {
                        return true;
                    }
                }
            }
            _ => {}
        }
        cur = parent;
    }
    false
}

/// `isPublic` of the Kotlin PSI utilities: not local, and no visibility modifier or `public`.
/// The visibility modifier is the first of `VISIBILITY_MODIFIERS` (private, public, internal,
/// protected, in that order) that the list has, not the first written: with `public internal`
/// (invalid, but parsed) it is `public`.
fn is_public(f: &KtFile, ctor: u32) -> bool {
    if constructor_is_local(f, ctor) {
        return false;
    }
    if f.has_modifier(ctor, Soft::Private) {
        return false;
    }
    f.has_modifier(ctor, Soft::Public) || !(f.has_modifier(ctor, Soft::Internal) || f.has_modifier(ctor, Soft::Protected))
}

/// `UtilityClassConstructor.hasConstructorWithoutParameters(publicModifier)`.
fn has_constructor_without_parameters(f: &KtFile, class: u32, body: u32, public: bool) -> bool {
    let tree = f.tree;
    if let Some(primary) = tree.child(class, K::PrimaryConstructor) {
        return is_public(f, primary) == public && value_params(f, primary).next().is_none();
    }
    // No secondary constructors at all counts, whichever visibility was asked for.
    let mut any = false;
    for c in tree.children(body) {
        if tree.k(c) == K::SecondaryConstructor {
            any = true;
            if is_public(f, c) == public && value_params(f, c).next().is_none() {
                return true;
            }
        }
    }
    !any
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        // `visitClass`: classes and interfaces, and enum entries, which are `KtClass`es too.
        &[K::Class, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `hasOnlyUtilityClassMembers`: a companion object, and besides companions nothing but
        // secondary constructors and initializers.
        let Some(body) = tree.child(n, K::ClassBody) else { return };
        let mut companion = false;
        for d in tree.children(body) {
            match tree.k(d) {
                K::ObjectDeclaration if is_companion(f, d) => companion = true,
                K::SecondaryConstructor | K::ClassInitializer => {}
                // Not `KtDeclaration`s, so not among the body's `declarations`.
                K::CompanionBlock | K::Error => {}
                _ => return,
            }
        }
        if !companion {
            return;
        }
        // `canBeCheckedForUtilityClass`.
        if is_interface(f, n)
            || tree.child(n, K::SuperTypeList).map_or(false, |l| tree.first_child(l).is_some())
            // An enum entry's supertype list is its initializer list: `A()` has one entry.
            || (tree.k(n) == K::EnumEntry && tree.child(n, K::ValueArgumentList).is_some())
            || f.has_modifier(n, Soft::Annotation)
            || f.has_modifier(n, Soft::Sealed)
        {
            return;
        }
        let name = || String::from_utf8_lossy(f.name(n).unwrap_or(b"<no name provided>")).into_owned();
        // `Entity.from(klass)`: the class as PSI has it, starting at its doc comment.
        if has_constructor_without_parameters(f, n, body, true) {
            out.at(n, psi_start(f, n), format!("The class {} only contains utility functions. Consider defining it as an object.", name()));
        } else if f.has_modifier(n, Soft::Open) && has_constructor_without_parameters(f, n, body, false) {
            out.at(n, psi_start(f, n), format!("The utility class {} should be final.", name()));
        }
    }
}
