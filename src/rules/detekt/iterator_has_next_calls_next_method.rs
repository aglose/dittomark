//! detekt `IteratorHasNextCallsNextMethod` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/IteratorHasNextCallsNextMethod.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "IteratorHasNextCallsNextMethod",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn unquote(name: &[u8]) -> &[u8] {
    if name.len() >= 2 && name[0] == b'`' {
        &name[1..name.len() - 1]
    } else {
        name
    }
}

/// `KtClassOrObject.getSuperNames().contains(name)`.
///
/// The super names are the last name of each supertype that is a plain (non-nullable,
/// non-function) type, and, when that name is the alias of an import, the imported name as well:
/// with `import kotlin.collections.Iterator as It`, `class A : It<String>` has the super names
/// `It` and `Iterator`.
///
/// Quirk: an enum entry with arguments (`A(1)`) has, in the compiler's tree, a made-up supertype
/// call to its enum class, so its one super name is the name of the enum class.
pub(super) fn has_super_name(f: &KtFile, class: u32, name: &[u8]) -> bool {
    let tree = f.tree;
    if tree.k(class) == K::EnumEntry {
        if tree.child(class, K::ValueArgumentList).is_none() {
            return false;
        }
        let owner = tree.parent_of(class).and_then(|body| tree.parent_of(body));
        return owner.map_or(false, |o| tree.k(o) == K::Class && f.name(o).map_or(false, |n| super_name_is(f, n, name)));
    }
    let Some(list) = tree.child(class, K::SuperTypeList) else { return false };
    for entry in tree.children(list) {
        let Some(user_type) = tree.child(entry, K::TypeReference).and_then(|t| tree.child(t, K::UserType)) else { continue };
        // The referenced name is the type's own name, after any qualifier.
        let Some(reference) = tree.child(user_type, K::NameRef) else { continue };
        if super_name_is(f, unquote(f.text(reference)), name) {
            return true;
        }
    }
    false
}

/// `addSuperName`: the name itself, or what the first import with that alias imports.
///
/// Quirk: `findImportByAlias` compares with the alias as written (`KtImportAlias.getName()` is
/// its identifier's text), backticks included, while the referenced name has none: an alias in
/// backticks (``import a.Iterator as `It` ``) never matches.
fn super_name_is(f: &KtFile, referenced: &[u8], name: &[u8]) -> bool {
    if referenced == name {
        return true;
    }
    let tree = f.tree;
    let Some(imports) = tree.child(0, K::ImportList) else { return false };
    for directive in tree.children(imports) {
        // An import's only child is its alias.
        if f.name_node(directive).map(|a| f.text(a)) != Some(referenced) {
            continue;
        }
        // The last name of the imported path: the identifier before `as`.
        let mut last = None;
        for t in f.tok_range(directive) {
            match f.tok(t).kind {
                T::As => break,
                T::Ident => last = Some(t),
                _ => {}
            }
        }
        return last.map_or(false, |t| unquote(f.tok_text(t)) == name);
    }
    false
}

/// `KtClassOrObject.findFunctionByName`: the first function of that name declared in the body,
/// whatever its parameters.
pub(super) fn find_function_by_name(f: &KtFile, class: u32, name: &[u8]) -> Option<u32> {
    members(f, class).find(|&m| f.tree.k(m) == K::Fun && f.name(m) == Some(name))
}

/// `Entity.atName(classOrObject)`: the name, or for an object without one (an object literal, a
/// nameless companion) the start of the declaration, the comments bound to it included.
pub(super) fn report_at_name(f: &KtFile, class: u32, out: &mut Sink, msg: &str) {
    if f.name_node(class).is_some() {
        out.name(f, class, msg);
    } else {
        out.at(class, psi_start(f, class), msg);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !has_super_name(f, n, b"Iterator") {
            return;
        }
        let Some(has_next) = find_function_by_name(f, n, b"hasNext") else { return };
        // Any call named `next` inside it, on whatever receiver.
        let calls_next = tree.descendants(has_next).any(|d| tree.k(d) == K::Call && tree.first_child(d).map(|c| f.text(c)) == Some(b"next"));
        if calls_next {
            report_at_name(f, n, out, "Calling hasNext() on an Iterator should have no side-effects. Calling next() is a side effect.");
        }
    }
}
