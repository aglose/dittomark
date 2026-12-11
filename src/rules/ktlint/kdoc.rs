//! `standard:kdoc` (`KdocRule`): a doc comment must start the declaration it documents (a class,
//! enum entry, function, object, property, secondary constructor, type alias or parameter); one
//! anywhere else is dangling at the top level of a file, or not allowed inside the element that
//! holds it.

use super::comment_util::{comment_parent, debug_name};
use super::util::*;
use crate::kotlin::token::CommentKind;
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
        crate::ktlint_meta!("standard:kdoc")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::KDoc {
                continue;
            }
            let before = out.raw.len();
            let p = comment_parent(f, c);
            let k = f.tree.k(p);
            if matches!(
                k,
                K::Class | K::EnumEntry | K::Fun | K::ObjectDeclaration | K::Property | K::SecondaryConstructor | K::TypeAlias | K::ValueParameter
            ) {
                // The doc comment is the declaration's first child when it is the first thing bound.
                if psi_start(f, p) != cm.start {
                    out.ktlint(cm.start, format!("A KDoc is allowed only at start of '{}'", debug_name(k).to_lowercase()));
                }
            } else if k == K::File {
                out.ktlint(cm.start, "A dangling toplevel KDoc is not allowed");
            } else {
                out.ktlint(cm.start, format!("A KDoc is not allowed inside '{}'", debug_name(k).to_lowercase()));
            }
            // ktlint emits it while visiting the KDoc.
            if out.raw.len() > before {
                out.visiting_leaf(cm.start, cm.end);
            }
        }
    }
}
