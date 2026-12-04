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
        // A `#!` line is a comment to the compiler, though not to lintel's lexer.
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
                    let text = &src[c.start as usize..c.end as usize];
                    if text.contains(&b'\r') {
                        // The compiler never sees a `\r`: lex the comment as it reads it,
                        // and find the places in what is written.
                        let mut clean = Vec::with_capacity(text.len());
                        let mut origin = Vec::with_capacity(text.len());
                        for (at, &b) in text.iter().enumerate() {
                            if b == b'\n' && at > 0 && text[at - 1] == b'\r' {
                                continue;
                            }
                            // (A `\r\n` is the compiler's `\n`, where the `\r` is.)
                            clean.push(if b == b'\r' { b'\n' } else { b });
                            origin.push(at as u32);
                        }
                        kdoc_tab_whitespace(&clean, |at| out.at(owner, c.start + origin[at], MSG));
                    } else {
                        kdoc_tab_whitespace(text, |at| out.at(owner, c.start + at as u32, MSG));
                    }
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

/// Whether the compiler binds the comments above a node to it, so that it starts at them.
fn takes_comments(k: K) -> bool {
    matches!(
        k,
        K::Class
            | K::ObjectDeclaration
            | K::Fun
            | K::Property
            | K::TypeAlias
            | K::SecondaryConstructor
            | K::ClassInitializer
            | K::EnumEntry
            | K::DestructuringDeclaration
            | K::ValueParameter
            | K::PropertyAccessor
    )
}

/// Where a declaration starts in the compiler's tree: at the comments bound to it. A parameter
/// and a local variable take a doc comment only.
fn bound_start(f: &KtFile, n: u32) -> u32 {
    let doc_only = match f.tree.k(n) {
        K::ValueParameter => true,
        K::Property | K::DestructuringDeclaration => is_local(f, n),
        _ => false,
    };
    if !doc_only {
        return psi_start(f, n);
    }
    let first = f.span(n).0;
    let t = f.tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    for c in comments[..hi].iter().rev() {
        if c.start < prev_end {
            break;
        }
        if c.kind == CommentKind::KDoc {
            return c.start;
        }
    }
    first
}

/// The node a stretch between two tokens (whitespace, or a comment) is inside of in the
/// compiler's tree: the innermost node around it, or the declaration right after it when
/// that declaration starts at a comment before the stretch. That is where `@Suppress` counts.
fn gap_owner(f: &KtFile, start: u32, end: u32) -> u32 {
    let tree = f.tree;
    let toks = f.toks();
    let next = toks.partition_point(|t| t.start < end) as u32;
    if next as usize >= toks.len() || toks[next as usize].kind == T::Eof {
        return 0;
    }
    let around = if next > 0 { enclosing(f, next - 1, next) } else { 0 };
    let mut n = innermost(f, next);
    while n != around && tree.tok_start[n as usize] == next {
        if takes_comments(tree.k(n)) && bound_start(f, n) <= start {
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

/// Calls `each` with the offset of every whitespace token of a doc comment that has a tab in it.
///
/// A doc comment has a syntax tree of its own in the compiler, made from the tokens of the KDoc
/// lexer, and only some of its whitespace is a whitespace token there: a line break with the
/// indentation of the next line is one (in most states), and so is the whitespace right after a
/// tag (`@param`, `@return`) and after a tag's reference (`@param name`); whitespace within a
/// line of text, or of a code block, is part of the text.
fn kdoc_tab_whitespace(text: &[u8], mut each: impl FnMut(usize)) {
    let mut lexer = kdoc::Lexer::new(text);
    // Adjacent whitespace tokens are one token (`KDocLexer`'s merge function).
    let mut run: Option<usize> = None;
    let mut end = 0;
    while let Some((start, to, whitespace)) = lexer.advance() {
        if whitespace {
            run.get_or_insert(start);
        } else if let Some(from) = run.take() {
            if text[from..end].contains(&b'\t') {
                each(from);
            }
        }
        end = to;
    }
    if let Some(from) = run {
        if text[from..end].contains(&b'\t') {
            each(from);
        }
    }
}

/// The Kotlin compiler's KDoc lexer (`org.jetbrains.kotlin.kdoc.lexer._KDocLexer`, generated by
/// JFlex from `KDoc.flex`; the version in detekt 2.0.0-alpha.7), as far as telling whitespace
/// tokens from the rest needs it: the generated automaton's tables as they are, and the rules'
/// actions. Which whitespace is a token depends on the lexer's state (text, tag, indented or
/// fenced code block, code span), so nothing short of the lexer says it exactly.
mod kdoc {
    // Lexical states.
    const LINE_BEGINNING: u8 = 2;
    const CONTENTS_BEGINNING: u8 = 4;
    const TAG_BEGINNING: u8 = 6;
    const TAG_TEXT_BEGINNING: u8 = 8;
    const CONTENTS: u8 = 10;
    const CODE_BLOCK: u8 = 12;
    const CODE_BLOCK_LINE_BEGINNING: u8 = 14;
    const CODE_BLOCK_CONTENTS_BEGINNING: u8 = 16;
    const INDENTED_CODE_BLOCK: u8 = 18;
    const CODE_SPAN_CONTENTS: u8 = 20;
    const CODE_SPAN_LINE_BEGINNING: u8 = 22;

    static LEXSTATE: [u8; 24] = [
        0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 6, 6, 9, 9, 10, 10,
    ];
    static ACTION: [u8; 90] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 2, 3, 4, 5, 6, 7, 2, 2, 8, 2, 2, 9, 2, 10, 11, 10,
        10, 10, 10, 9, 12, 13, 14, 12, 15, 12, 12, 16, 17, 16, 18, 19, 0, 0, 0, 0, 20, 0, 0, 0, 21, 22, 9, 0, 11, 0, 0, 0,
        0, 0, 0, 23, 0, 0, 24, 0, 0, 0, 9, 0, 0, 0, 11, 0, 11, 0, 25, 0, 26, 0, 0, 27, 0, 0,
    ];
    static ROWMAP: [u16; 90] = [
        0, 19, 38, 57, 76, 95, 114, 133, 152, 171, 190, 209, 228, 247, 266, 285, 247, 304, 247, 247, 247, 323, 342, 361, 380, 266, 399, 418, 437, 247, 456, 266,
        475, 494, 513, 532, 247, 551, 247, 266, 570, 589, 608, 247, 247, 266, 627, 646, 665, 684, 703, 266, 247, 722, 741, 760, 247, 779, 798, 817, 836, 855, 874, 893,
        912, 931, 950, 247, 589, 608, 247, 969, 988, 1007, 1026, 1045, 494, 1064, 247, 1083, 1102, 1121, 247, 1140, 247, 1159, 1178, 247, 1197, 1216,
    ];
    static ATTRIBUTE: [u8; 90] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 1, 1, 9, 1, 9, 9, 9, 1, 1, 1, 1, 1, 1, 1, 1, 9, 1, 1,
        1, 1, 1, 1, 9, 1, 9, 1, 1, 1, 1, 9, 9, 1, 1, 1, 1, 1, 1, 0, 9, 0, 0, 0, 9, 1, 1, 0, 1, 0, 0, 0,
        0, 0, 0, 9, 0, 0, 9, 0, 0, 0, 1, 0, 0, 0, 9, 0, 1, 0, 9, 0, 9, 0, 0, 9, 0, 0,
    ];
    static ASCII_CLASS: [u8; 128] = [
        0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 0, 1, 3, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 4, 4, 4, 5, 4, 4, 4, 6, 7, 8, 4, 4, 4, 9, 10, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 4, 4, 4, 4, 4, 4,
        12, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 14, 15, 16, 4, 5,
        17, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 4, 4, 4, 18, 0,
    ];
    static TRANS: [i8; 1235] = [
        13, 13, 13, 13, 13, 13, 13, 13, 14, 13, 15, 13, 13, 13, 13, 13, 13, 13, 13,
        16, 17, 18, 18, 16, 16, 19, 20, 21, 16, 16, 16, 16, 16, 22, 23, 16, 16, 16,
        16, 24, 18, 18, 16, 16, 19, 20, 25, 16, 16, 16, 26, 16, 22, 23, 16, 27, 28,
        29, 17, 18, 18, 29, 30, 29, 29, 31, 29, 29, 29, 29, 30, 32, 29, 29, 33, 29,
        29, 17, 18, 18, 29, 29, 29, 29, 31, 29, 29, 29, 29, 29, 34, 29, 29, 29, 29,
        16, 24, 18, 18, 16, 16, 19, 20, 25, 16, 16, 16, 16, 16, 22, 23, 16, 35, 16,
        36, 37, 38, 38, 36, 36, 36, 36, 39, 36, 36, 36, 36, 36, 36, 36, 36, 36, 36,
        36, 17, 38, 38, 36, 36, 36, 36, 40, 36, 36, 36, 36, 36, 36, 36, 36, 41, 42,
        36, 37, 38, 38, 36, 36, 36, 36, 39, 36, 36, 36, 36, 36, 36, 36, 36, 41, 42,
        43, 43, 44, 44, 43, 43, 43, 43, 45, 43, 43, 43, 43, 43, 43, 43, 43, 46, 43,
        13, 17, 13, 13, 13, 13, 13, 13, 47, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 48, 49,
        -1, -1, 50, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, 51, -1, 52, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, 53, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, 17, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, 21, -1, 52, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, 54, -1, -1, -1, -1, -1, -1, -1, 54, -1, -1, -1, 55, -1,
        -1, -1, -1, -1, 56, 56, 56, 56, 56, 56, 56, -1, 56, -1, 56, 56, 56, 56, 56,
        -1, 24, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, 57, -1, -1, -1, -1, -1, -1, -1, 57, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 58, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 59,
        -1, -1, -1, -1, -1, 30, -1, -1, -1, 60, -1, 30, -1, 30, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, 61, -1, -1, -1, -1, -1, -1, -1, 61, -1, -1, -1, 62, -1,
        63, 63, -1, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, -1, 63,
        -1, -1, -1, -1, -1, 64, -1, -1, -1, -1, -1, -1, -1, 64, -1, -1, -1, 65, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 35, -1,
        -1, 37, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, 40, -1, 52, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, 66, 67, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 68, -1,
        -1, 66, 67, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 69,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 46, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, 47, -1, 52, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 48, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 49,
        -1, 50, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, 70, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, 54, -1, -1, -1, 71, -1, 54, -1, 54, -1, -1, 72, -1, -1,
        73, 73, -1, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, -1, 73,
        -1, -1, -1, -1, -1, 57, -1, -1, -1, -1, -1, 57, -1, 57, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 74, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 75,
        -1, -1, -1, -1, -1, 30, -1, -1, -1, 60, -1, -1, -1, 30, -1, -1, -1, 76, -1,
        -1, -1, -1, -1, -1, 61, -1, -1, -1, 77, -1, 61, -1, 61, -1, -1, 78, -1, -1,
        79, 79, -1, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, -1, 79,
        63, 63, -1, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 63, 80, 63,
        -1, -1, -1, -1, -1, 64, -1, -1, -1, 81, -1, 64, -1, 64, -1, -1, 82, -1, -1,
        83, 83, -1, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, -1, 83,
        -1, 66, 67, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, 54, -1, -1, -1, 71, -1, -1, -1, 54, -1, -1, 72, 55, -1,
        84, 84, 84, 84, 84, 84, -1, 84, 84, 84, 84, 84, 84, 84, -1, 84, 84, 84, 84,
        73, 73, -1, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 73, 85, 73,
        86, 86, 87, 87, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 74, 86,
        75, 75, 87, 87, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75, 75,
        -1, -1, -1, -1, -1, 61, -1, -1, -1, 77, -1, -1, -1, 61, -1, -1, 78, 62, -1,
        79, 79, -1, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 79, 88, 79,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, 60, -1, -1, -1, -1, -1, -1, -1, -1, -1,
        -1, -1, -1, -1, -1, 64, -1, -1, -1, 81, -1, -1, -1, 64, -1, -1, 82, 65, -1,
        83, 83, -1, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 83, 89, 83,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, 71, -1, -1, -1, -1, -1, -1, 72, -1, -1,
        86, 86, 87, 87, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, 86, -1, 86,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, 77, -1, -1, -1, -1, -1, -1, 78, -1, -1,
        -1, -1, -1, -1, -1, -1, -1, -1, -1, 81, -1, -1, -1, -1, -1, -1, 82, -1, -1,
    ];

    /// The automaton's character class. Outside ASCII there are two: what may start a Java
    /// identifier (letters, currency signs, connecting punctuation), and the rest.
    fn class(c: char) -> usize {
        if (c as u32) < 128 {
            return ASCII_CLASS[c as usize] as usize;
        }
        let identifier_start = c.is_alphabetic()
            || matches!(c, '\u{A2}'..='\u{A5}' | '\u{20A0}'..='\u{20C0}' | '\u{203F}' | '\u{2040}' | '\u{2054}' | '\u{FE33}' | '\u{FE34}' | '\u{FE4D}'..='\u{FE4F}' | '\u{FF3F}' | '\u{FF04}' | '\u{FFE0}' | '\u{FFE1}' | '\u{FFE5}' | '\u{FFE6}');
        if identifier_start {
            ASCII_CLASS[b'a' as usize] as usize
        } else {
            0
        }
    }

    fn next_state(state: usize, c: char) -> i8 {
        TRANS[ROWMAP[state] as usize + class(c)]
    }

    pub struct Lexer<'a> {
        text: &'a [u8],
        state: u8,
        marked: usize,
        start: usize,
        consecutive_line_breaks: u32,
        fence_char: u8,
        fence_length: i64,
        /// `lastBlockType`: `None` until the first block, then whether it was code.
        last_block_code: Option<bool>,
    }

    impl<'a> Lexer<'a> {
        pub fn new(text: &'a [u8]) -> Lexer<'a> {
            Lexer { text, state: 0, marked: 0, start: 0, consecutive_line_breaks: 0, fence_char: 0, fence_length: -1, last_block_code: None }
        }

        /// The character at a byte offset, and how many bytes it takes.
        fn char_at(&self, at: usize) -> (char, usize) {
            let b = self.text[at];
            if b < 0x80 {
                return (b as char, 1);
            }
            let len = match b {
                0xC0..=0xDF => 2,
                0xE0..=0xEF => 3,
                0xF0..=0xF7 => 4,
                _ => 1,
            };
            match self.text.get(at..at + len).and_then(|s| std::str::from_utf8(s).ok()).and_then(|s| s.chars().next()) {
                Some(c) => (c, len),
                None => ('\u{FFFD}', 1),
            }
        }

        /// Where the character before a byte offset starts.
        fn before(&self, at: usize) -> usize {
            let mut p = at - 1;
            while p > 0 && (self.text[p] & 0xC0) == 0x80 {
                p -= 1;
            }
            p
        }

        fn begin(&mut self, state: u8) {
            self.state = state;
        }

        /// `yybeginAndUpdate`: line breaks in a row are counted (a blank line is two).
        fn begin_and_update(&mut self, state: u8) {
            self.consecutive_line_breaks = if state == LINE_BEGINNING || state == CODE_BLOCK_LINE_BEGINNING { self.consecutive_line_breaks + 1 } else { 0 };
            self.state = state;
        }

        /// How many times the token's first character is repeated at its start.
        fn count_repeating(&self, c: u8) -> i64 {
            let mut i = self.start;
            while i < self.marked && self.text[i] == c {
                i += 1;
            }
            (i - self.start) as i64
        }

        /// A closing fence: the same character, as many times, as the one that opened it.
        fn closes_fence(&mut self) -> bool {
            let c = self.text[self.start];
            if self.count_repeating(c) == self.fence_length && c == self.fence_char {
                self.fence_char = 0;
                self.fence_length = -1;
                return true;
            }
            false
        }

        /// The next token: where it starts, where it ends, and whether it is whitespace.
        pub fn advance(&mut self) -> Option<(usize, usize, bool)> {
            let n = self.text.len();
            self.start = self.marked;
            let mut current = self.marked;
            let mut state = LEXSTATE[self.state as usize] as usize;
            let mut accepted: Option<usize> = if ATTRIBUTE[state] & 1 == 1 { Some(state) } else { None };
            let mut marked = self.marked;
            loop {
                if current >= n {
                    if current == self.start {
                        return None;
                    }
                    break;
                }
                let (c, len) = self.char_at(current);
                current += len;
                let next = next_state(state, c);
                if next < 0 {
                    break;
                }
                state = next as usize;
                let attribute = ATTRIBUTE[state];
                if attribute & 1 == 1 {
                    accepted = Some(state);
                    marked = current;
                    if attribute & 8 == 8 {
                        break;
                    }
                }
            }
            self.marked = marked;
            // (The lexer's last rule matches any character, so something is always accepted.)
            let action = accepted.map_or(1, |s| ACTION[s]);
            let mut whitespace = false;
            match action {
                // A character no rule wants.
                1 => self.last_block_code = Some(false),
                // Text.
                2 | 5 | 6 | 21 => {
                    self.last_block_code = Some(false);
                    self.begin_and_update(CONTENTS);
                }
                // Whitespace within a line, after a tag or its reference, or in a code span
                // line that has no `*` yet.
                3 => whitespace = true,
                // Whitespace with a line break.
                4 => {
                    self.begin_and_update(LINE_BEGINNING);
                    whitespace = true;
                }
                // The `*` a line begins with.
                7 => self.begin(CONTENTS_BEGINNING),
                // Whitespace within a line of text. Right after the `*`, four or more
                // characters of it, or a tab at either end, begin an indented code block,
                // unless a paragraph is under way (no blank line since its last text).
                8 => {
                    let run = &self.text[self.start..self.marked];
                    if self.state == CONTENTS_BEGINNING
                        && (run.len() >= 4 || run.first() == Some(&b'\t') || run.last() == Some(&b'\t'))
                        && (self.last_block_code != Some(false) || self.consecutive_line_breaks >= 2)
                    {
                        self.begin(INDENTED_CODE_BLOCK);
                        self.last_block_code = Some(true);
                    } else {
                        self.begin(if self.state == CONTENTS_BEGINNING { CONTENTS_BEGINNING } else { CONTENTS });
                    }
                }
                // Backticks: a code span opens.
                9 => {
                    self.fence_char = self.text[self.start];
                    self.fence_length = self.count_repeating(self.fence_char);
                    self.begin_and_update(CODE_SPAN_CONTENTS);
                }
                10 | 25 => self.begin_and_update(CONTENTS),
                // A tag's reference.
                11 => self.begin_and_update(TAG_TEXT_BEGINNING),
                // Code block text.
                12 => {
                    let to = if self.state == INDENTED_CODE_BLOCK { INDENTED_CODE_BLOCK } else { CODE_BLOCK };
                    self.begin_and_update(to);
                }
                13 | 16 | 20 => {}
                // A line break in a code block.
                14 => {
                    let to = if self.state == INDENTED_CODE_BLOCK { LINE_BEGINNING } else { CODE_BLOCK_LINE_BEGINNING };
                    self.begin_and_update(to);
                    whitespace = true;
                }
                15 => self.begin(CODE_BLOCK_CONTENTS_BEGINNING),
                // A line break in a code span.
                17 => {
                    self.begin_and_update(CODE_SPAN_LINE_BEGINNING);
                    whitespace = true;
                }
                // Backticks in a code span: they close it if they are as many as opened it.
                18 => {
                    if self.closes_fence() {
                        self.begin_and_update(CONTENTS);
                    }
                }
                19 => self.begin_and_update(CODE_SPAN_CONTENTS),
                // A tag: one that takes a reference is followed by it.
                22 => {
                    self.last_block_code = Some(false);
                    let name = &self.text[self.start + 1..self.marked];
                    let takes_reference =
                        [&b"param"[..], b"property", b"throws", b"exception", b"sample", b"see"].iter().any(|t| name.eq_ignore_ascii_case(t));
                    self.begin_and_update(if takes_reference { TAG_BEGINNING } else { TAG_TEXT_BEGINNING });
                }
                // What may be a closing code fence. Its rule has a trailing context (only
                // whitespace may follow on the line), which the generated lexer takes off the
                // match again by running two more automata over it, forth and back.
                23 => {
                    let mut fin = vec![false; self.marked - self.start + 2];
                    let mut f_state: i64 = 11;
                    let mut f_pos = self.start;
                    while f_state != -1 && f_pos < self.marked {
                        fin[f_pos - self.start] = ATTRIBUTE[f_state as usize] & 1 == 1;
                        let (c, len) = self.char_at(f_pos);
                        f_pos += len;
                        f_state = next_state(f_state as usize, c) as i64;
                    }
                    if f_state != -1 {
                        fin[f_pos - self.start] = ATTRIBUTE[f_state as usize] & 1 == 1;
                    }
                    let mut b_state: usize = 12;
                    let mut b_pos = self.marked;
                    while !fin[b_pos - self.start] || ATTRIBUTE[b_state] & 1 != 1 {
                        if b_pos <= self.start {
                            break;
                        }
                        let p = self.before(b_pos);
                        let (c, _) = self.char_at(p);
                        b_pos = p;
                        let next = next_state(b_state, c);
                        if next < 0 {
                            break;
                        }
                        b_state = next as usize;
                    }
                    self.marked = b_pos;
                    if self.closes_fence() {
                        self.begin_and_update(CONTENTS);
                    }
                }
                24 => self.begin_and_update(CONTENTS_BEGINNING),
                // A `[link]` (not followed by `(` or `[`, which is given back).
                26 => {
                    self.marked = self.before(self.marked);
                    self.last_block_code = Some(false);
                    self.begin_and_update(CONTENTS);
                }
                // A code fence opens (the line break after it is given back).
                27 => {
                    self.marked = self.before(self.marked);
                    self.last_block_code = Some(true);
                    self.fence_char = self.text[self.start];
                    self.fence_length = self.count_repeating(self.fence_char);
                    self.begin_and_update(CODE_BLOCK_LINE_BEGINNING);
                }
                _ => {}
            }
            if self.marked <= self.start {
                // (No rule matches nothing; this only keeps the loop moving on text that is
                // not UTF-8.)
                self.marked = self.start + self.char_at(self.start).1;
            }
            Some((self.start, self.marked, whitespace))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares the doc comment whitespace with the compiler's own KDoc lexer: a file of
    /// `<offsets, comma-separated>\t<comment, with \n and \t escaped>` rows, named by
    /// `LINTEL_KDOC_CORPUS`. Without the variable there is nothing to compare.
    #[test]
    fn kdoc_whitespace_agrees_with_the_compiler() {
        let Ok(path) = std::env::var("LINTEL_KDOC_CORPUS") else { return };
        let text = std::fs::read_to_string(path).unwrap();
        let mut wrong = 0;
        for row in text.split('\n') {
            let Some((expected, line)) = row.split_once('\t') else { continue };
            let comment = line.replace("\\n", "\n").replace("\\t", "\t");
            let mut got = Vec::new();
            // (The compiler counts characters, not bytes.)
            kdoc_tab_whitespace(comment.as_bytes(), |at| got.push(comment[..at].chars().count().to_string()));
            let got = got.join(",");
            if got != expected {
                wrong += 1;
                if wrong <= 25 {
                    eprintln!("compiler [{expected}] lintel [{got}]: {line}");
                }
            }
        }
        assert_eq!(wrong, 0);
    }
}
