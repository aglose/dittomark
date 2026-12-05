//! `standard:comment-spacing` (`CommentSpacingRule`): an end-of-line comment needs a space before
//! it (when anything but white space precedes it) and after its `//` (unless it is `//` alone,
//! or starts `//noinspection`, `//region`, `//endregion` or `//language=`).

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
        crate::ktlint_meta!("standard:comment-spacing")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            if cm.kind != CommentKind::Line {
                continue;
            }
            // Any leaf directly before it but white space (a token or another comment).
            // (The byte-order mark is not part of ktlint's text.)
            let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
            if cm.start > bom && !is_ws_byte(f.src[cm.start as usize - 1]) {
                out.ktlint(cm.start, "Missing space before //");
            }
            let text = &f.src[cm.start as usize..cm.end as usize];
            if text.len() != 2
                && !text.starts_with(b"// ")
                && !text.starts_with(b"//noinspection")
                && !text.starts_with(b"//region")
                && !text.starts_with(b"//endregion")
                && !text.starts_with(b"//language=")
            {
                out.ktlint(cm.start, "Missing space after //");
            }
        }
    }
}

/// White space as the compiler's lexer sees it.
fn is_ws_byte(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0c)
}
