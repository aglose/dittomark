//! `standard:spacing-between-declarations-with-comments`
//! (`SpacingBetweenDeclarationsWithCommentsRule`): a blank line before a declaration that starts
//! with a comment (one the parser binds to it) and follows another declaration. The white space
//! before it must start with two line breaks; reported at the comment.

use super::spacing_between_declarations_with_annotations::is_declaration;
use super::tree_util::{prev_code_sibling, Elem};
use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:spacing-between-declarations-with-comments")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::Fun, K::Property, K::TypeAlias, K::ClassInitializer, K::SecondaryConstructor, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let start = psi_start(f, n);
        if start >= f.span(n).0 {
            return;
        }
        let Some(Elem::Node(prev)) = prev_code_sibling(f, n) else { return };
        if !is_declaration(tree.k(prev)) {
            return;
        }
        let first = tree.tok_start[n as usize];
        let Some(prev_tok) = first.checked_sub(1) else { return };
        // The leaf before the declaration (`treePrev`).
        let gap_start = f.tok(prev_tok).end;
        let mut before = None;
        each_gap_leaf(f, gap_start, start, |l| before = Some(l));
        if let Some(l) = before {
            if l.is_ws() && l.text(f).starts_with(b"\n\n") {
                return;
            }
        } else {
            // The code before it: `treePrev` is that sibling.
        }
        out.ktlint(start, "Declarations and declarations with comments should have an empty space between.");
        // ktlint emits it while visiting the comment the declaration starts with.
        if let Some(c) = f.lexed.comments.iter().find(|c| c.start == start) {
            out.visiting_leaf(c.start, c.end);
        }
    }
}
