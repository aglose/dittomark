//! detekt `EmptyKotlinFile` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyKotlinFile.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyKotlinFile",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["EmptyKtFile"],
};

#[derive(Default)]
pub struct Rule;

/// Kotlin's `Char.isWhitespace()`, which `isBlank` uses: Java's `Character.isWhitespace` or
/// `Character.isSpaceChar`. All of them are in the Basic Multilingual Plane.
fn is_kotlin_whitespace(c: char) -> bool {
    matches!(c,
        '\u{9}'..='\u{d}' | '\u{1c}'..='\u{20}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}'
        | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

/// `isBlank`, leaving at the first character that is not whitespace.
fn is_blank(bytes: &[u8]) -> bool {
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b < 0x80 {
            if !is_kotlin_whitespace(b as char) {
                return false;
            }
            i += 1;
            continue;
        }
        let len = match b {
            0xC0..=0xDF => 2,
            0xE0..=0xEF => 3,
            _ => return false,
        };
        match bytes.get(i..i + len).and_then(|c| std::str::from_utf8(c).ok()).and_then(|c| c.chars().next()) {
            Some(c) if is_kotlin_whitespace(c) => i += len,
            _ => return false,
        }
    }
    true
}

/// Whether a newline lies in the whitespace between two offsets with only whitespace and comments
/// between them: Kotlin's `newlineBeforeCurrentToken()`, for which a newline inside a block
/// comment does not count.
fn newline_between(f: &KtFile, from: usize, to: usize) -> bool {
    let comments = &f.lexed.comments;
    let mut c = comments.partition_point(|c| (c.start as usize) < from);
    let mut i = from;
    while i < to {
        if c < comments.len() && comments[c].start as usize == i {
            i = comments[c].end as usize;
            c += 1;
            continue;
        }
        if f.src[i] == b'\n' || f.src[i] == b'\r' {
            return true;
        }
        i += 1;
    }
    false
}

/// How many of an identifier token's bytes Kotlin's lexer reads as an identifier. lintel's lexer
/// starts and continues an identifier with any byte >= 0x80; Kotlin's wants letters and digits,
/// and makes every other character (a no-break space, say) a token of its own.
fn identifier_len(text: &[u8]) -> usize {
    if text.first() == Some(&b'`') {
        return text.len();
    }
    let Ok(s) = std::str::from_utf8(text) else { return 0 };
    let mut len = 0;
    for c in s.chars() {
        let ok = if c.is_ascii() { c.is_ascii_alphanumeric() || c == '_' } else if len == 0 { c.is_alphabetic() } else { c.is_alphanumeric() };
        if !ok {
            break;
        }
        len += c.len_utf8();
    }
    len
}

/// The length of a string's first character, in bytes.
fn first_char_len(text: &[u8]) -> usize {
    1 + text[1..].iter().take_while(|&&b| (b & 0xC0) == 0x80).count()
}

/// The byte range of the package directive as Kotlin's parser delimits it (`parsePreamble` and
/// `parsePackageName` of `KotlinParsing`), or `None` if the file does not start with one. That is
/// not the name the directive declares, and what it swallows decides whether the rest is blank:
///
/// - modifiers written before `package` are part of it (`public package a`);
/// - the name stops at a newline (`package a.` / `b`: the `b` is outside);
/// - a `.` with no name after it is inside (`package a.`);
/// - one token that cannot be part of a name is swallowed as an error, if it is on the same line
///   and is not `;`, `{` or `}` (`package 1`, `package a.class`), and the name goes on after it
///   if a `.` follows;
/// - a `;` after all that is inside too, across newlines and comments, but `;;` is another token.
///
/// Comments between those tokens are inside as well. Read from the tokens rather than from the
/// tree's `PackageDirective`, which follows the name.
fn psi_package_directive(f: &KtFile) -> Option<(usize, usize)> {
    let toks = f.toks();
    let kind = |i: usize| toks.get(i).map_or(T::Eof, |t| t.kind);
    // Kotlin's lexer reads `;;` as one token, pairing from the left.
    let double_semi = |i: usize| kind(i) == T::Semi && kind(i + 1) == T::Semi && toks[i].end == toks[i + 1].start;
    let mut i = 0;
    // `parseModifierList`: modifier keywords, each with a token after it. An annotation among
    // them would be part of the directive too; that is not followed here (see the rule's notes).
    while (toks[i].soft().is_modifier() || kind(i) == T::In) && kind(i + 1) != T::Eof {
        i += 1;
    }
    if kind(i) != T::Package {
        return None;
    }
    let start = toks[0].start as usize;
    let mut end = toks[i].end as usize;
    i += 1;
    loop {
        // `newlineBeforeCurrentToken()` is true at the end of the file as well.
        if kind(i) == T::Eof || newline_between(f, end, toks[i].start as usize) {
            break;
        }
        if kind(i) == T::Dot {
            end = toks[i].end as usize;
            i += 1;
            continue;
        }
        if kind(i) == T::Ident {
            let text = f.tok_text(i as u32);
            let len = identifier_len(text);
            if len < text.len() {
                // A character Kotlin's lexer does not take into an identifier: the name ends
                // before it, or, if it comes first, with it (swallowed as an error). What follows
                // it within this token is neither a `.` nor a `;`.
                let len = if len == 0 { first_char_len(text) } else { len };
                end = toks[i].start as usize + len;
                if len < text.len() {
                    return Some((start, end));
                }
            } else {
                end = toks[i].end as usize;
            }
            i += 1;
        } else if double_semi(i) {
            end = toks[i + 1].end as usize;
            i += 2;
        } else if !matches!(kind(i), T::Semi | T::LBrace | T::RBrace) {
            // `errorAndAdvance`: any other token is swallowed.
            end = toks[i].end as usize;
            i += 1;
        }
        if kind(i) == T::Dot {
            end = toks[i].end as usize;
            i += 1;
        } else {
            break;
        }
    }
    if kind(i) == T::Semi && !double_semi(i) {
        end = toks[i].end as usize;
    }
    Some((start, end))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let tree = f.tree;
        if tree.len() == 0 || f.toks().is_empty() {
            return;
        }
        // `file.text` without the range of the package directive is blank. The text PSI sees has
        // no byte-order mark. A file with code leaves at its first character that is not
        // whitespace, before or right after the directive.
        let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
        let package = psi_package_directive(f);
        let (start, end) = package.unwrap_or((bom, bom));
        if start < bom || !is_blank(&f.src[bom..start]) || !is_blank(&f.src[end..]) {
            return;
        }
        // `Entity.atPackageOrFirstDecl`: at the package directive. PSI always has one; when none
        // is written it is an empty element at the very start of the file, before any whitespace.
        let name = f.path.rsplit('/').next().unwrap_or(f.path);
        let msg = format!("The empty Kotlin file {name} can be removed.");
        let node = tree.first_child(0).filter(|&c| tree.k(c) == K::PackageDirective).unwrap_or(0);
        let mut off = if package.is_some() { start } else { 0 };
        // The engine counts a byte-order mark as a column of the first line and detekt does not:
        // on that line, report one character earlier.
        if bom > 0 && off > 0 && !f.src[..off].contains(&b'\n') {
            off -= 1;
            while off > 0 && (f.src[off] & 0xC0) == 0x80 {
                off -= 1;
            }
        }
        out.at(node, off as u32, msg);
    }
}
