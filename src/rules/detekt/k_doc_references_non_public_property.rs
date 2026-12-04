//! detekt `KDocReferencesNonPublicProperty` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/KDocReferencesNonPublicProperty.kt
//! Default options: {}

use super::undocumented_public_class::{containing_class_or_object, contains, is_public, modifiers, report_at_name, safe_name, M_PROTECTED};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "KDocReferencesNonPublicProperty",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// detekt's `isNonPublicInherited`: neither public nor protected, or inside an object that is
/// not public.
fn non_public_inherited(f: &KtFile, decl: u32) -> bool {
    if modifiers(f, decl) & M_PROTECTED == 0 && !is_public(f, decl) {
        return true;
    }
    let mut class = containing_class_or_object(f, decl);
    while let Some(c) = class.filter(|&c| f.tree.k(c) == K::ObjectDeclaration) {
        if !is_public(f, c) {
            return true;
        }
        class = containing_class_or_object(f, c);
    }
    false
}

/// detekt's `qualifiedName`: the name, prefixed with the names of the objects it is in
/// (`Companion.x`), up to the first enclosing thing that is not an object.
fn qualified_name(f: &KtFile, decl: u32, out: &mut Vec<u8>) {
    out.clear();
    out.extend_from_slice(safe_name(f, decl).as_bytes());
    let mut class = containing_class_or_object(f, decl);
    while let Some(c) = class.filter(|&c| f.tree.k(c) == K::ObjectDeclaration) {
        let name = safe_name(f, c);
        out.splice(0..0, name.as_bytes().iter().copied().chain(std::iter::once(b'.')));
        class = containing_class_or_object(f, c);
    }
}

/// Every `KtNamedDeclaration` the visitor registers.
fn is_named_declaration(k: K) -> bool {
    matches!(
        k,
        K::Property
            | K::Fun
            | K::Class
            | K::ObjectDeclaration
            | K::EnumEntry
            | K::ValueParameter
            | K::TypeParameter
            | K::TypeAlias
            | K::DestructuringEntry
            | K::PrimaryConstructor
            | K::SecondaryConstructor
    )
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(ci) = doc_comment(f, n) else { return };
        let c = f.lexed.comments[ci];
        let comment = &f.src[c.start as usize..c.end as usize];
        if !comment.contains(&b'[') {
            return;
        }
        // Declarations are registered with the topmost class around them (`KtClass`: a class,
        // an interface or an enum entry, but not an object), so only a class that has no class
        // around it finds anything registered: nested classes never report, and a topmost
        // class answers for everything inside it, however deep.
        if tree.ancestor(n, &[K::Class, K::EnumEntry]).is_some() {
            return;
        }
        let mut qualified = Vec::new();
        let mut other = Vec::new();
        let mut needle = Vec::new();
        for d in tree.descendants(n) {
            // Only properties are remembered as non-public: member properties, but also (a
            // quirk of `isPublic`, false for anything local) every local variable.
            if tree.k(d) != K::Property {
                continue;
            }
            let Some(name) = f.name(d) else { continue };
            if !contains(comment, name) || !non_public_inherited(f, d) {
                continue;
            }
            qualified_name(f, d, &mut qualified);
            // `[name]` in the comment's text, but not as the label of a `[name][target]` link.
            needle.clear();
            needle.push(b'[');
            needle.extend_from_slice(&qualified);
            needle.push(b']');
            if !contains(comment, &needle) {
                continue;
            }
            needle.push(b'[');
            if contains(comment, &needle) {
                continue;
            }
            // A public declaration of the same qualified name makes the reference fine: any
            // named declaration counts, so a public function's parameter `x` vouches for `[x]`.
            let twin = tree.descendants(n).any(|e| {
                e != d && is_named_declaration(tree.k(e)) && safe_name(f, e).as_bytes() == name && !non_public_inherited(f, e) && {
                    qualified_name(f, e, &mut other);
                    other == qualified
                }
            });
            if !twin {
                report_at_name(
                    f,
                    d,
                    out,
                    format!("The property {} is non-public and should not be referenced from KDoc comments.", String::from_utf8_lossy(name)),
                );
            }
        }
    }
}
