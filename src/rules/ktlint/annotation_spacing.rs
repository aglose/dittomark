//! `standard:annotation-spacing` (`AnnotationSpacingRule`): annotations must come right before
//! the construct they annotate. Reported at the end of a modifier list with annotations when a
//! comment on a line of its own follows it, or when one of the first white spaces after its
//! annotations (one per annotation, the one after the list included) holds a blank line.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const MSG: &str = "Annotations should occur immediately before the annotated construct";

/// `isCommentOnSameLineAsPrevLeaf`: a comment with no line break in the white space right before
/// it.
fn comment_on_same_line(f: &KtFile, l: Leaf) -> bool {
    match prev_leaf(f, l) {
        Some(p @ Leaf::Ws(..)) => !p.text(f).contains(&b'\n'),
        _ => true,
    }
}

/// The leaf after the last token of a node, when the node is not the last element of its parent
/// (else the compiler's `treeNext` is null).
fn tree_next(f: &KtFile, n: u32, parent_end: u32) -> Option<Leaf> {
    let last = f.tree.tok_end[n as usize].checked_sub(1)?;
    if last + 1 >= parent_end {
        return None;
    }
    next_leaf_of_tok(f, last)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:annotation-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ModifierList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let annotations: Vec<u32> = tree.children(n).filter(|&c| tree.k(c) == K::AnnotationEntry).collect();
        if annotations.is_empty() || is_empty(f, n) {
            return;
        }
        let Some(parent) = tree.parent_of(n) else { return };
        let list_end = tree.tok_end[n as usize];
        let parent_end = tree.tok_end[parent as usize];
        // The white spaces after the annotations and after the list, the first as many as there
        // are annotations.
        let mut white: Vec<Leaf> = annotations.iter().filter_map(|&a| tree_next(f, a, list_end)).collect();
        let after = tree_next(f, n, parent_end);
        white.extend(after);
        let blank = white.into_iter().filter(|l| l.is_ws()).take(annotations.len()).any(|l| l.text(f).iter().filter(|&&c| c == b'\n').count() > 1);
        // The first sibling after the list that is neither white space nor a comment on the line
        // of the code before it: reported when it is a comment (on a line of its own).
        let mut comment = false;
        let mut l = after;
        while let Some(x) = l {
            match x {
                Leaf::Ws(..) => {}
                Leaf::Comment(_) if comment_on_same_line(f, x) => {}
                Leaf::Comment(_) => {
                    comment = true;
                    break;
                }
                Leaf::Tok(_) => break,
            }
            l = next_leaf(f, x);
        }
        if comment || blank {
            out.ktlint(f.span(n).1, MSG);
        }
    }
}
