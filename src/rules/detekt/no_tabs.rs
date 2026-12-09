//! detekt `NoTabs` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/NoTabs.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NoTabs",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Tab character is in use.";

/// The characters the Kotlin lexer makes whitespace of (`\r` never reaches it: the compiler
/// reads every line separator as `\n`).
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0C | b'\r')
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let src = f.src;
        // Nearly every file ends here.
        let Some(first) = src.iter().position(|&b| b == b'\t') else { return };
        let toks = f.toks();
        let comments = &f.lexed.comments;
        // A `#!` line is a comment to the compiler, though not to greenlight's lexer.
        let shebang_end = if src.strip_prefix(&[0xEF, 0xBB, 0xBF][..]).unwrap_or(src).starts_with(b"#!") {
            src.iter().position(|&b| b == b'\n').unwrap_or(src.len())
        } else {
            0
        };
        let mut i = first.max(shebang_end);
        while i < src.len() {
            let Some(next) = src[i..].iter().position(|&b| b == b'\t') else { break };
            let p = (i + next) as u32;
            // The token and the comment that begin at or before the tab.
            let ti = toks.partition_point(|t| t.start <= p);
            let ci = comments.partition_point(|c| c.start <= p);
            let tok_end = if ti > 0 { toks[ti - 1].end } else { 0 };
            if tok_end > p {
                // In a string's text or a character literal: not whitespace.
                i = tok_end as usize;
                continue;
            }
            if ci > 0 && comments[ci - 1].end > p {
                // In a comment. A line or block comment is one leaf; a doc comment has a tree
                // of its own, with whitespace in it.
                let c = comments[ci - 1];
                if c.kind == CommentKind::KDoc {
                    let owner = gap_owner(f, c.start, c.end);
                    kdoc_tab_whitespace(src, c.start, c.end, |s, e| {
                        out.at(owner, s, MSG);
                        out.sig_span(s, e);
                    });
                }
                i = c.end as usize;
                continue;
            }
            // A run of whitespace between two tokens or comments: one `PsiWhiteSpace`, reported
            // once however many tabs it has, where it starts (which is at the end of the line
            // before, for a line indented with tabs).
            let floor = tok_end.max(if ci > 0 { comments[ci - 1].end } else { 0 }) as usize;
            let mut start = p as usize;
            while start > floor && is_space(src[start - 1]) {
                start -= 1;
            }
            let mut end = p as usize + 1;
            while end < src.len() && is_space(src[end]) {
                end += 1;
            }
            out.at(gap_owner(f, start as u32, end as u32), start as u32, MSG);
            out.sig_span(start as u32, end as u32);
            i = end;
        }
    }
}

/// The innermost node that has token `t` among its tokens.
fn innermost(f: &KtFile, t: u32) -> u32 {
    let tree = f.tree;
    let mut n = (tree.tok_start.partition_point(|&s| s <= t) as u32).saturating_sub(1);
    while !(tree.tok_start[n as usize] <= t && t < tree.tok_end[n as usize]) {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => return 0,
        }
    }
    n
}

/// The innermost node that has both token `a` and token `b` (`a` before `b`).
fn enclosing(f: &KtFile, a: u32, b: u32) -> u32 {
    let tree = f.tree;
    let mut n = innermost(f, a);
    while tree.tok_end[n as usize] <= b {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => break,
        }
    }
    n
}

/// The node a stretch between two tokens (whitespace, or a comment) is inside of in the
/// compiler's tree, which is where `@Suppress` counts: the declaration before it when that
/// declaration's `TrailingCommentsBinder` takes a comment after the stretch (the plain comments
/// after a declaration on its last line are part of it); the declaration after it when that
/// declaration starts at a comment before the stretch (`psi_start`); else the innermost node
/// around it.
fn gap_owner(f: &KtFile, start: u32, end: u32) -> u32 {
    let tree = f.tree;
    let toks = f.toks();
    let next = toks.partition_point(|t| t.start < end) as u32;
    if next > 0 && toks[next as usize - 1].end <= start {
        let prev = next - 1;
        if let Some(d) = trailing_binder_at(f, prev) {
            let limit = toks.get(next as usize).map_or(f.src.len() as u32, |t| t.start);
            if end <= trailing_end(f, toks[prev as usize].end, limit) {
                return d;
            }
        }
    }
    if next as usize >= toks.len() || toks[next as usize].kind == T::Eof {
        return 0;
    }
    let around = if next > 0 { enclosing(f, next - 1, next) } else { 0 };
    let mut n = innermost(f, next);
    while n != around && tree.tok_start[n as usize] == next {
        if comment_binder(f, n) != Binds::Nothing && psi_start(f, n) <= start {
            return n;
        }
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => break,
        }
    }
    around
}

// --- Whitespace inside a doc comment -------------------------------------------------------------

/// Calls `each` with the offset (in `src`) of every whitespace token of the doc comment at
/// `start..end` that has a tab in it.
///
/// A doc comment has a syntax tree of its own in the compiler, made from the tokens of the KDoc
/// lexer, and only some of its whitespace is a whitespace token there: a line break with the
/// indentation of the next line is one (in most states), and so is the whitespace right after a
/// tag (`@param`, `@return`) and after a tag's reference (`@param name`); whitespace within a
/// line of text, or of a code block, is part of the text. Which is which depends on the lexer's
/// state, so this asks the compiler's lexer (`crate::kotlin::kdoc`, which merges adjacent
/// whitespace tokens as `KDocLexer` does and reads `\r\n` and a lone `\r` as one line break).
fn kdoc_tab_whitespace(src: &[u8], start: u32, end: u32, mut each: impl FnMut(u32, u32)) {
    crate::kotlin::kdoc::tokens(src, start, end, |toks| {
        for t in toks {
            if t.kind == crate::kotlin::kdoc::KT::WhiteSpace && src[t.start as usize..t.end as usize].contains(&b'\t') {
                each(t.start, t.end);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares the doc comment whitespace with the compiler's own KDoc lexer: a file of
    /// `<offsets, comma-separated>\t<comment, with \n and \t escaped>` rows, named by
    /// `GREENLIGHT_KDOC_CORPUS`. Without the variable there is nothing to compare.
    #[test]
    fn kdoc_whitespace_agrees_with_the_compiler() {
        let Ok(path) = std::env::var("GREENLIGHT_KDOC_CORPUS") else { println!("kdoc corpus: skipped (GREENLIGHT_KDOC_CORPUS, a file made with a JVM, is not set)"); return };
        let text = std::fs::read_to_string(path).unwrap();
        let mut wrong = 0;
        for row in text.split('\n') {
            let Some((expected, line)) = row.split_once('\t') else { continue };
            let comment = line.replace("\\n", "\n").replace("\\t", "\t");
            let mut got = Vec::new();
            // (The compiler counts characters, not bytes.)
            kdoc_tab_whitespace(comment.as_bytes(), 0, comment.len() as u32, |at, _| got.push(comment[..at as usize].chars().count().to_string()));
            let got = got.join(",");
            if got != expected {
                wrong += 1;
                if wrong <= 25 {
                    eprintln!("compiler [{expected}] greenlight [{got}]: {line}");
                }
            }
        }
        assert_eq!(wrong, 0);
    }
}
