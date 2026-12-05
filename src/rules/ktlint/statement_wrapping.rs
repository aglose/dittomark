//! `standard:statement-wrapping` (`StatementWrappingRule`): the content of a block, class body,
//! `when` or lambda starts on a new line after its `{` (or a lambda's `->`) and ends before its
//! `}`; and a `;` is followed by a line break.
//!
//! Left alone: an empty one, a lambda on one line holding one element (one statement, or one
//! comment), and an enum class on one line. A `;` ending the entries of an enum class right
//! before its `}` needs no line break. "No line break" is ktlint's `noNewLineInClosedRange`: no
//! leaf from the one to the other holds one, comments and strings included.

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
        crate::ktlint_meta!("standard:statement-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Block, K::ClassBody, K::When]
    }

    fn tokens(&self) -> &'static [T] {
        &[T::Semi]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let node = match tree.parent_of(n) {
            Some(p) if tree.k(n) == K::Block && tree.k(p) == K::FunctionLiteral => p,
            _ => n,
        };
        visit_block(f, node, out);
    }

    fn token(&self, f: &KtFile, t: u32, out: &mut Sink) {
        if t == 0 || t + 1 >= tok_count(f) {
            return;
        }
        let prev = t - 1;
        let next = t + 1;
        // The leaf's parent in ktlint's tree: a name is its declaration's own leaf.
        let o = owner(f, prev);
        let o = if f.tree.k(o) == K::Name { f.tree.parent_of(o).unwrap_or(o) } else { o };
        if f.tree.k(o) == K::EnumEntry && f.tok(next).kind == T::RBrace {
            return;
        }
        if !closed_range_has_nl(f, prev, next) {
            out.ktlint(f.tok(t).start + 1, "Missing newline after ';'");
        }
    }
}

/// A line break in the leaves from token `a` through token `b`.
fn closed_range_has_nl(f: &KtFile, a: u32, b: u32) -> bool {
    text(f, f.tok(a).start, f.tok(b).end).contains(&b'\n')
}

fn visit_block(f: &KtFile, n: u32, out: &mut Sink) {
    let tree = f.tree;
    let Some(lbrace) = super::tree_util::first_own(f, n, T::LBrace) else { return };
    if f.tok(lbrace + 1).kind == T::RBrace {
        return;
    }
    // A lambda on one line with one element in its block.
    if tree.k(n) == K::FunctionLiteral {
        let (s, e) = f.span(n);
        if !text(f, s, e).contains(&b'\n') && lambda_block_elements(f, n) <= 1 {
            return;
        }
    }
    // An enum class on one line.
    if let Some(class) = tree.parent_of(n).filter(|&p| tree.k(p) == K::Class && crate::rules::psi::is_enum(f, p)) {
        if enum_on_one_line(f, class) {
            return;
        }
    }
    let lbrace_or_arrow = if tree.k(n) == K::FunctionLiteral && tree.child(n, K::ValueParameterList).is_some() {
        match super::tree_util::first_own(f, n, T::Arrow) {
            Some(a) => a,
            None => return,
        }
    } else {
        lbrace
    };
    if lbrace_or_arrow + 1 < tok_count(f) {
        let next = lbrace_or_arrow + 1;
        if !closed_range_has_nl(f, lbrace_or_arrow, next) {
            out.ktlint(f.tok(next).start, format!("Missing newline after '{}'", String::from_utf8_lossy(f.tok_text(lbrace_or_arrow))));
        }
    }
    if let Some(rbrace) = super::tree_util::last_own(f, n, T::RBrace) {
        if rbrace > 0 && !closed_range_has_nl(f, rbrace - 1, rbrace) {
            out.ktlint(f.tok(rbrace).start, "Missing newline before '}'");
        }
    }
}

/// The children of a lambda's block in ktlint's tree, white space aside: its statements, `;`s and
/// the comments between its `{` (or `->`) and `}` outside the statements.
fn lambda_block_elements(f: &KtFile, fl: u32) -> usize {
    let tree = f.tree;
    let Some(b) = tree.child(fl, K::Block) else { return 0 };
    let mut n = tree.children(b).count() + super::tree_util::own_toks(f, b).count();
    let after = super::tree_util::first_own(f, fl, T::Arrow).or_else(|| super::tree_util::first_own(f, fl, T::LBrace));
    let rbrace = super::tree_util::last_own(f, fl, T::RBrace);
    if let (Some(a), Some(r)) = (after, rbrace) {
        let (from, to) = (f.tok(a).end, f.tok(r).start);
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            let inside = tree.children(b).any(|s| {
                let (ss, se) = f.span(s);
                cm.start >= ss && cm.end <= se
            });
            if !inside {
                n += 1;
            }
        }
    }
    n
}

fn enum_on_one_line(f: &KtFile, class: u32) -> bool {
    let tree = f.tree;
    let Some(m) = tree.child(class, K::ModifierList) else { return false };
    // The first child of the modifier list that is not an annotation entry or white space.
    let (ms, me) = f.span(m);
    let mut start = None;
    let mut cur = super::line_util::leaf_at(f, ms);
    while let Some(l) = cur {
        if l.start(f) >= me {
            break;
        }
        match l {
            Leaf::Ws(..) => {}
            Leaf::Comment(_) => {
                start = Some(l.start(f));
                break;
            }
            Leaf::Tok(t) => match super::tree_util::child_of(f, m, t) {
                super::tree_util::Elem::Node(c) if tree.k(c) == K::AnnotationEntry => {
                    cur = next_leaf_of_tok(f, tree.tok_end[c as usize] - 1);
                    continue;
                }
                _ => {
                    start = Some(l.start(f));
                    break;
                }
            },
        }
        cur = next_leaf(f, l);
    }
    let Some(s) = start else { return false };
    let e = super::spacing2_util::psi_range(f, class).1;
    !text(f, s, e).contains(&b'\n')
}
