//! `standard:no-line-break-before-assignment` (`NoLineBreakBeforeAssignmentRule`): a line break
//! right before the `=` of a declaration (a property, a function's body, a parameter's default, a
//! named argument, …). The `=` of an assignment is not checked: in the compiler's tree it is the
//! first child of an operation reference, with no white space before it.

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
        crate::ktlint_meta!("standard:no-line-break-before-assignment")
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Eq]
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        let Some(ws @ Leaf::Ws(s, _)) = prev_leaf_of_tok(f, t) else { return };
        if !ws.is_ws_with_newline(f) {
            return;
        }
        let parent = owner_kind(f, t);
        if matches!(
            parent,
            K::Property | K::Fun | K::ValueParameter | K::TypeAlias | K::PropertyAccessor | K::DestructuringDeclaration | K::ValueArgument
        ) {
            out.ktlint(s, "Line break before assignment is not allowed");
        }
    }
}
