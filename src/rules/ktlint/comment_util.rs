//! Where the compiler's tree puts a comment: which node it is a child of (ktlint's `treeParent`).
//!
//! A comment lies between two tokens. The compiler's parser puts it, in this order of preference,
//! in the innermost declaration that ends at the token before it and takes the plain comments
//! trailing it on its line (`TrailingCommentsBinder`); in the outermost declaration that starts at
//! the token after it and binds it (`PrecedingCommentsBinder`, `PrecedingDocCommentsBinder`:
//! [`crate::rules::psi::psi_start`]); and else in the innermost node that holds both tokens.

use crate::kotlin::KtFile;
use crate::rules::psi::{innermost_at, kdoc_owner, trailing_binder_at, trailing_end};

/// The node comment `c` (an index into `f.lexed.comments`) is a direct child of.
pub fn comment_parent(f: &KtFile, c: u32) -> u32 {
    let tree = f.tree;
    let cm = f.lexed.comments[c as usize];
    let next = f.toks().partition_point(|t| t.start < cm.end) as u32;
    if next == 0 {
        return 0;
    }
    let prev = next - 1;
    if let Some(d) = trailing_binder_at(f, prev) {
        let limit = f.tok(next.min(f.toks().len() as u32 - 1)).start;
        if cm.end <= trailing_end(f, f.tok(prev).end, limit) {
            return d;
        }
    }
    if let Some(d) = kdoc_owner(f, c as usize) {
        return d;
    }
    let mut n = innermost_at(f, prev);
    while tree.tok_end[n as usize] <= next {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => break,
        }
    }
    n
}
