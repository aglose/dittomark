//! `standard:colon-spacing` (`SpacingAroundColonRule`): no line break before a `:`; a space on
//! both sides of the `:` of a supertype list, a type constraint, a type parameter's bound and a
//! constructor delegation; elsewhere none before and one after, except after an annotation's
//! use-site target (`@get:Ann`), where there is none.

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
        crate::ktlint_meta!("standard:colon-spacing")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Colon]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let tk = f.tok(t);
        let o = owner(f, t);
        let pk = f.tree.k(o);
        let gk = f.tree.parent_of(o).map(|p| f.tree.k(p));
        let prev = prev_leaf_of_tok(f, t);
        let next = next_leaf_of_tok(f, t);
        if let Some(p) = prev.filter(|l| l.is_ws_with_newline(f)) {
            out.ktlint(p.start(f), "Unexpected newline before \":\"");
        }
        // The colon's siblings: none before it if it starts its parent, none after if it ends it.
        let tree_prev = if first_tok(f, o) == Some(t) { None } else { prev };
        let tree_next = if last_tok(f, o) == Some(t) { None } else { next };
        let spacing_before = matches!(pk, K::Class | K::ObjectDeclaration | K::SecondaryConstructor | K::TypeConstraint)
            || gk == Some(K::TypeParameterList);
        let no_spacing_after = matches!(pk, K::Annotation | K::AnnotationEntry);
        let ws_same_line = |l: Option<Leaf>| l.is_some_and(|l| l.is_ws() && !l.is_ws_with_newline(f));
        let is_ws = |l: Option<Leaf>| l.is_some_and(|l| l.is_ws());
        if ws_same_line(tree_prev) && !spacing_before {
            out.ktlint(tk.start, "Unexpected spacing before \":\"");
        }
        if ws_same_line(tree_next) && no_spacing_after {
            out.ktlint(tk.start, "Unexpected spacing after \":\"");
        }
        let missing_before = !is_ws(tree_prev) && spacing_before;
        let missing_after = !is_ws(tree_next) && !no_spacing_after;
        if missing_before && missing_after {
            out.ktlint(tk.start, "Missing spacing around \":\"");
        } else if missing_before {
            out.ktlint(tk.start, "Missing spacing before \":\"");
        } else if missing_after {
            out.ktlint(tk.start + 1, "Missing spacing after \":\"");
        }
    }
}
