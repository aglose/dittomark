//! `standard:no-empty-class-body` (`NoEmptyClassBodyRule`): a class body with nothing but white
//! space between its braces, outside an object literal, unless its declaration's first child (the
//! modifier list) holds `companion`. A doc comment bound to a companion object is its first child,
//! so ktlint reports that one.

use super::util::*;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-empty-class-body")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ClassBody]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(lb) = first_tok(f, n) else { return };
        if f.tok(lb).kind != T::LBrace || next_code(f, lb).map(|t| f.tok(t).kind) != Some(T::RBrace) {
            return;
        }
        // Nothing but white space between the braces.
        if !leaves::comments_in(f, f.tok(lb).end, f.tok(lb + 1).start).is_empty() || last_tok(f, n) != Some(lb + 1) {
            return;
        }
        if tree.ancestor(n, &[K::ObjectLiteral]).is_some() {
            return;
        }
        if let Some(decl) = tree.parent_of(n) {
            let first = tree.tok_start[decl as usize];
            let comment_first = psi_start(f, decl) < f.tok(first).start;
            if !comment_first {
                if let Some(ml) = tree.child(decl, K::ModifierList) {
                    if first_tok(f, ml) == Some(first)
                        && (tree.tok_start[ml as usize]..tree.tok_end[ml as usize])
                            .any(|t| owner(f, t) == ml && f.tok(t).kind == T::Ident && text(f, f.tok(t).start, f.tok(t).end) == b"companion")
                    {
                        return;
                    }
                }
            }
        }
        out.ktlint(f.tok(lb).start, "Unnecessary block (\"{}\")");
    }
}
