//! The Kotlin lexer: bytes in, a flat array of tokens out.
//!
//! One pass, no backtracking, no allocation once the output vectors have grown to the size of the
//! largest file a thread has seen (they are cleared and reused, never freed). Every byte is read
//! once. String templates nest (`"a ${b("c")} d"`), so the lexer keeps a small stack of what it
//! is inside.

use super::token::*;
use super::unicode::{in_ranges, IDENT_PART, IDENT_START};

#[derive(Default)]
pub struct Lexed {
    pub toks: Vec<Tok>,
    pub comments: Vec<Comment>,
    /// Byte offset each line starts at. `line_starts[0] == 0`.
    pub line_starts: Vec<u32>,
}

impl Lexed {
    pub fn clear(&mut self) {
        self.toks.clear();
        self.comments.clear();
        self.line_starts.clear();
    }

    /// 1-based line of a byte offset.
    #[inline]
    pub fn line_of(&self, off: u32) -> u32 {
        // partition_point: number of line starts <= off.
        self.line_starts.partition_point(|&s| s <= off) as u32
    }

    /// 1-based line and column of a byte offset, as detekt and lint count them: the column is in
    /// UTF-16 code units (a character outside the BMP is two), and a UTF-8 byte-order mark is not
    /// part of the text (the compiler and lint drop it before they see the file).
    pub fn line_col(&self, src: &[u8], off: u32) -> (u32, u32) {
        let line = self.line_of(off);
        let mut start = self.line_starts[(line - 1) as usize] as usize;
        if start == 0 && src.starts_with(&[0xEF, 0xBB, 0xBF]) {
            start = 3;
        }
        let end = (off as usize).max(start);
        let mut col = 1u32;
        for &b in &src[start..end] {
            // One unit per character, two for a four-byte (astral) one.
            col += ((b & 0xC0) != 0x80) as u32 + (b >= 0xF0) as u32;
        }
        (line, col)
    }

    pub fn line_count(&self) -> u32 {
        self.line_starts.len() as u32
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Str { raw: bool, dollars: u8 },
    Tpl { depth: u32 },
}

/// The code point of the UTF-8 character at `i`, and its length in bytes (a malformed byte is a
/// character of its own, U+FFFD).
#[inline]
fn decode(src: &[u8], i: usize) -> (u32, usize) {
    let b = src[i] as u32;
    let (len, init) = match b {
        0xC0..=0xDF => (2, b & 0x1F),
        0xE0..=0xEF => (3, b & 0x0F),
        0xF0..=0xF7 => (4, b & 0x07),
        _ => return (if b < 0x80 { b } else { 0xFFFD }, 1),
    };
    if i + len > src.len() {
        return (0xFFFD, 1);
    }
    let mut c = init;
    for k in 1..len {
        let x = src[i + k];
        if x & 0xC0 != 0x80 {
            return (0xFFFD, 1);
        }
        c = (c << 6) | (x & 0x3F) as u32;
    }
    (c, len)
}

/// The length of the identifier character at `i` (0 if there is none): a letter or `_`, or, if
/// not `start`, also a digit, as the compiler's lexer has them (see `unicode.rs`).
#[inline(always)]
fn ident_char(src: &[u8], i: usize, start: bool) -> usize {
    let b = src[i];
    if b < 0x80 {
        return (b.is_ascii_alphabetic() || b == b'_' || (!start && b.is_ascii_digit())) as usize;
    }
    let (c, len) = decode(src, i);
    let table: &[(u32, u32)] = if start { &IDENT_START } else { &IDENT_PART };
    if in_ranges(table, c) {
        len
    } else {
        0
    }
}

/// `aux` of a `T::Unknown` that is a lone backtick.
pub(crate) const STRAY_BACKTICK: u8 = 1;

/// The end of the escaped identifier (`` `any text` ``) starting at the backtick at `i`, or 0 if
/// there is none: the compiler's lexer wants at least one character and the closing backtick on
/// the same line.
fn escaped_ident_end(src: &[u8], i: usize) -> usize {
    let mut e = i + 1;
    while e < src.len() && src[e] != b'`' && src[e] != b'\n' {
        e += 1;
    }
    if e < src.len() && src[e] == b'`' && e > i + 1 {
        e + 1
    } else {
        0
    }
}

/// The end of an identifier whose first character ends at `i`.
#[inline(always)]
fn ident_rest(src: &[u8], mut i: usize) -> usize {
    while i < src.len() {
        let l = ident_char(src, i, false);
        if l == 0 {
            break;
        }
        i += l;
    }
    i
}

fn lex_number(src: &[u8], mut i: usize) -> (usize, T) {
    let n = src.len();
    let mut kind = T::IntLit;
    if src[i] == b'0' && i + 1 < n && (src[i + 1] | 0x20) == b'x' {
        i += 2;
        while i < n && (src[i].is_ascii_hexdigit() || src[i] == b'_') {
            i += 1;
        }
    } else if src[i] == b'0' && i + 1 < n && (src[i + 1] | 0x20) == b'b' {
        i += 2;
        // (The compiler's lexer takes any digits here, and reports the bad ones later.)
        while i < n && (src[i].is_ascii_digit() || src[i] == b'_') {
            i += 1;
        }
    } else {
        while i < n && (src[i].is_ascii_digit() || src[i] == b'_') {
            i += 1;
        }
        if i + 1 < n && src[i] == b'.' && src[i + 1].is_ascii_digit() {
            kind = T::FloatLit;
            i += 1;
            while i < n && (src[i].is_ascii_digit() || src[i] == b'_') {
                i += 1;
            }
        }
        if i < n && (src[i] | 0x20) == b'e' {
            // An exponent, its digits optional as in the compiler's lexer (`1e` is a float).
            kind = T::FloatLit;
            i += 1;
            if i < n && (src[i] == b'+' || src[i] == b'-') {
                i += 1;
            }
            while i < n && (src[i].is_ascii_digit() || src[i] == b'_') {
                i += 1;
            }
        }
        if i < n && (src[i] | 0x20) == b'f' {
            return (i + 1, T::FloatLit);
        }
    }
    if kind == T::IntLit {
        if i < n && (src[i] | 0x20) == b'u' {
            i += 1;
        }
        if i < n && (src[i] | 0x20) == b'l' {
            i += 1;
        }
    }
    (i, kind)
}

pub fn lex(src: &[u8], out: &mut Lexed) {
    out.clear();
    out.line_starts.push(0);
    let n = src.len();
    let mut i = 0usize;
    if src.starts_with(&[0xEF, 0xBB, 0xBF]) {
        i = 3;
    }
    if src[i..].starts_with(b"#!") {
        // The compiler's `SHEBANG_COMMENT`, only at the very start of the file.
        let s = i;
        while i < n && src[i] != b'\n' {
            i += 1;
        }
        out.comments.push(Comment { start: s as u32, end: i as u32, kind: CommentKind::Shebang });
    }
    let mut modes: Vec<Mode> = Vec::new();
    let mut nl: u8 = 0;

    macro_rules! push {
        ($kind:expr, $s:expr, $e:expr, $aux:expr) => {{
            out.toks.push(Tok { start: $s as u32, end: $e as u32, kind: $kind, aux: ($aux) | nl });
            nl = 0;
        }};
    }

    loop {
        // Inside a string: the next piece of it.
        if let Some(&Mode::Str { raw, dollars }) = modes.last() {
            if i >= n {
                push!(T::CloseQuote, n, n, 0);
                modes.pop();
                continue;
            }
            let b = src[i];
            if b == b'"' {
                if raw {
                    let mut q = i;
                    while q < n && src[q] == b'"' {
                        q += 1;
                    }
                    if q - i >= 3 {
                        // The last three of a run close it; any before them are content.
                        if q - i > 3 {
                            push!(T::StrPart, i, q - 3, 0);
                        }
                        push!(T::CloseQuote, q - 3, q, 0);
                        modes.pop();
                        i = q;
                    } else {
                        // A lone `"` (or two) is a part of its own, each, as in the compiler.
                        push!(T::StrPart, i, i + 1, 0);
                        i += 1;
                    }
                } else {
                    push!(T::CloseQuote, i, i + 1, 0);
                    i += 1;
                    modes.pop();
                }
                continue;
            }
            if b == b'\\' && !raw {
                if i + 1 >= n || src[i + 1] == b'\n' {
                    // A backslash before the line break (or the end) escapes nothing: it is a
                    // `BAD_CHARACTER`, and the unterminated string ends with the line.
                    push!(T::Unknown, i, i + 1, 0);
                    i += 1;
                    continue;
                }
                let e = if src[i + 1] == b'u' { (i + 6).min(n) } else { i + 2 };
                push!(T::StrEscape, i, e, 0);
                i = e;
                continue;
            }
            if b == b'\n' && !raw {
                // An unterminated string ends with its line.
                push!(T::CloseQuote, i, i, 0);
                modes.pop();
                continue;
            }
            if b == b'$' {
                let mut d = i;
                while d < n && src[d] == b'$' {
                    d += 1;
                }
                let need = dollars as usize;
                if d - i >= need && d < n {
                    let c = src[d];
                    if c == b'{' {
                        if d - i > need {
                            push!(T::StrPart, i, d - need, 0);
                        }
                        push!(T::LongTemplateStart, d - need, d + 1, 0);
                        i = d + 1;
                        modes.push(Mode::Tpl { depth: 0 });
                        continue;
                    }
                    let first = if c == b'`' { (escaped_ident_end(src, d) > 0) as usize } else { ident_char(src, d, true) };
                    if first > 0 {
                        if d - i > need {
                            push!(T::StrPart, i, d - need, 0);
                        }
                        // As the compiler's lexer: the `$` is a token of its own, and the name
                        // after it an identifier (`this` the keyword).
                        push!(T::ShortTemplate, d - need, d, 0);
                        let (mut kind, mut aux) = (T::Ident, 0u8);
                        let e = if c == b'`' { escaped_ident_end(src, d) } else { ident_rest(src, d + first) };
                        if c != b'`' {
                            let text = &src[d..e];
                            if text == b"this" {
                                kind = T::This;
                            } else if text.len() >= 2 && text.len() <= 11 && text[0].is_ascii_lowercase() {
                                aux = soft_keyword(text) as u8;
                            }
                        }
                        push!(kind, d, e, aux);
                        i = e;
                        continue;
                    }
                }
                push!(T::StrPart, i, d, 0);
                i = d;
                continue;
            }
            let s = i;
            if raw {
                // Each line break of a raw string is a part of its own, as in the compiler's lexer
                // (so a multi-line raw string has an entry per line and per line break).
                // (So is a backslash.)
                if b == b'\n' {
                    i += 1;
                    out.line_starts.push(i as u32);
                } else if b == b'\\' {
                    i += 1;
                } else {
                    while i < n {
                        let c = src[i];
                        if c == b'"' || c == b'$' || c == b'\n' || c == b'\\' {
                            break;
                        }
                        i += 1;
                    }
                }
            } else {
                while i < n {
                    let c = src[i];
                    if c == b'"' || c == b'$' || c == b'\\' || c == b'\n' {
                        break;
                    }
                    i += 1;
                }
            }
            push!(T::StrPart, s, i, 0);
            continue;
        }

        // Whitespace and comments.
        while i < n {
            let b = src[i];
            if b == b' ' || b == b'\t' || b == b'\r' || b == 0x0c {
                i += 1;
            } else if b == b'\n' {
                i += 1;
                nl = NL_BEFORE;
                out.line_starts.push(i as u32);
            } else if b == b'/' && i + 1 < n && src[i + 1] == b'/' {
                let s = i;
                i += 2;
                while i < n && src[i] != b'\n' {
                    i += 1;
                }
                out.comments.push(Comment { start: s as u32, end: i as u32, kind: CommentKind::Line });
            } else if b == b'/' && i + 1 < n && src[i + 1] == b'*' {
                let s = i;
                let kdoc = i + 2 < n && src[i + 2] == b'*' && !(i + 3 < n && src[i + 3] == b'/');
                i += 2;
                let mut depth = 1u32;
                while i < n && depth > 0 {
                    let c = src[i];
                    if c == b'\n' {
                        i += 1;
                        out.line_starts.push(i as u32);
                    } else if c == b'*' && i + 1 < n && src[i + 1] == b'/' {
                        depth -= 1;
                        i += 2;
                    } else if c == b'/' && i + 1 < n && src[i + 1] == b'*' {
                        depth += 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                out.comments.push(Comment {
                    start: s as u32,
                    end: i as u32,
                    kind: if kdoc { CommentKind::KDoc } else { CommentKind::Block },
                });
            } else {
                break;
            }
        }

        if i >= n {
            out.toks.push(Tok { start: n as u32, end: n as u32, kind: T::Eof, aux: nl });
            break;
        }

        let s = i;
        let b = src[i];
        let at = |k: usize| -> u8 { if s + k < n { src[s + k] } else { 0 } };
        match b {
            0x80..=0xff if ident_char(src, i, true) == 0 => {
                // Not a letter (a no-break space, an emoji): the compiler's `BAD_CHARACTER`.
                i += decode(src, i).1;
                push!(T::Unknown, s, i, 0);
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' | 0x80..=0xff => {
                i = ident_rest(src, i + ident_char(src, i, true));
                let text = &src[s..i];
                let mut kind = T::Ident;
                let mut aux = 0u8;
                if text.len() >= 2 && text.len() <= 11 && text[0].is_ascii_lowercase() {
                    kind = hard_keyword(text);
                    if kind == T::Ident {
                        aux = soft_keyword(text) as u8;
                    } else if kind == T::As && i < n && src[i] == b'?' {
                        kind = T::AsSafe;
                        i += 1;
                    }
                }
                push!(kind, s, i, aux);
            }
            b'0'..=b'9' => {
                let (e, kind) = lex_number(src, i);
                i = e;
                push!(kind, s, i, 0);
            }
            b'"' => {
                if at(1) == b'"' && at(2) == b'"' {
                    i += 3;
                    push!(T::OpenQuote, s, i, 1);
                    modes.push(Mode::Str { raw: true, dollars: 1 });
                } else {
                    i += 1;
                    push!(T::OpenQuote, s, i, 0);
                    modes.push(Mode::Str { raw: false, dollars: 1 });
                }
            }
            b'$' => {
                let mut d = i;
                while d < n && src[d] == b'$' {
                    d += 1;
                }
                if d < n && src[d] == b'"' {
                    // A string with an interpolation prefix: `$$"…"`.
                    let dollars = (d - s).min(255) as u8;
                    if d + 2 < n && src[d + 1] == b'"' && src[d + 2] == b'"' {
                        i = d + 3;
                        push!(T::OpenQuote, s, i, 1);
                        modes.push(Mode::Str { raw: true, dollars });
                    } else {
                        i = d + 1;
                        push!(T::OpenQuote, s, i, 0);
                        modes.push(Mode::Str { raw: false, dollars });
                    }
                } else if d == s + 1 && d < n && ident_char(src, d, true) > 0 {
                    // `$name` outside a string: the compiler's `FIELD_IDENTIFIER`, which nothing
                    // in its parser accepts.
                    i = ident_rest(src, d);
                    push!(T::Unknown, s, i, 0);
                } else {
                    // A `$` that starts nothing: a `BAD_CHARACTER`.
                    i = s + 1;
                    push!(T::Unknown, s, i, 0);
                }
            }
            b'\'' => {
                i += 1;
                while i < n {
                    let c = src[i];
                    if c == b'\\' {
                        i += 2;
                    } else if c == b'\'' {
                        i += 1;
                        break;
                    } else if c == b'\n' {
                        break;
                    } else {
                        i += 1;
                    }
                }
                i = i.min(n);
                push!(T::CharLit, s, i, 0);
            }
            b'`' => {
                let e = escaped_ident_end(src, i);
                if e > 0 {
                    i = e;
                    push!(T::Ident, s, i, 0);
                } else {
                    // An empty or unclosed one: the backtick is a `BAD_CHARACTER` (marked, for
                    // the parser's `package_name`).
                    i += 1;
                    push!(T::Unknown, s, i, STRAY_BACKTICK);
                }
            }
            b'{' => {
                if let Some(Mode::Tpl { depth }) = modes.last_mut() {
                    *depth += 1;
                }
                i += 1;
                push!(T::LBrace, s, i, 0);
            }
            b'}' => {
                i += 1;
                match modes.last_mut() {
                    Some(Mode::Tpl { depth }) if *depth == 0 => {
                        modes.pop();
                        push!(T::LongTemplateEnd, s, i, 0);
                    }
                    Some(Mode::Tpl { depth }) => {
                        *depth -= 1;
                        push!(T::RBrace, s, i, 0);
                    }
                    _ => push!(T::RBrace, s, i, 0),
                }
            }
            b'(' => {
                i += 1;
                push!(T::LPar, s, i, 0);
            }
            b')' => {
                i += 1;
                push!(T::RPar, s, i, 0);
            }
            b'[' => {
                i += 1;
                push!(T::LBracket, s, i, 0);
            }
            b']' => {
                i += 1;
                push!(T::RBracket, s, i, 0);
            }
            b',' => {
                i += 1;
                push!(T::Comma, s, i, 0);
            }
            b';' => {
                if at(1) == b';' {
                    // The compiler's lexer has a token for `;;`, which no rule of its parser
                    // accepts as a separator.
                    i += 2;
                    push!(T::DoubleSemi, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Semi, s, i, 0);
                }
            }
            b'@' => {
                i += 1;
                push!(T::At, s, i, 0);
            }
            b'#' => {
                i += 1;
                push!(T::Hash, s, i, 0);
            }
            b'.' => {
                if at(1) == b'.' {
                    if at(2) == b'<' {
                        i += 3;
                        push!(T::RangeUntil, s, i, 0);
                    } else {
                        i += 2;
                        push!(T::Range, s, i, 0);
                    }
                } else if at(1).is_ascii_digit() {
                    let (e, _) = lex_number(src, i + 1);
                    i = e;
                    push!(T::FloatLit, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Dot, s, i, 0);
                }
            }
            b':' => {
                if at(1) == b':' {
                    i += 2;
                    push!(T::ColonColon, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Colon, s, i, 0);
                }
            }
            b'?' => {
                if at(1) == b'.' {
                    i += 2;
                    push!(T::SafeAccess, s, i, 0);
                } else if at(1) == b':' && at(2) != b':' {
                    // (`?::` is a `?` and a `::`: `Type?::member`.)
                    i += 2;
                    push!(T::Elvis, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Quest, s, i, 0);
                }
            }
            b'!' => {
                if at(1) == b'=' {
                    if at(2) == b'=' {
                        i += 3;
                        push!(T::ExclEqEq, s, i, 0);
                    } else {
                        i += 2;
                        push!(T::ExclEq, s, i, 0);
                    }
                } else if at(1) == b'!' {
                    i += 2;
                    push!(T::ExclExcl, s, i, 0);
                } else if at(1) == b'i' && (at(2) == b's' || at(2) == b'n') && !(at(3).is_ascii_alphanumeric() || at(3) == b'_' || (at(3) >= 0x80 && ident_char(src, s + 3, false) > 0)) {
                    i += 3;
                    push!(if at(2) == b's' { T::NotIs } else { T::NotIn }, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Excl, s, i, 0);
                }
            }
            b'=' => {
                if at(1) == b'=' {
                    if at(2) == b'=' {
                        i += 3;
                        push!(T::EqEqEq, s, i, 0);
                    } else {
                        i += 2;
                        push!(T::EqEq, s, i, 0);
                    }
                } else if at(1) == b'>' {
                    i += 2;
                    push!(T::DoubleArrow, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Eq, s, i, 0);
                }
            }
            b'<' => {
                if at(1) == b'=' {
                    i += 2;
                    push!(T::LtEq, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Lt, s, i, 0);
                }
            }
            b'>' => {
                if at(1) == b'=' {
                    i += 2;
                    push!(T::GtEq, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Gt, s, i, 0);
                }
            }
            b'+' => {
                if at(1) == b'+' {
                    i += 2;
                    push!(T::PlusPlus, s, i, 0);
                } else if at(1) == b'=' {
                    i += 2;
                    push!(T::PlusEq, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Plus, s, i, 0);
                }
            }
            b'-' => {
                if at(1) == b'-' {
                    i += 2;
                    push!(T::MinusMinus, s, i, 0);
                } else if at(1) == b'=' {
                    i += 2;
                    push!(T::MinusEq, s, i, 0);
                } else if at(1) == b'>' {
                    i += 2;
                    push!(T::Arrow, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Minus, s, i, 0);
                }
            }
            b'*' => {
                if at(1) == b'=' {
                    i += 2;
                    push!(T::MulEq, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Mul, s, i, 0);
                }
            }
            b'/' => {
                if at(1) == b'=' {
                    i += 2;
                    push!(T::DivEq, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Div, s, i, 0);
                }
            }
            b'%' => {
                if at(1) == b'=' {
                    i += 2;
                    push!(T::PercEq, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Perc, s, i, 0);
                }
            }
            b'&' => {
                if at(1) == b'&' {
                    i += 2;
                    push!(T::AndAnd, s, i, 0);
                } else {
                    i += 1;
                    push!(T::And, s, i, 0);
                }
            }
            b'|' => {
                if at(1) == b'|' {
                    i += 2;
                    push!(T::OrOr, s, i, 0);
                } else {
                    i += 1;
                    push!(T::Unknown, s, i, 0);
                }
            }
            _ => {
                i += 1;
                push!(T::Unknown, s, i, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The compiler's lexer: `#!` at the very start is a `SHEBANG_COMMENT`; a backslash before
    /// a line break in a one-line string is a `BAD_CHARACTER` and the string ends with the line.
    #[test]
    fn shebang_and_backslash_newline() {
        let mut out = Lexed::default();
        lex(b"#!/usr/bin/env kotlin\nval s = \"x\\\nval t = 1\n", &mut out);
        assert_eq!(out.comments.len(), 1);
        assert_eq!((out.comments[0].start, out.comments[0].end, out.comments[0].kind), (0, 21, CommentKind::Shebang));
        let kinds: Vec<T> = out.toks.iter().map(|t| t.kind).collect();
        assert_eq!(&kinds[..8], &[T::Val, T::Ident, T::Eq, T::OpenQuote, T::StrPart, T::Unknown, T::CloseQuote, T::Val]);
    }
}
