//! detekt `RedundantConstructorKeyword` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/RedundantConstructorKeyword.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RedundantConstructorKeyword",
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
        &[K::PrimaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `hasConstructorKeyword() && modifierList == null`: the node starts at the keyword.
        let first = tree.tok_start[n as usize];
        if f.tok(first).soft() != Soft::Constructor || tree.first_child(n).map_or(false, |c| tree.k(c) == K::ModifierList) {
            return;
        }
        // `containingClassOrObject is KtClass`: not an object.
        let Some(class) = tree.parent_of(n).filter(|&p| tree.k(p) == K::Class) else { return };
        // `hasPreviousComment`: a comment among the whitespace between the previous sibling (the
        // class name or its type parameters) and the keyword keeps the keyword. The comments are
        // not part of the constructor in PSI, so this is every comment between the previous token
        // and the keyword.
        if first > 0 {
            let (lo, hi) = (f.tok(first - 1).end, f.tok(first).start);
            let comments = &f.lexed.comments;
            let i = comments.partition_point(|c| c.start < lo);
            if comments.get(i).map_or(false, |c| c.start < hi) {
                return;
            }
        }
        // `KtPrimaryConstructor.name` is the name of its class.
        let name = f.name(class).map_or("null".into(), |b| String::from_utf8_lossy(b));
        out.node(f, n, format!("The `constructor` keyword on {name} is redundant and should be removed."));
    }
}
