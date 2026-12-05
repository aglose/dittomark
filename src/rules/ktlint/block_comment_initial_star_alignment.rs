//! `standard:block-comment-initial-star-alignment` (`BlockCommentInitialStarAlignmentRule`): in a
//! block comment (not a doc comment), a line that starts with white space and a `*` must have
//! exactly the indent of the line the comment starts on, plus one space, before the star.

use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:block-comment-initial-star-alignment")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::Block {
                continue;
            }
            let text = &f.src[cm.start as usize..cm.end as usize];
            if !text.contains(&b'\n') {
                continue;
            }
            // `indentWithoutNewlinePrefix`: what follows the last line break of the nearest white
            // space with a line break before the comment, then " *".
            let mut expected: Vec<u8> = Vec::new();
            let mut l = prev_leaf(f, Leaf::Comment(c));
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
            let mut offset = cm.start;
            for line in text.split(|&b| b == b'\n') {
                // `^([\t ]+\*)(.*)$`
                let ws = line.iter().take_while(|&&b| b == b'\t' || b == b' ').count();
                if ws > 0 && line.get(ws) == Some(&b'*') && no_inner_terminator(&line[ws + 1..]) && &line[..=ws] != expected.as_slice() {
                    out.ktlint(offset + ws as u32 + 1, "Initial star should align with start of block comment");
                }
                offset += line.len() as u32 + 1;
            }
        }
    }
}

/// Whether `(.*)$` matches the rest of a line: `.` stops at a line terminator (`\r`, U+0085,
/// U+2028, U+2029), and `$` accepts one only at the very end.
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
