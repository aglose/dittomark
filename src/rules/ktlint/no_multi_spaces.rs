//! `standard:no-multi-spaces` (`NoMultipleSpacesRule`): white space of more than one character
//! before its first line break (or in all, without one).
//!
//! Inside a doc comment, the KDoc lexer's white space is checked where it is known here: what
//! holds a line break (a line's trailing spaces), and what follows a tag's name on a line that
//! starts `* @tag` outside a code block. What follows a tag's subject ktlint lets align.

use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

const MSG: &str = "Unnecessary long whitespace";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:no-multi-spaces")
    }

    fn wants_gaps(&self) -> bool {
        true
    }

    fn gap(&self, f: &KtFile, _t: u32, from: u32, to: u32, out: &mut Sink) {
        each_gap_leaf(f, from, to, |l| match l {
            Leaf::Ws(s, e) => check(f, s, e, out),
            Leaf::Comment(c) => {
                let cm = f.lexed.comments[c as usize];
                if cm.kind == CommentKind::KDoc {
                    kdoc(f, cm.start, cm.end, out);
                }
            }
            Leaf::Tok(_) => {}
        });
    }
}

/// White space `s..e`: its text before the first line break, longer than one character.
fn check(f: &KtFile, s: u32, e: u32, out: &mut Sink) {
    let b = text(f, s, e);
    let first = match b.iter().position(|&c| c == b'\n') {
        Some(n) => b[..n].strip_suffix(b"\r").unwrap_or(&b[..n]),
        None => b,
    };
    if first.len() > 1 {
        out.ktlint(s + 1, MSG);
    }
}

/// The runs of white space holding a line break inside a doc comment.
fn kdoc(f: &KtFile, s: u32, e: u32, out: &mut Sink) {
    let b = text(f, s, e);
    let ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r' | b'\x0c');
    let mut i = 0;
    while i < b.len() {
        if !ws(b[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < b.len() && ws(b[i]) {
            i += 1;
        }
        if b[start..i].contains(&b'\n') {
            check(f, s + start as u32, s + i as u32, out);
        }
    }
    if b.windows(3).any(|w| w == b"~~~") {
        return;
    }
    // `* @tag  x`: the white space after the tag's name.
    let mut fenced = false;
    let mut line_start = 0;
    for (n, line) in b.split(|&c| c == b'\n').enumerate() {
        let at = line_start;
        line_start += line.len() + 1;
        if n == 0 {
            continue;
        }
        let lead = line.iter().take_while(|&&c| c == b' ' || c == b'\t').count();
        let Some(rest) = line[lead..].strip_prefix(b"*") else { continue };
        let pad = rest.iter().take_while(|&&c| c == b' ' || c == b'\t').count();
        let content = &rest[pad..];
        if content.starts_with(b"```") {
            fenced = !fenced;
            continue;
        }
        if fenced || pad > 1 || !content.starts_with(b"@") {
            continue;
        }
        let name = 1 + content[1..].iter().take_while(|c| c.is_ascii_alphanumeric() || **c == b'_').count();
        if name == 1 {
            continue;
        }
        let after = &content[name..];
        let run = after.iter().take_while(|&&c| c == b' ' || c == b'\t').count();
        if run > 1 && run < after.len() && !matches!(after[run], b'\r' | b'*') {
            let off = at + lead + 1 + pad + name;
            out.ktlint(s + off as u32 + 1, MSG);
        }
    }
}
