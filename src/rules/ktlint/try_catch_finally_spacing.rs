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
                if !tree.parent_of(n).is_some_and(|p| is_clause_parent(tree.k(p))) {
                    return;
                }
                let (Some(lb), Some(rb)) = (first_tok(f, n), last_tok(f, n)) else { return };
                if f.tok(lb).kind != T::LBrace || f.tok(rb).kind != T::RBrace {
                    return;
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
                if !ok {
                    out.ktlint(f.tok(lb).start + 1, "Expected a newline after '{'");
                }
                let mut l = prev_leaf_of_tok(f, rb);
                let ok = loop {
                    match l {
                        Some(Leaf::Ws(s, e)) => break starts_with_newline(text(f, s, e)),
                        Some(leaf @ Leaf::Comment(c)) => {
                            if comment_parent(f, c) != n {
                                break false;
                            }
                            l = prev_leaf(f, leaf);
                        }
                        _ => break false,
                    }
                };
                if !ok {
                    out.ktlint(f.tok(rb).start, "Expected a newline before '}'");
                }
            }
            k => {
                let Some(first) = first_tok(f, n) else { return };
                // The nearest leaf before it that is not a comment must be a single space.
                let mut l = prev_leaf_of_tok(f, first);
                while let Some(leaf @ Leaf::Comment(_)) = l {
                    l = prev_leaf(f, leaf);
                }
                if l.is_none_or(|l| l.text(f) != b" ") {
                    let name = if k == K::Catch { "catch" } else { "finally" };
                    out.ktlint(f.tok(first).start, format!("A single space is required before '{name}'"));
                }
            }
        }
    }
}
