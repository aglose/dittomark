//! `standard:max-line-length` (`MaxLineLengthRule`): a line longer than `max_line_length`.
//!
//! ktlint measures from the last leaf of a line (one followed by a line break, or the last of the
//! file): the line runs from the nearest leaf before it that holds a line break and is not a
//! comment, its leading line breaks dropped, to the next line break. So a line after one that ends
//! in white space is measured as that white space, and is never too long; and the finding's offset
//! is that leaf's start plus the limit plus one, which lands a column early after a blank line and a
//! column late on the first line of the file. Not checked: the package and import directives,
//! KDoc, raw strings over several lines, a line holding only a string (and a comma after it), and
//! a line holding only a comment. `ktlint_ignore_back_ticked_identifier` leaves `` `names` `` out
//! of the count.
//!
//! Missed: a finding whose offset falls between the two halves of a character outside the Basic
//! Multilingual Plane (an emoji), which a byte offset cannot name.

use crate::kotlin::leaves::{self, Leaf};
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:max-line-length")
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let ec = super::props(out);
        let max = ec.max_line_length();
        if max == i32::MAX || max <= 0 {
            return;
        }
        let max = max as usize;
        // No line is longer in UTF-16 units than in bytes: most files stop here.
        if !f.src.split(|&b| b == b'\n').any(|l| l.len() > max) {
            return;
        }
        // ktlint reports nothing but the syntax error in a file that does not parse.
        if (0..f.tree.len()).any(|n| f.tree.k(n) == K::Error) {
            return;
        }
        let ignore_backticked =ec.bool("ktlint_ignore_back_ticked_identifier", false);
        let all = leaves::all(f);
        let has_break = |l: &Leaf| !l.is_comment() && l.text(f).iter().any(|&b| b == b'\n' || b == b'\r');
        for (i, &l) in all.iter().enumerate() {
            if l.is_ws() {
                continue;
            }
            match all.get(i + 1) {
                None => {}
                Some(n) if n.is_ws() && n.text(f).iter().any(|&b| b == b'\n' || b == b'\r') => {}
                Some(_) => continue,
            }
            // The first leaf of the line: the nearest one before that holds a line break (and is
            // not a comment), else the file's first leaf.
            let first = all[..i].iter().rposition(has_break).unwrap_or(0);
            let first_leaf = if i == 0 { l } else { all[first] };
            if ignore_backticked && first == 0 && i > 0 && !has_break(&all[0]) && is_backticked(f, all[0]) {
                // ktlint fails on this line (its first leaf filtered away); nothing is reported.
                continue;
            }
            let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
            let start = (first_leaf.start(f) as usize).max(bom);
            let mut s = start;
            while s < f.src.len() && (f.src[s] == b'\n' || f.src[s] == b'\r') {
                s += 1;
            }
            let mut e = s;
            while e < f.src.len() && f.src[e] != b'\n' && f.src[e] != b'\r' {
                e += 1;
            }
            let mut len = utf16_len(&f.src[s..e]);
            if ignore_backticked {
                for &x in &all[first..] {
                    if x.start(f) as usize >= e {
                        break;
                    }
                    if x.start(f) as usize >= s && is_backticked(f, x) {
                        len -= utf16_len(x.text(f));
                    }
                }
            }
            if len <= max || excluded(f, &all, i) {
                continue;
            }
            if let Some(off) = advance(f.src, start, max + 1) {
                out.ktlint(off as u32, format!("Exceeded max line length ({max})"));
            }
        }
    }
}

fn is_backticked(f: &KtFile, l: Leaf) -> bool {
    match l {
        Leaf::Tok(t) => {
            let s = f.tok_text(t);
            f.tok(t).kind == T::Ident && s.len() >= 2 && s[0] == b'`' && s[s.len() - 1] == b'`'
        }
        _ => false,
    }
}

fn utf16_len(s: &[u8]) -> usize {
    s.iter().map(|&b| ((b & 0xC0) != 0x80) as usize + (b >= 0xF0) as usize).sum()
}

/// The byte offset `units` UTF-16 units of ktlint's text (where `\r\n` is one line break) after
/// `from`; `None` past the end or inside a character.
fn advance(src: &[u8], from: usize, units: usize) -> Option<usize> {
    let mut at = from;
    let mut left = units;
    while left > 0 {
        let b = *src.get(at)?;
        let (bytes, n) = if b == b'\r' && src.get(at + 1) == Some(&b'\n') {
            (2, 1)
        } else if b < 0x80 {
            (1, 1)
        } else if b >= 0xF0 {
            (4, 2)
        } else if b >= 0xE0 {
            (3, 1)
        } else {
            (2, 1)
        };
        if n > left {
            return None;
        }
        left -= n;
        at += bytes;
    }
    (at <= src.len()).then_some(at)
}

/// The lines ktlint does not check, by the last leaf of the line (`all[i]`).
fn excluded(f: &KtFile, all: &[Leaf], i: usize) -> bool {
    let tree = f.tree;
    let l = all[i];
    let prev = if i > 0 { Some(all[i - 1]) } else { None };
    let prev_is_break = prev.is_none_or(|p| p.is_ws() && p.text(f).iter().any(|&b| b == b'\n' || b == b'\r'));
    match l {
        Leaf::Comment(c) => {
            let cm = f.lexed.comments[c as usize];
            if cm.kind == CommentKind::KDoc || prev_is_break {
                return true;
            }
            // A comment after a directive on its line is part of the directive; one inside a
            // string's template entry is not looked at as ktlint does.
            let t = f.lexed.toks.partition_point(|k| k.start < cm.start) as u32;
            if t == 0 {
                return false;
            }
            if super::util::inside(f, t - 1, &[K::PackageDirective, K::ImportDirective]) {
                return true;
            }
            let mut n = Some(leaves::owner(f, t - 1));
            while let Some(x) = n {
                if tree.k(x) == K::StringTemplate && f.span(x).1 > cm.start {
                    return true;
                }
                n = tree.parent_of(x);
            }
            false
        }
        Leaf::Tok(t) => {
            if super::util::inside(f, t, &[K::PackageDirective, K::ImportDirective]) {
                return true;
            }
            let o = leaves::owner(f, t);
            // Part of a raw string over several lines.
            let template = if tree.k(o) == K::StringTemplate { Some(o) } else { tree.ancestor(o, &[K::StringTemplate]) };
            if let Some(st) = template {
                let text = f.text(st);
                if text.starts_with(b"\"\"\"") && text.contains(&b'\n') {
                    return true;
                }
            }
            if only_string_on_line(f, t) {
                return true;
            }
            if f.tok(t).kind == T::Comma {
                if let Some(Leaf::Tok(p)) = prev {
                    if only_string_on_line(f, p) {
                        return true;
                    }
                }
            }
            false
        }
        Leaf::Ws(..) => true,
    }
}

/// `isLineOnlyContainingSingleTemplateString`: the token is a quote of a string template that
/// starts its line (or the file).
fn only_string_on_line(f: &KtFile, t: u32) -> bool {
    let o = leaves::owner(f, t);
    if f.tree.k(o) != K::StringTemplate || !matches!(f.tok(t).kind, T::OpenQuote | T::CloseQuote) {
        return false;
    }
    let first = f.tree.tok_start[o as usize];
    leaves::prev_leaf_of_tok(f, first).is_none_or(|p| p.is_ws_with_newline(f) || (p.is_ws() && p.text(f).contains(&b'\r')))
}
