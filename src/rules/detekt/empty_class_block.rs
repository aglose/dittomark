//! detekt `EmptyClassBlock` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyClassBlock.kt
//! Default options: {}

use crate::rules::prelude::*;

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
        // `body.declarations.isEmpty()`: the body's `KtDeclaration` children (members, enum
        // entries, initializers, constructors). Its other children are `companion { }` blocks (a
        // Kotlin 2.3 preview), errors and, in PSI, a dangling modifier list (`class A { private }`).
        if tree.children(n).any(|c| is_declaration(tree.k(c))) {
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
        if has_comment_child(f, n) {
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

fn is_declaration(k: K) -> bool {
    matches!(
        k,
        K::Class
            | K::ObjectDeclaration
            | K::Fun
            | K::Property
            | K::DestructuringDeclaration
            | K::TypeAlias
            | K::ClassInitializer
            | K::SecondaryConstructor
            | K::EnumEntry
    )
}

/// `classOrObject.hasCommentInside()`: a comment is a direct child of the body. One inside a
/// `companion { }` block or an error is not (`class A { companion { /* c */ } }` is empty), and
/// neither is one the parser binds to a companion block: the plain comments directly above it and
/// those after it on its last line.
fn has_comment_child(f: &KtFile, body: u32) -> bool {
    let (start, end) = f.span(body);
    let comments = &f.lexed.comments;
    let mut i = comments.partition_point(|c| c.start < start);
    let mut kids = f
        .tree
        .children(body)
        .map(|c| {
            let (s, e) = f.span(c);
            if comment_binder(f, c) == Binds::Nothing {
                (s, e)
            } else {
                (psi_start(f, c), trailing_end(f, e, end))
            }
        })
        .peekable();
    while i < comments.len() && comments[i].start < end {
        let at = comments[i].start;
        while kids.peek().map_or(false, |&(_, e)| e <= at) {
            kids.next();
        }
        if !kids.peek().map_or(false, |&(s, _)| s <= at) {
            return true;
        }
        i += 1;
    }
    false
}
