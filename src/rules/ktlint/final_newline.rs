//! `standard:final-newline` (`FinalNewlineRule`): with `insert_final_newline` (the default) a
//! non-empty file whose last leaf is not white space with a line break; without it, a file whose
//! last leaf is white space with a line break. The last leaf is the compiler's tree's last
//! descendant, which can be an empty node.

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
        crate::ktlint_meta!("standard:final-newline")
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        let len = f.src.len() as u32;
        if len <= bom {
            return;
        }
        // The file's last leaf.
        let n = f.lexed.toks.len() as u32;
        let eof = n - 1;
        let from = if eof == 0 { bom } else { f.tok(eof - 1).end };
        let mut last = if eof == 0 { None } else { Some(Leaf::Tok(eof - 1)) };
        if from < f.tok(eof).start {
            each_gap_leaf(f, from, f.tok(eof).start, |l| last = Some(l));
        }
        let mut ws_newline = last.is_some_and(|l| l.is_ws_with_newline(f));
        // A file of a shebang line and white space: the compiler's tree puts the empty package
        // directive and import list (and a script's empty body) after that white space, last.
        let cs = &f.lexed.comments;
        if eof == 0 && cs.len() == 1 && cs[0].kind == crate::kotlin::token::CommentKind::Shebang {
            ws_newline = false;
        }
        if super::props(out).insert_final_newline() {
            if ws_newline {
                return;
            }
            // The offset of the last character (a character outside the BMP would be counted
            // in the middle of its surrogate pair: not reported).
            let mut at = len - 1;
            while at > 0 && f.src[at as usize] & 0xC0 == 0x80 {
                at -= 1;
            }
            if f.src[at as usize] >= 0xF0 {
                return;
            }
            out.ktlint(at, "File must end with a newline (\\n)");
            out.sig_visiting(0);
        } else if ws_newline {
            out.ktlint(last.unwrap().start(f), "Redundant newline (\\n) at the end of file");
            out.sig_visiting(0);
        }
    }
}
