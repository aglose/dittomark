//! `standard:try-catch-finally-spacing` (`TryCatchFinallySpacingRule`, ktlint_official only): the
//! block of a `try`, `catch` or `finally` starts and ends on a line of its own, `catch` and
//! `finally` follow the closing brace after exactly one space, and no comment is a direct child
//! of the `try`, `catch` or `finally`.

use super::comment_util::comment_parent;
use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn is_clause_parent(k: K) -> bool {
    matches!(k, K::Try | K::Catch | K::Finally)
}

/// Whether the text starts with a line break (ktlint reads `\r\n` as `\n`).
fn starts_with_newline(t: &[u8]) -> bool {
    t.starts_with(b"\n") || t.starts_with(b"\r\n")
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:try-catch-finally-spacing")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Block, K::Catch, K::Finally]
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::Shebang && is_clause_parent(f.tree.k(comment_parent(f, c))) {
                out.ktlint(cm.start, "No comment expected at this location");
            }
        }
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        match tree.k(n) {
            K::Block => {
                let Some(b) = block_site(f, n) else { return };
                if b.after_lbrace {
                    out.ktlint(f.tok(b.lbrace).start + 1, "Expected a newline after '{'");
                }
                if b.before_rbrace {
                    out.ktlint(f.tok(b.rbrace).start, "Expected a newline before '}'");
                }
            }
            k => {
                if let Some(first) = clause_site(f, n) {
                    let name = if k == K::Catch { "catch" } else { "finally" };
                    out.ktlint(f.tok(first).start, format!("A single space is required before '{name}'"));
                }
            }
        }
    }
}

/// What the rule finds at the braces of a `try`, `catch` or `finally` block.
pub(super) struct BlockSite {
    pub lbrace: u32,
    pub rbrace: u32,
    /// "Expected a newline after '{'".
    pub after_lbrace: bool,
    /// "Expected a newline before '}'".
    pub before_rbrace: bool,
    /// Whether what `}` is judged by is `{` itself or the white space right after it: then
    /// correcting `{` (which ktlint does first) leaves nothing to correct at `}`.
    pub rbrace_goes_by_lbrace: bool,
}

/// The braces of block `n`, when it is the block of a `try`, `catch` or `finally`.
pub(super) fn block_site(f: &KtFile, n: u32) -> Option<BlockSite> {
    let tree = f.tree;
    if !tree.parent_of(n).is_some_and(|p| is_clause_parent(tree.k(p))) {
        return None;
    }
    let (lb, rb) = (first_tok(f, n)?, last_tok(f, n)?);
    if f.tok(lb).kind != T::LBrace || f.tok(rb).kind != T::RBrace {
        return None;
    }
    // The first sibling after `{` that is not a comment must start with a line break.
    let mut l = next_leaf_of_tok(f, lb);
    let ok = loop {
        match l {
            Some(Leaf::Ws(s, e)) => break starts_with_newline(text(f, s, e)),
            Some(leaf @ Leaf::Comment(c)) => {
                if comment_parent(f, c) != n {
                    break false;
                }
                l = next_leaf(f, leaf);
            }
            _ => break false,
        }
    };
    let after_lbrace = !ok;
    let mut l = prev_leaf_of_tok(f, rb);
    let mut by_lbrace = false;
    let ok = loop {
        match l {
            Some(Leaf::Ws(s, e)) => {
                by_lbrace = s == f.tok(lb).end;
                break starts_with_newline(text(f, s, e));
            }
            Some(leaf @ Leaf::Comment(c)) => {
                if comment_parent(f, c) != n {
                    break false;
                }
                l = prev_leaf(f, leaf);
            }
            Some(Leaf::Tok(t)) => {
                by_lbrace = t == lb;
                break false;
            }
            None => break false,
        }
    };
    Some(BlockSite { lbrace: lb, rbrace: rb, after_lbrace, before_rbrace: !ok, rbrace_goes_by_lbrace: by_lbrace })
}

/// The first token of `catch` or `finally` clause `n`, when the nearest leaf before it that is
/// not a comment is not a single space.
pub(super) fn clause_site(f: &KtFile, n: u32) -> Option<u32> {
    let first = first_tok(f, n)?;
    let mut l = prev_leaf_of_tok(f, first);
    while let Some(leaf @ Leaf::Comment(_)) = l {
        l = prev_leaf(f, leaf);
    }
    l.is_none_or(|l| l.text(f) != b" ").then_some(first)
}
