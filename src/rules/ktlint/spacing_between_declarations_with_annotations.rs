//! `standard:spacing-between-declarations-with-annotations`
//! (`SpacingBetweenDeclarationsWithAnnotationsRule`): a blank line before a declaration (or
//! property accessor) with annotations that follows another declaration. Reported one character
//! into the first white space after the code before it.

use super::tree_util::{prev_code_sibling, Elem};
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `KtTokenSets.DECLARATION_TYPES`.
pub fn is_declaration(k: K) -> bool {
    matches!(k, K::Class | K::ObjectDeclaration | K::Fun | K::Property | K::TypeAlias | K::ClassInitializer | K::SecondaryConstructor | K::EnumEntry)
}

fn is_decl_or_accessor(k: K) -> bool {
    is_declaration(k) || k == K::PropertyAccessor
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:spacing-between-declarations-with-annotations")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::Fun, K::Property, K::TypeAlias, K::ClassInitializer, K::SecondaryConstructor, K::EnumEntry, K::PropertyAccessor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let annotated = tree.child(n, K::ModifierList).is_some_and(|m| tree.children(m).any(|c| tree.k(c) == K::AnnotationEntry));
        if !annotated {
            return;
        }
        let Some(Elem::Node(prev)) = prev_code_sibling(f, n) else { return };
        if !is_decl_or_accessor(tree.k(prev)) {
            return;
        }
        // The white space and comments before the declaration (its own comments aside), back to
        // the code before it: none may be a blank line.
        let start = psi_start(f, n);
        let first = tree.tok_start[n as usize];
        let Some(prev_tok) = first.checked_sub(1) else { return };
        let from = f.tok(prev_tok).end;
        let mut blank = false;
        let mut first_ws = None;
        each_gap_leaf(f, from, f.tok(first).start, |l| {
            if l.is_ws() {
                if first_ws.is_none() {
                    first_ws = Some(l.start(f));
                }
                if l.start(f) < start && l.text(f).iter().filter(|&&c| c == b'\n').count() > 1 {
                    blank = true;
                }
            }
        });
        if blank {
            return;
        }
        let Some(at) = first_ws else { return };
        out.ktlint(at + 1, "Declarations and declarations with annotations should have an empty space between.");
    }
}
