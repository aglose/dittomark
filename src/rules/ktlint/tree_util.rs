//! Siblings in the compiler's tree, over greenlight's nodes and tokens: a node's own tokens (the
//! leaves that are its children) and the element before or after a node among its parent's
//! children.

use crate::kotlin::{KtFile, T};

/// The tokens that are node `n`'s own (not inside one of its children), in order.
pub fn own_toks<'a>(f: &'a KtFile, n: u32) -> impl Iterator<Item = u32> + 'a {
    let tree = f.tree;
    let (start, end) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
    let mut kids = tree.children(n).peekable();
    let mut t = start;
    std::iter::from_fn(move || {
        while t < end {
            if let Some(&c) = kids.peek() {
                if tree.tok_start[c as usize] <= t {
                    kids.next();
                    t = t.max(tree.tok_end[c as usize]);
                    continue;
                }
            }
            let r = t;
            t += 1;
            return Some(r);
        }
        None
    })
}

/// The first of node `n`'s own tokens of a kind.
pub fn first_own(f: &KtFile, n: u32, kind: T) -> Option<u32> {
    own_toks(f, n).find(|&t| f.tok(t).kind == kind)
}

/// The last of node `n`'s own tokens of a kind.
pub fn last_own(f: &KtFile, n: u32, kind: T) -> Option<u32> {
    own_toks(f, n).filter(|&t| f.tok(t).kind == kind).last()
}

/// An element of the compiler's tree that is code: a node, or a token that is its parent's own.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Elem {
    Node(u32),
    Tok(u32),
}

/// The element before node `n` among its parent's children that is code (`prevCodeSibling`):
/// comments and white space are not elements here.
pub fn prev_code_sibling(f: &KtFile, n: u32) -> Option<Elem> {
    let tree = f.tree;
    let parent = tree.parent_of(n)?;
    let s = tree.tok_start[n as usize];
    if s <= tree.tok_start[parent as usize] {
        return None;
    }
    let t = s - 1;
    // The child of `parent` holding token `t`, if any.
    let mut o = crate::kotlin::leaves::owner(f, t);
    let mut best = None;
    while o != parent {
        if tree.parent_of(o) == Some(parent) {
            best = Some(o);
            break;
        }
        match tree.parent_of(o) {
            Some(p) => o = p,
            None => return None,
        }
    }
    Some(match best {
        Some(c) => Elem::Node(c),
        None => Elem::Tok(t),
    })
}

/// The deepest node holding both tokens `a` and `b`: the parent, in the compiler's tree, of the
/// white space between them (comments aside).
pub fn common_parent(f: &KtFile, a: u32, b: u32) -> u32 {
    let tree = f.tree;
    let mut o = crate::kotlin::leaves::owner(f, a);
    while !(tree.tok_start[o as usize] <= b && b < tree.tok_end[o as usize]) {
        match tree.parent_of(o) {
            Some(p) => o = p,
            None => return 0,
        }
    }
    o
}

/// The element of node `anc` that holds token `t`: one of its children, or `t` itself when it is
/// `anc`'s own.
pub fn child_of(f: &KtFile, anc: u32, t: u32) -> Elem {
    let tree = f.tree;
    let mut o = crate::kotlin::leaves::owner(f, t);
    if o == anc {
        return Elem::Tok(t);
    }
    while let Some(p) = tree.parent_of(o) {
        if p == anc {
            return Elem::Node(o);
        }
        o = p;
    }
    Elem::Tok(t)
}
