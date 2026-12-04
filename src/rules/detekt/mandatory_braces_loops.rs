//! detekt `MandatoryBracesLoops` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/optional/MandatoryBracesLoops.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MandatoryBracesLoops",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MESSAGE: &str = "A multi-line loop was found that does not have braces. These should be added to improve readability.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::For, K::While, K::DoWhile]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `KtLoopExpression.body`: the expression inside the body container, if there is one.
        let body = tree.child(n, K::Body).and_then(|b| tree.first_child(b));
        if body.map_or(false, |b| tree.k(b) == K::Block) {
            return;
        }
        if tree.k(n) == K::DoWhile {
            // More than one line of code: its first and last tokens are on different lines.
            let toks = f.tok_range(n);
            if toks.is_empty() || f.lexed.line_of(f.tok(toks.start).start) == f.lexed.line_of(f.tok(toks.end - 1).start) {
                return;
            }
            // detekt means to look for a line break between `do` and `while`, but asks for the
            // siblings of the loop itself, not of a token in it, and so walks what follows the
            // loop in its parent, to the parent's end (the `while` keyword it would stop at is
            // never among them). A brace-less `do … while` is therefore reported when something
            // after it in the same parent is on a later line: the next statement, or the block's
            // closing brace. It is not reported as the last statement of a lambda, as the whole
            // of a branch or of another loop's body, or with the closing brace on its line.
            if !line_break_after_in_parent(f, n) {
                return;
            }
        } else {
            // A line break in the whitespace that follows the `)` inside the loop: between it and
            // the body. An empty body (`for (x in xs);`) is an empty element placed right before
            // the `;`, so the whitespace before the `;` is inside the loop too, and
            //     for (x in xs)
            //         ;
            // is reported, at the loop itself for want of a body.
            let Some(rpar) = right_parenthesis(f, n) else { return };
            if rpar + 1 >= f.toks().len() as u32 || !f.tok(rpar + 1).nl_before() {
                return;
            }
        }
        // `Entity.from(expression.body ?: expression)`.
        out.node(f, body.unwrap_or(n), MESSAGE);
    }
}

/// `KtForExpression.rightParenthesis` / `KtWhileExpression.rightParenthesis`: the `)` that closes
/// the loop's header. lintel's `Condition` of a `while` includes the parentheses, so there it is
/// the condition's last token.
fn right_parenthesis(f: &KtFile, n: u32) -> Option<u32> {
    if let Some(t) = f.own_token(n, T::RPar) {
        return Some(t);
    }
    let toks = f.tok_range(f.tree.child(n, K::Condition)?);
    if !toks.is_empty() && f.tok(toks.end - 1).kind == T::RPar {
        Some(toks.end - 1)
    } else {
        None
    }
}

/// Whether any whitespace that is a sibling of `n` and comes after it has a line break: the
/// whitespace between the tokens and nodes that follow `n` directly inside its parent.
fn line_break_after_in_parent(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let Some(parent) = tree.parent_of(n) else { return false };
    let tok_end = tree.tok_end[parent as usize];
    let node_end = tree.end[parent as usize];
    let mut t = tree.tok_end[n as usize];
    let mut next = tree.end[n as usize];
    while t < tok_end {
        if next < node_end && tree.tok_start[next as usize] <= t {
            let child = next;
            next = tree.end[child as usize];
            let child_end = tree.tok_end[child as usize];
            if child_end <= t {
                // A node without tokens takes up no room.
                continue;
            }
            if f.tok(t).nl_before() {
                // The comments the parser binds to a declaration are inside it, and so is the
                // white space between them and it.
                let start = super::forbidden_comment::bound_start(f, child);
                if whitespace_has_newline(f, f.tok(t - 1).end, start) {
                    return true;
                }
            }
            t = child_end;
        } else {
            if f.tok(t).nl_before() {
                return true;
            }
            t += 1;
        }
    }
    false
}

/// Whether the whitespace between two offsets, leaving the comments there aside, has a line break.
fn whitespace_has_newline(f: &KtFile, from: u32, to: u32) -> bool {
    let comments = &f.lexed.comments;
    let mut i = comments.partition_point(|c| c.start < from);
    let mut pos = from;
    while pos < to {
        let stop = if i < comments.len() && comments[i].start < to { comments[i].start } else { to };
        if f.src[pos as usize..stop as usize].contains(&b'\n') {
            return true;
        }
        if stop == to {
            break;
        }
        pos = comments[i].end;
        i += 1;
    }
    false
}
