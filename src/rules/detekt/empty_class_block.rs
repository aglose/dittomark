//! detekt `EmptyClassBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyClassBlock.kt
//! Default options: {}

use crate::rules::prelude::*;
use super::empty_catch_block::has_comment_inside;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyClassBlock",
    origin: Origin::Detekt,
    set: "empty-blocks",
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
        // `visitClassOrObject` sees classes, interfaces, objects and enum entries (a `KtEnumEntry`
        // is a `KtClass`); each has at most one body.
        &[K::ClassBody]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `body.declarations.isEmpty()`: a body can hold declarations (members, enum entries,
        // initializers, constructors), and otherwise only `companion { }` blocks (a Kotlin 2.3
        // preview) and errors, which are not declarations.
        if tree.children(n).any(|c| !matches!(tree.k(c), K::CompanionBlock | K::Error)) {
            return;
        }
        let Some(owner) = tree.parent_of(n) else { return };
        match tree.k(owner) {
            K::Class | K::EnumEntry => {}
            // `isObjectLiteral()`: the object of an `object : T {}` expression.
            K::ObjectDeclaration => {
                if tree.parent_of(owner).map(|p| tree.k(p)) == Some(K::ObjectLiteral) {
                    return;
                }
            }
            _ => return,
        }
        if has_comment_inside(f, n) {
            return;
        }
        // `classOrObject.name`: a companion object without a name is called `Companion` by PSI
        // (unless it is top-level, which is not valid code anyway), and Kotlin prints a missing
        // name as `null`.
        let name = match f.name(owner) {
            Some(name) => String::from_utf8_lossy(name),
            None if tree.k(owner) == K::ObjectDeclaration && is_companion(f, owner) && !is_top_level(f, owner) => "Companion".into(),
            None => "null".into(),
        };
        out.node(f, n, format!("The class or object {name} is empty."));
    }
}
