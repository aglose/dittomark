//! Comment and KDoc autofixers for ktlint 1.8.0:
//! - `standard:block-comment-initial-star-alignment`
//! - `standard:comment-wrapping`
//! - `standard:kdoc-wrapping`

use super::enum_wrapping::indent20;
use super::fix::{upsert_ws_after, upsert_ws_before, Edit};
use super::util::*;
use super::Suppressions;
use crate::kotlin::token::CommentKind;
use crate::kotlin::{KtFile, T};

fn no_inner_terminator(rest: &[u8]) -> bool {
    let body = if let Some(r) = rest.strip_suffix(b"\r") {
        r
    } else if let Some(r) = rest.strip_suffix("\u{85}".as_bytes()) {
        r
    } else if let Some(r) = rest.strip_suffix("\u{2028}".as_bytes()) {
        r
    } else if let Some(r) = rest.strip_suffix("\u{2029}".as_bytes()) {
        r
    } else {
        rest
    };
    let s = String::from_utf8_lossy(body);
    !s.contains(['\r', '\u{85}', '\u{2028}', '\u{2029}'])
}

pub(super) fn fix_block_comment_initial_star_alignment(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    for (ci, cm) in f.lexed.comments.iter().enumerate() {
        if cm.kind != CommentKind::Block {
            continue;
        }
        let raw = &f.src[cm.start as usize..cm.end as usize];
        if !raw.contains(&b'\n') {
            continue;
        }
        let mut expected: Vec<u8> = Vec::new();
        let mut l = prev_leaf(f, Leaf::Comment(ci as u32));
        while let Some(leaf) = l {
            if leaf.is_ws_with_newline(f) {
                let t = leaf.text(f);
                let nl = t.iter().rposition(|&b| b == b'\n').unwrap();
                expected.extend_from_slice(&t[nl + 1..]);
                break;
            }
            l = prev_leaf(f, leaf);
        }
        expected.extend_from_slice(b" *");
        let Ok(expected_str) = std::str::from_utf8(&expected) else { continue };
        let mut offset = cm.start;
        for line in raw.split(|&b| b == b'\n') {
            let ws = line.iter().take_while(|&&b| b == b'\t' || b == b' ').count();
            if ws > 0
                && line.get(ws) == Some(&b'*')
                && no_inner_terminator(&line[ws + 1..])
                && &line[..=ws] != expected.as_slice()
                && !supp.suppressed(offset + ws as u32 + 1, "standard:block-comment-initial-star-alignment")
            {
                edits.push(Edit {
                    start: offset as usize,
                    end: offset as usize + ws + 1,
                    replacement: expected_str.to_string(),
                });
            }
            offset += line.len() as u32 + 1;
        }
    }
}

fn nl_or_none(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_none_or(|l| l.is_ws_with_newline(f))
}

fn ws_no_newline(f: &KtFile, l: Option<Leaf>) -> Option<Leaf> {
    l.filter(|l| l.is_ws() && !l.is_ws_with_newline(f))
}

pub(super) fn fix_comment_wrapping(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    for (ci, cm) in f.lexed.comments.iter().enumerate() {
        if cm.kind != CommentKind::Block {
            continue;
        }
        let me = Leaf::Comment(ci as u32);
        let before = ws_no_newline(f, prev_leaf(f, me)).unwrap_or(me);
        let after = ws_no_newline(f, next_leaf(f, me)).unwrap_or(me);
        let before_prev = prev_leaf(f, before);
        let after_next = next_leaf(f, after);
        let a = !nl_or_none(f, before_prev);
        let b = !nl_or_none(f, after_next);
        // ktlint only autocorrects `!a && b` (a block comment starting a line followed by code on the same line).
        if a || !b {
            continue;
        }
        if let Some(next_el) = after_next {
            if before_prev.and_then(Leaf::tok).is_some_and(|t| f.tok(t).kind == T::LBrace)
                && next_el.tok().is_some_and(|t| f.tok(t).kind == T::RBrace)
            {
                continue;
            }
            let next_start = next_el.start(f);
            if !supp.suppressed(next_start, "standard:comment-wrapping") {
                let ind = indent20(f, cm.start);
                upsert_ws_before(f, next_start, ind, edits);
            }
        }
    }
}

pub(super) fn fix_kdoc_wrapping(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    for (ci, cm) in f.lexed.comments.iter().enumerate() {
        if cm.kind != CommentKind::KDoc {
            continue;
        }
        let me = Leaf::Comment(ci as u32);
        // ktlint only autocorrects a KDoc followed by another element on the same line.
        if let Some(n) = next_leaf(f, me).filter(|l| !l.is_ws_with_newline(f)) {
            if !supp.suppressed(n.start(f), "standard:kdoc-wrapping") {
                let ind = indent20(f, cm.start);
                upsert_ws_after(f, cm.end, ind, edits);
            }
        }
    }
}
