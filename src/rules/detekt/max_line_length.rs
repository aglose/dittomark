//! detekt `MaxLineLength` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/MaxLineLength.kt
//! Default options: {"maxLineLength": 120, "excludePackageStatements": true, "excludeImportStatements": true, "excludeCommentStatements": false, "excludeRawStrings": true}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MaxLineLength",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max_line_length: i64,
    exclude_package_statements: bool,
    exclude_import_statements: bool,
    exclude_comment_statements: bool,
    exclude_raw_strings: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule {
            max_line_length: 120,
            exclude_package_statements: true,
            exclude_import_statements: true,
            exclude_comment_statements: false,
            exclude_raw_strings: true,
        };
        r.configure(&RuleConfig::empty());
        r
    }
}

const MSG: &str = "Line detected, which is longer than the defined maximum line length in the code style.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max_line_length = cfg.int("maxLineLength", 120);
        self.exclude_package_statements = cfg.bool("excludePackageStatements", true);
        self.exclude_import_statements = cfg.bool("excludeImportStatements", true);
        self.exclude_comment_statements = cfg.bool("excludeCommentStatements", false);
        self.exclude_raw_strings = cfg.bool("excludeRawStrings", true);
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        let src = f.src;
        let starts = &f.lexed.line_starts;
        for (i, &ls) in starts.iter().enumerate() {
            // The line without its `\n` (the engine has made every line end one).
            let le = if i + 1 < starts.len() { starts[i + 1] - 1 } else { src.len() as u32 };
            // A line of at most `max` bytes has at most `max` characters: nearly every line
            // ends here.
            if (le - ls) as i64 <= self.max_line_length {
                continue;
            }
            // The compiler's text has no byte-order mark.
            let ls = if ls == 0 && src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { ls };
            let bytes = &src[ls as usize..le as usize];
            if utf16_len(bytes) as i64 <= self.max_line_length {
                continue;
            }
            if self.is_ignored_statement(bytes) {
                continue;
            }
            let lossy;
            let line = match std::str::from_utf8(bytes) {
                Ok(s) => s,
                Err(_) => {
                    lossy = String::from_utf8_lossy(bytes).into_owned();
                    &lossy
                }
            };
            let trimmed = line.trim_end_matches(kotlin_is_whitespace);
            if last_argument_matches_kotlin_reference_url_syntax(trimmed)
                || last_argument_matches_markdown_url_syntax(trimmed)
                || last_argument_matches_url(trimmed)
            {
                continue;
            }
            if self.exclude_raw_strings && contains_ignored_raw_string(f, ls, le) {
                continue;
            }
            // Reported at the start of the line, about the first element on it that is more
            // than whitespace and quotes (which is where `@Suppress` is looked for).
            let (node, leaf) = first_meaningful_element(f, ls, le);
            out.at(node, ls, MSG);
            if leaf != crate::rules::NO_SIG {
                out.sig_span(leaf.0, leaf.1);
            }
        }
    }
}

impl Rule {
    /// The package, import and comment exclusions: they look at how the line starts, not at
    /// what the line is part of.
    fn is_ignored_statement(&self, line: &[u8]) -> bool {
        if !self.exclude_package_statements && !self.exclude_import_statements && !self.exclude_comment_statements {
            return false;
        }
        let t = trim_start_kotlin(line);
        (self.exclude_package_statements && t.starts_with(b"package "))
            || (self.exclude_import_statements && t.starts_with(b"import "))
            || (self.exclude_comment_statements && (t.starts_with(b"//") || t.starts_with(b"/*") || t.starts_with(b"*")))
    }
}

/// `String.length`: UTF-16 code units.
fn utf16_len(bytes: &[u8]) -> usize {
    let mut n = 0;
    for &b in bytes {
        // Every byte that starts a character counts one; one that starts a four-byte character
        // (a surrogate pair) counts two.
        n += ((b & 0xC0) != 0x80) as usize + (b >= 0xF0) as usize;
    }
    n
}

/// Kotlin's `Char.isWhitespace()`, which `trimStart` and `trimEnd` use.
fn kotlin_is_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t'..='\r' | '\u{1C}'..='\u{20}' | '\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}'
    )
}

fn trim_start_kotlin(line: &[u8]) -> &[u8] {
    let mut i = 0;
    while i < line.len() {
        let b = line[i];
        if b < 0x80 {
            if !kotlin_is_whitespace(b as char) {
                break;
            }
            i += 1;
        } else {
            match decode_utf8(&line[i..]) {
                Some((c, len)) if kotlin_is_whitespace(c) => i += len,
                _ => break,
            }
        }
    }
    &line[i..]
}

fn decode_utf8(b: &[u8]) -> Option<(char, usize)> {
    let len = match b.first()? {
        0x00..=0x7F => 1,
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => return None,
    };
    let s = std::str::from_utf8(b.get(..len)?).ok()?;
    Some((s.chars().next()?, len))
}

/// Java's `\s`.
fn java_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}

// --- The three URL exemptions. Each is given the line with its trailing whitespace trimmed. ---

/// `\[[\w|\.]*\][.,]?$`: the line ends with `[words.and.dots]`, perhaps followed by `.` or `,`.
/// It is meant for KDoc references, but an index expression at the end of a line of code
/// (`… = values[index]`) fits it as well and exempts the line.
fn last_argument_matches_kotlin_reference_url_syntax(t: &str) -> bool {
    let b = before_final_terminator(t.as_bytes());
    let mut e = b.len();
    if e > 0 && matches!(b[e - 1], b'.' | b',') && e > 1 && b[e - 2] == b']' {
        e -= 1;
    }
    if e == 0 || b[e - 1] != b']' {
        return false;
    }
    let mut i = e - 1;
    while i > 0 && (b[i - 1].is_ascii_alphanumeric() || matches!(b[i - 1], b'_' | b'|' | b'.')) {
        i -= 1;
    }
    i > 0 && b[i - 1] == b'['
}

/// detekt's markdown link pattern, found anywhere but anchored at the end of the line:
///
/// `\[.+\]\(URL(?:\s+TITLE)?\s*\)[.,]?$`, where `URL` is one or more characters that are not
/// whitespace and `TITLE` is a quoted string (`"…"` or `'…'`, with backslash escapes) or a
/// parenthesized one.
fn last_argument_matches_markdown_url_syntax(t: &str) -> bool {
    let b = before_final_terminator(t.as_bytes());
    // The closing `)`, perhaps followed by one `.` or `,`.
    let close = match b.last() {
        Some(b')') => b.len() - 1,
        Some(b'.') | Some(b',') if b.len() >= 2 && b[b.len() - 2] == b')' => b.len() - 2,
        _ => return false,
    };
    // `\s*` before it.
    let mut u = close;
    while u > 0 && java_space(b[u - 1]) {
        u -= 1;
    }
    // Without a title: the URL ends at `u`.
    if markdown_link_ends_at(b, u) {
        return true;
    }
    // With a title, which ends at `u`: every place it could start is tried. Before it comes
    // whitespace (at least one), and before that the URL.
    if u < 2 {
        return false;
    }
    let last = b[u - 1];
    for start in (0..u - 1).rev() {
        let ok = match (b[start], last) {
            (b'"', b'"') | (b'\'', b'\'') => is_quoted_title_body(&b[start + 1..u - 1], last),
            (b'(', b')') => is_parenthesized_title_body(&b[start + 1..u - 1]),
            _ => false,
        };
        if !ok {
            continue;
        }
        let mut v = start;
        while v > 0 && java_space(b[v - 1]) {
            v -= 1;
        }
        if v < start && markdown_link_ends_at(b, v) {
            return true;
        }
    }
    false
}

/// `\[.+\]\(URL` ending exactly at `end`: a `](` followed by nothing but non-whitespace up to
/// `end` (at least one character), with a `[` and at least one more character before the `]`.
fn markdown_link_ends_at(b: &[u8], end: usize) -> bool {
    // The run of non-whitespace that ends at `end`.
    let mut r = end;
    while r > 0 && !java_space(b[r - 1]) && terminator_ending_at(b, r) == 0 {
        r -= 1;
    }
    // The `(` is in that run (the `]` may be just before it, but is not whitespace either, so
    // it is in the run too). The latest `](` leaves the most room for the `[.+` before it.
    if end < r + 3 {
        return false;
    }
    let mut at = end - 3;
    loop {
        if b[at] == b']' && b[at + 1] == b'(' {
            // `[`, then at least one character that is no line terminator, then this `]`.
            return at >= 2 && b[..at - 1].iter().rposition(|&c| c == b'[').map_or(false, |j| !has_terminator(&b[j + 1..at]));
        }
        if at == r {
            return false;
        }
        at -= 1;
    }
}

/// The inside of `(["'])(?:(?!(?:\1|\\)).)*(?:\\.(?:(?!(?:\1|\\)).)*)*\1`: no bare quote of
/// the same kind, and every backslash followed by a character.
fn is_quoted_title_body(body: &[u8], quote: u8) -> bool {
    let mut i = 0;
    while i < body.len() {
        match body[i] {
            b'\\' => {
                if i + 1 >= body.len() {
                    return false;
                }
                i += utf8_len(body[i + 1]);
            }
            c if c == quote => return false,
            _ => {}
        }
        i += 1;
    }
    // (`.` matches no line terminator.)
    !has_terminator(body)
}

/// The inside of `\([^\(\\\n]*(?:\\.[^\)\\\n]*)*\)`: no `(` before the first backslash, no `)`
/// after it, and every backslash followed by a character.
fn is_parenthesized_title_body(body: &[u8]) -> bool {
    let mut i = 0;
    let mut escaped = false;
    while i < body.len() {
        match body[i] {
            b'\\' => {
                // (`\\.`: `.` matches no line terminator.)
                if i + 1 >= body.len() || terminator_ending_at(body, i + 1 + terminator_len(body[i + 1])) != 0 {
                    return false;
                }
                escaped = true;
                i += utf8_len(body[i + 1]);
            }
            b'(' if !escaped => return false,
            b')' if escaped => return false,
            _ => {}
        }
        i += 1;
    }
    true
}

/// The length in bytes of the line terminator, other than `\n` and `\r`, that ends at byte `end`
/// (`\u0085`, `\u2028`, `\u2029`), or 0. java.util.regex's `.` matches none of them, and its `$`
/// also matches before one that ends the input. Kotlin's `trimEnd` leaves a `\u0085` in place.
fn terminator_ending_at(b: &[u8], end: usize) -> usize {
    if end >= 2 && end <= b.len() && b[end - 2] == 0xC2 && b[end - 1] == 0x85 {
        2
    } else if end >= 3 && end <= b.len() && b[end - 3] == 0xE2 && b[end - 2] == 0x80 && matches!(b[end - 1], 0xA8 | 0xA9) {
        3
    } else {
        0
    }
}

/// The byte length of the character that starts with this byte (a `\u0085`, `\u2028` or
/// `\u2029` is checked for by [`terminator_ending_at`]).
fn terminator_len(first: u8) -> usize {
    utf8_len(first) + 1
}

/// Whether there is a line terminator other than `\n` and `\r` in the text.
fn has_terminator(b: &[u8]) -> bool {
    b.windows(2).any(|w| w == [0xC2, 0x85]) || b.windows(3).any(|w| w[0] == 0xE2 && w[1] == 0x80 && matches!(w[2], 0xA8 | 0xA9))
}

/// The text without a line terminator that ends it: where java.util.regex's `$` matches too.
fn before_final_terminator(b: &[u8]) -> &[u8] {
    &b[..b.len() - terminator_ending_at(b, b.len())]
}

/// How many bytes the character starting with this byte takes, less one.
fn utf8_len(first: u8) -> usize {
    match first {
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => 1,
    }
}

/// `URL(lastArgument).toURI()` succeeds, for the last whitespace-separated word of the line.
fn last_argument_matches_url(t: &str) -> bool {
    let last = match t.as_bytes().iter().rposition(|&b| java_space(b)) {
        Some(i) => &t[i + 1..],
        None => t,
    };
    // Every URL has a scheme.
    last.as_bytes().contains(&b':') && url::to_uri_ok(last)
}

// --- Lines inside strings ---------------------------------------------------------------------

/// The index of the token that holds byte `off`, or failing that the last one before it.
fn token_at_or_before(f: &KtFile, off: u32) -> Option<u32> {
    let i = f.toks().partition_point(|t| t.start <= off);
    if i == 0 {
        None
    } else {
        Some(i as u32 - 1)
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

/// Where a node ends in the compiler's tree: a declaration's `TrailingCommentsBinder` takes the
/// plain comments after it on its last line, and every node that ends with the same token holds
/// them as well. (Such a block comment may run on to further lines.)
fn psi_end(f: &KtFile, n: u32) -> u32 {
    let tree = f.tree;
    let e = f.span(n).1;
    let t = tree.tok_end[n as usize];
    if t == tree.tok_start[n as usize] {
        return e;
    }
    match trailing_binder_at(f, t - 1) {
        Some(d) if d >= n && d < tree.end[n as usize] => {
            let limit = f.toks().get(t as usize).map_or(f.src.len() as u32, |t| t.start);
            trailing_end(f, e, limit)
        }
        _ => e,
    }
}

/// Whether the whole of a node is on the line `ls..le`.
fn in_line(f: &KtFile, n: u32, ls: u32, le: u32) -> bool {
    let (s, e) = f.span(n);
    s >= ls && e > s && psi_end(f, n) <= le && psi_start(f, n) >= ls
}

/// The outermost ancestor of `n` (or `n` itself) that is wholly on the line; `n` must be.
fn climb(f: &KtFile, mut n: u32, ls: u32, le: u32) -> u32 {
    while let Some(p) = f.tree.parent_of(n) {
        if !in_line(f, p, ls, le) {
            break;
        }
        n = p;
    }
    n
}

/// detekt's `containsIgnoredRawString`, which is about any string, raw or not.
///
/// detekt cuts the line into the largest syntax elements that lie wholly on it, takes the last
/// of them, and lets the line be if that element is a string template or is inside one. So a
/// line is exempt when it ends inside a string that began on an earlier line, or that goes on
/// to a later one, or is one of several lines of an expression inside `${…}`; also when its
/// last element is a string whose parent is not wholly on the line (the long literal on its own
/// line after `=` or as an operand; an initializer whose property starts on an earlier line,
/// at its annotations or at its doc comment). A line that holds a whole statement with a long
/// string in it is not exempt.
fn contains_ignored_raw_string(f: &KtFile, ls: u32, le: u32) -> bool {
    let tree = f.tree;
    let toks = f.toks();
    let comments = &f.lexed.comments;

    // `p`: a byte of the last leaf that lies wholly on the line (tokens, comments and runs of
    // whitespace are the leaves; a string's text is one leaf per line), or of the leaf at the
    // start of the line when none does.
    let ti = toks.partition_point(|t| t.start < le);
    let tok = if ti > 0 && toks[ti - 1].kind != T::Eof { Some(toks[ti - 1]) } else { None };
    let ci = comments.partition_point(|c| c.start < le);
    let com = if ci > 0 { Some(comments[ci - 1]) } else { None };
    // The later of the two; whether it is the comment.
    let (x_start, x_end, comment_kind) = match (tok, com) {
        (Some(t), Some(c)) if c.start > t.start => (c.start, c.end, Some(c.kind)),
        (Some(t), _) => (t.start, t.end, None),
        (None, Some(c)) => (c.start, c.end, Some(c.kind)),
        (None, None) => return false,
    };
    let p = if x_end <= ls {
        // Nothing but whitespace on the line.
        ls
    } else if x_end > le {
        // It goes on to the next line. A string's text and a doc comment have a leaf for each
        // line; a block comment is one leaf, so the last whole leaf is whatever precedes it.
        match comment_kind {
            Some(CommentKind::Block) if x_start > ls => x_start - 1,
            _ => x_start.max(ls),
        }
    } else if x_end < le && le as usize == f.src.len() {
        // Trailing whitespace on a last line without a line break is a leaf of its own.
        x_end
    } else {
        // (When it began on an earlier line, no leaf is wholly on this one.)
        x_start.max(ls)
    };

    // The outermost string template that holds `p`.
    let Some(t) = token_at_or_before(f, p) else { return false };
    let mut n = innermost(f, t);
    let mut outermost = None;
    loop {
        if tree.k(n) == K::StringTemplate {
            let (s, e) = f.span(n);
            if s <= p && p < e {
                outermost = Some(n);
            }
        }
        match tree.parent_of(n) {
            Some(parent) => n = parent,
            None => break,
        }
    }
    if let Some(string) = outermost {
        // The last element is the string or something in it unless something around the
        // string is wholly on the line as well.
        let Some(parent) = tree.parent_of(string) else { return true };
        // (A script's statement is wrapped in a `KtScriptInitializer`, which spans what the
        // statement spans.)
        if !in_line(f, parent, ls, le) {
            return true;
        }
    }

    // detekt sorts the elements by `textOffset` and adds the leaf at the start of the line to
    // them, last. The sort is stable: when one element is all there is on the line and it
    // starts in the first column, that leaf has the same offset, comes after it, and is the
    // one tested. So a line that begins, unindented, with a string's opening quote and holds
    // one expression is exempt, though the same line indented is not.
    let first = toks.partition_point(|t| t.start < ls);
    if first < toks.len() && toks[first].start == ls && toks[first].kind == T::OpenQuote {
        let string = innermost(f, first as u32);
        if tree.k(string) == K::StringTemplate && in_line(f, string, ls, le) {
            let element = climb(f, string, ls, le);
            if f.span(element).1 > p {
                return true;
            }
        }
    }
    false
}

// --- Which element the finding is about ---------------------------------------------------------

/// `[\s"]*`: what detekt calls a meaningless element.
fn blank_or_quotes(text: &[u8]) -> bool {
    text.iter().all(|&b| java_space(b) || b == b'"')
}

/// The node a comment belongs to in the compiler's tree: the declaration it is bound to, or
/// else whatever it is inside.
fn comment_owner(f: &KtFile, start: u32, end: u32) -> u32 {
    let tree = f.tree;
    let toks = f.toks();
    let next = toks.partition_point(|t| t.start < end) as u32;
    // A plain comment after a declaration on its last line is part of it.
    if next > 0 {
        let prev = next - 1;
        if let Some(d) = trailing_binder_at(f, prev) {
            let limit = toks.get(next as usize).map_or(f.src.len() as u32, |t| t.start);
            if end <= trailing_end(f, toks[prev as usize].end, limit) {
                return d;
            }
        }
    }
    // The innermost node that has both the token before the comment and the one after it.
    let mut enclosing = 0;
    if next > 0 && (next as usize) < toks.len() && toks[next as usize].kind != T::Eof {
        let mut n = innermost(f, next - 1);
        while tree.tok_end[n as usize] <= next {
            match tree.parent_of(n) {
                Some(p) => n = p,
                None => break,
            }
        }
        enclosing = n;
    }
    // A declaration that starts right after the comment and takes it in.
    if (next as usize) < toks.len() && toks[next as usize].kind != T::Eof {
        let mut n = innermost(f, next);
        while n != enclosing && tree.tok_start[n as usize] == next {
            if psi_start(f, n) <= start {
                return n;
            }
            match tree.parent_of(n) {
                Some(p) => n = p,
                None => break,
            }
        }
    }
    enclosing
}

/// detekt's `findFirstMeaningfulKtElementInParents`: the first of the line's elements (the
/// largest syntax elements wholly on it, in order) whose text is more than whitespace and
/// quotes; then the leaf at the start of the line; then the file. Returned as the node whose
/// annotations, and whose ancestors', can suppress the finding.
///
/// The second value is the leaf's bytes when the element is one (a comment, a keyword, a modifier),
/// whose text is the entity's signature in a detekt baseline.
fn first_meaningful_element(f: &KtFile, ls: u32, le: u32) -> (u32, (u32, u32)) {
    use crate::rules::NO_SIG;
    let toks = f.toks();
    let comments = &f.lexed.comments;
    let mut pos = ls;
    while pos < le {
        let ti = toks.partition_point(|t| t.end <= pos);
        let ci = comments.partition_point(|c| c.end <= pos);
        let tok = toks.get(ti).filter(|t| t.kind != T::Eof && t.start < le);
        let com = comments.get(ci).filter(|c| c.start < le);
        match (tok, com) {
            (tok, Some(c)) if tok.map_or(true, |t| c.start < t.start) => {
                // A doc comment has leaves of its own on each of its lines; any other comment
                // is one leaf, and counts only if it is wholly on the line unless it continues
                // past the line's end with nothing meaningful before it.
                if c.kind == CommentKind::KDoc || (c.start >= ls && c.end <= le) {
                    if let Some(t) = tok {
                        if c.start >= ls && t.start >= ls && t.end <= le {
                            let n = innermost(f, ti as u32);
                            if in_line(f, n, ls, le) {
                                let element = climb(f, n, ls, le);
                                if psi_start(f, element) == c.start && !blank_or_quotes(&f.src[psi_start(f, element) as usize..psi_end(f, element) as usize]) {
                                    return (element, NO_SIG);
                                }
                            }
                        }
                    }
                    let leaf = if c.start >= ls && c.end <= le {
                        (c.start, c.end)
                    } else if c.start >= ls {
                        // The line `/**` is on: that leaf comes first.
                        (c.start, c.start + 3)
                    } else {
                        // A later line of the doc comment: its section if that is all there is
                        // (and then the whole section is the element), else its first leaf.
                        let first = (ls..le).find(|&i| !java_space(f.src[i as usize])).unwrap_or(ls);
                        match crate::signature::kdoc_default_section(f.src, c.start, c.end) {
                            Some((s, e)) if s >= ls && e <= le => (s, e),
                            _ if f.src[first as usize..le as usize].starts_with(b"*/") => (first, first + 2),
                            _ if f.src[first as usize] == b'*' => (first, first + 1),
                            _ => NO_SIG,
                        }
                    };
                    return (comment_owner(f, c.start, c.end), leaf);
                }
                if c.end > le {
                    break;
                }
                pos = c.end;
            }
            (Some(t), _) => {
                let n = innermost(f, ti as u32);
                if t.start >= ls && t.end <= le && in_line(f, n, ls, le) {
                    let element = climb(f, n, ls, le);
                    let e = psi_end(f, element);
                    if !blank_or_quotes(&f.src[psi_start(f, element) as usize..e as usize]) {
                        return (element, NO_SIG);
                    }
                    pos = e;
                } else {
                    // The token alone, or the part of a string's text that is on this line.
                    let (s, e) = (t.start.max(pos), t.end.min(le));
                    if !blank_or_quotes(&f.src[s as usize..e as usize]) {
                        let leaf = if matches!(t.kind, T::OpenQuote | T::CloseQuote) { NO_SIG } else { (t.start, t.end) };
                        return (n, leaf);
                    }
                    pos = e;
                }
            }
            _ => break,
        }
    }
    // The leaf at the start of the line: a comment that began on an earlier line.
    let ci = comments.partition_point(|c| c.end <= ls);
    if let Some(c) = comments.get(ci) {
        if c.start <= ls {
            let first = (ls..le).find(|&i| !java_space(f.src[i as usize])).unwrap_or(ls);
            let leaf = if c.kind == CommentKind::Block { (c.start, c.end) } else { (first, le) };
            return (comment_owner(f, c.start, c.end), leaf);
        }
    }
    (0, NO_SIG)
}

// --- java.net.URL and java.net.URI ---------------------------------------------------------------

/// What `java.net.URL(String)` followed by `toURI()` accepts (JDK 21), which is what detekt asks
/// of the last word of a long line: the URL constructor's own lenient parsing with the checks of
/// its built-in protocol handlers, then `java.net.URI`'s RFC 2396 parser on the URL's external
/// form.
mod url {
    /// `URL(spec).toURI()` does not throw.
    pub fn to_uri_ok(spec: &str) -> bool {
        match external_form(spec.as_bytes()) {
            Some(form) => Uri { s: &form, ipv6_bytes: 0 }.parse().is_ok(),
            None => false,
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Handler {
        /// `file`, `ftp`, `http`, `https`, `jmod`, `jrt`: `URLStreamHandler.parseURL`.
        Generic,
        Mailto,
        Jar,
    }

    /// The JDK's built-in protocol handlers. Any other scheme is a `MalformedURLException`.
    fn handler(protocol: &[u8]) -> Option<(&'static str, Handler)> {
        const KNOWN: &[(&str, Handler)] = &[
            ("file", Handler::Generic),
            ("ftp", Handler::Generic),
            ("http", Handler::Generic),
            ("https", Handler::Generic),
            ("jmod", Handler::Generic),
            ("jrt", Handler::Generic),
            ("mailto", Handler::Mailto),
            ("jar", Handler::Jar),
        ];
        KNOWN.iter().find(|(name, _)| protocol.eq_ignore_ascii_case(name.as_bytes())).copied()
    }

    /// `new URL(spec).toString()`, or `None` where the constructor throws.
    fn external_form(spec: &[u8]) -> Option<Vec<u8>> {
        let mut limit = spec.len();
        while limit > 0 && spec[limit - 1] <= b' ' {
            limit -= 1;
        }
        let mut start = 0;
        while start < limit && spec[start] <= b' ' {
            start += 1;
        }
        if spec.len() >= start + 4 && spec[start..start + 4].eq_ignore_ascii_case(b"url:") {
            start += 4;
        }
        if spec.get(start) == Some(&b'#') {
            return None;
        }
        // The protocol: what is before the first `:`, if no `/` comes first.
        let mut found = None;
        let mut i = start;
        while i < limit && spec[i] != b'/' {
            if spec[i] == b':' {
                found = Some(handler(&spec[start..i])?);
                start = i + 1;
                break;
            }
            i += 1;
        }
        let (protocol, handler) = found?;
        let mut reference = None;
        if let Some(hash) = spec[start..].iter().position(|&c| c == b'#') {
            let hash = start + hash;
            reference = Some(&spec[(hash + 1).min(limit)..limit]);
            limit = limit.min(hash);
        }
        let mut form = Vec::with_capacity(spec.len() + 8);
        form.extend_from_slice(protocol.as_bytes());
        form.push(b':');
        match handler {
            Handler::Mailto => {
                // "No email address" if there is nothing, or nothing but whitespace.
                let file = &spec[start..limit];
                if std::str::from_utf8(file).map_or(false, |s| s.chars().all(java_is_whitespace)) {
                    return None;
                }
                // The handler drops the fragment.
                form.extend_from_slice(file);
            }
            Handler::Jar => {
                // The jar handler looks for the fragment itself, to the end of the string.
                let reference = spec[limit..].iter().position(|&c| c == b'#').map(|h| &spec[limit + h + 1..]);
                // "jar:" must be the very beginning (not after "url:"), and may not nest.
                if !(spec.len() >= 4 && spec[..4].eq_ignore_ascii_case(b"jar:")) {
                    return None;
                }
                let inner = &spec[start..limit];
                if inner.len() >= 4 && inner[..4].eq_ignore_ascii_case(b"jar:") {
                    return None;
                }
                // The last `!/`; what is before it must itself be a URL.
                let mut bang = None;
                let mut j = inner.len();
                while j > 0 {
                    j -= 1;
                    if inner[j] == b'!' && inner.get(j + 1) == Some(&b'/') {
                        bang = Some(j);
                        break;
                    }
                }
                external_form(&inner[..bang?])?;
                form.extend_from_slice(inner);
                if let Some(r) = reference {
                    form.push(b'#');
                    form.extend_from_slice(r);
                }
            }
            Handler::Generic => {
                let mut query = None;
                if start < limit {
                    if let Some(q) = spec.iter().position(|&c| c == b'?') {
                        if q < limit {
                            query = Some(&spec[q + 1..limit]);
                            limit = q;
                        }
                    }
                }
                let mut authority = None;
                let is_unc = start + 4 <= limit && &spec[start..start + 4] == b"////";
                if !is_unc && start + 2 <= limit && &spec[start..start + 2] == b"//" {
                    start += 2;
                    let end = spec[start..limit].iter().position(|&c| c == b'/').map_or(limit, |x| start + x);
                    let auth = &spec[start..end];
                    authority = Some(auth);
                    let mut user_info = None;
                    let mut host = Some(auth);
                    if let Some(at) = auth.iter().position(|&c| c == b'@') {
                        if auth.iter().rposition(|&c| c == b'@') != Some(at) {
                            // More than one `@`: not server-based.
                            host = None;
                        } else {
                            user_info = Some(&auth[..at]);
                            host = Some(&auth[at + 1..]);
                        }
                    }
                    let mut port = -1;
                    let host = match host {
                        Some(h) if h.first() == Some(&b'[') => {
                            // An IPv6 literal, then perhaps `:port`.
                            let close = h.iter().position(|&c| c == b']').filter(|&c| c > 2)?;
                            if !is_ipv6_literal(&h[1..close]) {
                                return None;
                            }
                            if h.len() > close + 1 {
                                if h[close + 1] != b':' {
                                    return None;
                                }
                                if h.len() > close + 2 {
                                    port = parse_int(&h[close + 2..])?;
                                }
                            }
                            &h[..=close]
                        }
                        Some(h) => match h.iter().position(|&c| c == b':') {
                            Some(colon) => {
                                if h.len() > colon + 1 {
                                    port = parse_int(&h[colon + 1..])?;
                                }
                                &h[..colon]
                            }
                            None => h,
                        },
                        None => &[],
                    };
                    if port < -1 {
                        return None;
                    }
                    start = end;
                    // `setURL`'s checks, for the built-in handlers.
                    if !check_host(host) {
                        return None;
                    }
                    // user-info: no control characters, `#/?@[\]`.
                    if user_info.map_or(false, |u| u.iter().any(|&c| c < 32 || c == 127 || b"#/?@[\\]".contains(&c))) {
                        return None;
                    }
                    // authority: no control characters, `#/?\`.
                    if auth.iter().any(|&c| c < 32 || c == 127 || b"#/?\\".contains(&c)) {
                        return None;
                    }
                }
                if let Some(auth) = authority {
                    if !auth.is_empty() {
                        form.extend_from_slice(b"//");
                        form.extend_from_slice(auth);
                    }
                }
                if start < limit {
                    form.extend_from_slice(&spec[start..limit]);
                }
                if let Some(q) = query {
                    form.push(b'?');
                    form.extend_from_slice(q);
                }
                if let Some(r) = reference {
                    form.push(b'#');
                    form.extend_from_slice(r);
                }
            }
        }
        Some(form)
    }

    /// `Character.isWhitespace`.
    fn java_is_whitespace(c: char) -> bool {
        matches!(
            c,
            '\t'..='\r' | '\u{1C}'..='\u{20}' | '\u{1680}' | '\u{2000}'..='\u{2006}' | '\u{2008}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{205F}' | '\u{3000}'
        )
    }

    /// `Integer.parseInt(s, 10)`: an optional sign and digits, within an `int`.
    fn parse_int(s: &[u8]) -> Option<i64> {
        let (negative, digits) = match s.first()? {
            b'-' => (true, &s[1..]),
            b'+' => (false, &s[1..]),
            _ => (false, s),
        };
        if digits.is_empty() {
            return None;
        }
        let mut v: i64 = 0;
        for &d in digits {
            if !d.is_ascii_digit() {
                return None;
            }
            v = v * 10 + (d - b'0') as i64;
            if v > i32::MAX as i64 + 1 {
                return None;
            }
        }
        let v = if negative { -v } else { v };
        if v > i32::MAX as i64 {
            return None;
        }
        Some(v)
    }

    /// `IPAddressUtil.checkHost`: an IPv6 literal in brackets, or a name without the characters
    /// a host may not have.
    fn check_host(host: &[u8]) -> bool {
        if host.first() == Some(&b'[') && host.last() == Some(&b']') && host.len() >= 2 {
            let inner = &host[1..host.len() - 1];
            if !is_ipv6_literal(inner) {
                return false;
            }
            if let Some(pc) = inner.iter().position(|&c| c == b'%') {
                return !inner[pc..].iter().any(|&c| c < 32 || c == 127 || b"[]/\\#?".contains(&c));
            }
            return true;
        }
        if host.iter().any(|&c| c <= 32 || c == 127 || b"\"#/:<>?@[\\]^`{|}".contains(&c)) {
            return false;
        }
        // And a handful of characters that look like delimiters.
        const OTHERS: [u32; 17] = [8263, 8264, 8265, 8448, 8449, 8453, 8454, 10868, 65109, 65110, 65119, 65131, 65283, 65295, 65306, 65311, 65312];
        match std::str::from_utf8(host) {
            Ok(s) => !s.chars().any(|c| OTHERS.contains(&(c as u32))),
            Err(_) => true,
        }
    }

    /// `IPAddressUtil.textToNumericFormatV4(src) != null`.
    fn is_ipv4_literal(src: &[u8]) -> bool {
        if src.is_empty() || src.len() > 15 {
            return false;
        }
        let mut value: u64 = 0;
        let mut octets = 0;
        let mut new_octet = true;
        for &c in src {
            if c == b'.' {
                if new_octet || value > 0xff || octets == 3 {
                    return false;
                }
                octets += 1;
                value = 0;
                new_octet = true;
            } else {
                if !c.is_ascii_digit() {
                    return false;
                }
                value = value * 10 + (c - b'0') as u64;
                new_octet = false;
            }
        }
        !new_octet && value < (1u64 << ((4 - octets) * 8))
    }

    /// `IPAddressUtil.isIPv6LiteralAddress`: `textToNumericFormatV6(src) != null`.
    fn is_ipv6_literal(src: &[u8]) -> bool {
        if src.len() < 2 {
            return false;
        }
        let mut len = src.len();
        if let Some(pc) = src.iter().position(|&c| c == b'%') {
            if pc == len - 1 {
                return false;
            }
            len = pc;
        }
        let mut colonp: Option<usize> = None;
        let mut i = 0;
        // Bytes of the address written so far.
        let mut j = 0usize;
        if src[0] == b':' {
            i = 1;
            if src[1] != b':' {
                return false;
            }
        }
        let mut curtok = i;
        let mut saw_xdigit = false;
        let mut val: u32 = 0;
        while i < len {
            let ch = src[i];
            i += 1;
            if let Some(d) = (ch as char).to_digit(16) {
                val = (val << 4) | d;
                if val > 0xffff {
                    return false;
                }
                saw_xdigit = true;
                continue;
            }
            if ch == b':' {
                curtok = i;
                if !saw_xdigit {
                    if colonp.is_some() {
                        return false;
                    }
                    colonp = Some(j);
                    continue;
                } else if i == len {
                    return false;
                }
                if j + 2 > 16 {
                    return false;
                }
                j += 2;
                saw_xdigit = false;
                val = 0;
                continue;
            }
            if ch == b'.' && j + 4 <= 16 {
                let ia4 = &src[curtok..len];
                if ia4.iter().filter(|&&c| c == b'.').count() != 3 || !is_ipv4_literal(ia4) {
                    return false;
                }
                j += 4;
                saw_xdigit = false;
                break;
            }
            return false;
        }
        if saw_xdigit {
            if j + 2 > 16 {
                return false;
            }
            j += 2;
        }
        if colonp.is_some() {
            if j == 16 {
                return false;
            }
            j = 16;
        }
        j == 16
    }

    // Character classes of RFC 2396, as `java.net.URI` has them.
    fn mark(c: u8) -> bool {
        b"-_.!~*'()".contains(&c)
    }
    fn unreserved(c: u8) -> bool {
        c.is_ascii_alphanumeric() || mark(c)
    }
    fn uric(c: u8) -> bool {
        unreserved(c) || b";/?:@&=+$,[]".contains(&c)
    }
    fn path(c: u8) -> bool {
        unreserved(c) || b":@&=+$,;/".contains(&c)
    }
    fn user_info(c: u8) -> bool {
        unreserved(c) || b";:&=+$,".contains(&c)
    }
    fn reg_name(c: u8) -> bool {
        unreserved(c) || b"$,;:@&=+".contains(&c)
    }
    fn server(c: u8) -> bool {
        user_info(c) || b".:@[]".contains(&c)
    }
    fn server_percent(c: u8) -> bool {
        server(c) || c == b'%'
    }
    fn scheme(c: u8) -> bool {
        c.is_ascii_alphanumeric() || b"+-.".contains(&c)
    }
    fn digit(c: u8) -> bool {
        c.is_ascii_digit()
    }
    fn digit_or_dot(c: u8) -> bool {
        c.is_ascii_digit() || c == b'.'
    }
    fn alphanum(c: u8) -> bool {
        c.is_ascii_alphanumeric()
    }
    fn alphanum_or_dash(c: u8) -> bool {
        c.is_ascii_alphanumeric() || c == b'-'
    }
    fn hex(c: u8) -> bool {
        c.is_ascii_hexdigit()
    }
    fn scope_id(c: u8) -> bool {
        c.is_ascii_alphanumeric() || c == b'_' || c == b'.'
    }

    /// `java.net.URI`'s parser (`new URI(String)`), which only has to say yes or no here. A
    /// `URISyntaxException` is `Err(())`.
    struct Uri<'a> {
        s: &'a [u8],
        ipv6_bytes: u32,
    }

    type Parsed<T> = Result<T, ()>;

    impl Uri<'_> {
        fn at(&self, p: usize, n: usize, c: u8) -> bool {
            p < n && self.s[p] == c
        }

        /// The first of `stop` from `start`, or `n`.
        fn find(&self, start: usize, n: usize, stop: &[u8]) -> usize {
            (start..n).find(|&p| stop.contains(&self.s[p])).unwrap_or(n)
        }

        /// How far the characters of a class go. With `escapes`, `%hh` and visible non-ASCII
        /// characters belong to the class too, and a `%` that is no escape is an error.
        fn scan(&self, start: usize, n: usize, class: fn(u8) -> bool, escapes: bool) -> Parsed<usize> {
            let s = self.s;
            let mut p = start;
            while p < n {
                let c = s[p];
                if c != 0 && c < 0x80 && class(c) {
                    p += 1;
                    continue;
                }
                if escapes {
                    if c == b'%' {
                        if p + 3 <= n && s[p + 1].is_ascii_hexdigit() && s[p + 2].is_ascii_hexdigit() {
                            p += 3;
                            continue;
                        }
                        return Err(());
                    }
                    if c >= 0x80 {
                        if let Some((ch, len)) = super::decode_utf8(&s[p..n]) {
                            // Not `Character.isSpaceChar`, not `Character.isISOControl`.
                            let other = (ch as u32) > 128
                                && !matches!(ch, '\u{80}'..='\u{A0}' | '\u{1680}' | '\u{2000}'..='\u{200A}' | '\u{2028}' | '\u{2029}' | '\u{202F}' | '\u{205F}' | '\u{3000}');
                            if other {
                                p += len;
                                continue;
                            }
                        }
                    }
                }
                break;
            }
            Ok(p)
        }

        fn check(&self, start: usize, end: usize, class: fn(u8) -> bool, escapes: bool) -> Parsed<()> {
            if self.scan(start, end, class, escapes)? < end {
                return Err(());
            }
            Ok(())
        }

        fn parse(&mut self) -> Parsed<()> {
            let n = self.s.len();
            // A scheme: a `:` before any of `/?#`.
            let colon = self.find(0, n, b"/?#:");
            let mut p;
            if self.at(colon, n, b':') {
                if colon == 0 || !self.s[0].is_ascii_alphabetic() {
                    return Err(());
                }
                self.check(1, colon, scheme, false)?;
                p = colon + 1;
                if self.at(p, n, b'/') {
                    p = self.parse_hierarchical(p, n)?;
                } else {
                    // Opaque: a scheme-specific part there must be.
                    let q = self.find(p, n, b"#");
                    if q <= p {
                        return Err(());
                    }
                    self.check(p, q, uric, true)?;
                    p = q;
                }
            } else {
                p = self.parse_hierarchical(0, n)?;
            }
            if self.at(p, n, b'#') {
                self.check(p + 1, n, uric, true)?;
                p = n;
            }
            if p < n {
                return Err(());
            }
            Ok(())
        }

        fn parse_hierarchical(&mut self, start: usize, n: usize) -> Parsed<usize> {
            let mut p = start;
            if self.at(p, n, b'/') && self.at(p + 1, n, b'/') {
                p += 2;
                let q = self.find(p, n, b"/?#");
                if q > p {
                    p = self.parse_authority(p, q)?;
                } else if q >= n {
                    // An empty authority is allowed only before a path, query or fragment.
                    return Err(());
                }
            }
            let mut q = self.find(p, n, b"?#");
            self.check(p, q, path, true)?;
            p = q;
            if self.at(p, n, b'?') {
                p += 1;
                q = self.find(p, n, b"#");
                self.check(p, q, uric, true)?;
                p = q;
            }
            Ok(p)
        }

        fn parse_authority(&mut self, start: usize, n: usize) -> Parsed<usize> {
            let p = start;
            let server_chars = if self.find(p, n, b"]") > p {
                // (Any authority that does not begin with `]`: `%` is allowed as such.)
                self.scan(p, n, server_percent, true)? == n
            } else {
                self.scan(p, n, server, true)? == n
            };
            let reg_chars = self.scan(p, n, reg_name, true)? == n;
            if reg_chars {
                // A registry-based authority at worst.
                return Ok(n);
            }
            if server_chars {
                // It has brackets: it must parse as a server, to the end.
                if self.parse_server(p, n)? == n {
                    return Ok(n);
                }
            }
            Err(())
        }

        fn parse_server(&mut self, start: usize, n: usize) -> Parsed<usize> {
            let mut p = start;
            // user-info: up to an `@` that comes before any of `/?#`.
            let q = self.find(p, n, b"/?#@");
            if self.at(q, n, b'@') {
                self.check(p, q, user_info, true)?;
                p = q + 1;
            }
            if self.at(p, n, b'[') {
                p += 1;
                let q = self.find(p, n, b"/?#]");
                if q > p && self.at(q, n, b']') {
                    let r = self.find(p, q, b"%");
                    if r > p && r < q {
                        self.parse_ipv6_reference(p, r)?;
                        if r + 1 == q {
                            return Err(());
                        }
                        self.check(r + 1, q, scope_id, false)?;
                    } else {
                        self.parse_ipv6_reference(p, q)?;
                    }
                    p = q + 1;
                } else {
                    return Err(());
                }
            } else {
                let q = match self.parse_ipv4_address(p, n) {
                    Some(q) if q > p => q,
                    _ => self.parse_hostname(p, n)?,
                };
                p = q;
            }
            if self.at(p, n, b':') {
                p += 1;
                let q = self.find(p, n, b"/");
                if q > p {
                    self.check(p, q, digit, false)?;
                    parse_int(&self.s[p..q]).ok_or(())?;
                    p = q;
                }
            }
            if p < n {
                return Err(());
            }
            Ok(p)
        }

        fn scan_byte(&self, start: usize, n: usize) -> Parsed<usize> {
            let q = self.scan(start, n, digit, false)?;
            if q <= start {
                return Ok(q);
            }
            // (A number too long for an `int` is a `NumberFormatException`.)
            if parse_int(&self.s[start..q]).ok_or(())? > 255 {
                return Ok(start);
            }
            Ok(q)
        }

        /// `scanIPv4Address`: `Ok(None)` is its -1.
        fn scan_ipv4_address(&self, start: usize, n: usize, strict: bool) -> Parsed<Option<usize>> {
            let m = self.scan(start, n, digit_or_dot, false)?;
            if m <= start || (strict && m != n) {
                return Ok(None);
            }
            let mut p = start;
            for part in 0..4 {
                let q = self.scan_byte(p, m)?;
                if q <= p {
                    return Err(());
                }
                p = q;
                if part == 3 {
                    if q < m {
                        return Err(());
                    }
                    return Ok(Some(q));
                }
                if !self.at(p, m, b'.') {
                    return Err(());
                }
                p += 1;
            }
            Err(())
        }

        fn take_ipv4_address(&self, start: usize, n: usize) -> Parsed<usize> {
            match self.scan_ipv4_address(start, n, true)? {
                Some(p) if p > start => Ok(p),
                _ => Err(()),
            }
        }

        /// `parseIPv4Address`: `None` is its -1.
        fn parse_ipv4_address(&self, start: usize, n: usize) -> Option<usize> {
            let p = self.scan_ipv4_address(start, n, false).ok()??;
            if p > start && p < n && self.s[p] != b':' {
                return None;
            }
            Some(p)
        }

        fn parse_hostname(&self, start: usize, n: usize) -> Parsed<usize> {
            let mut p = start;
            // Start of the last label.
            let mut l = None;
            loop {
                let mut q = self.scan(p, n, alphanum, false)?;
                if q <= p {
                    break;
                }
                l = Some(p);
                p = q;
                q = self.scan(p, n, alphanum_or_dash, false)?;
                if q > p {
                    if self.s[q - 1] == b'-' {
                        return Err(());
                    }
                    p = q;
                }
                if !self.at(p, n, b'.') {
                    break;
                }
                p += 1;
                if p >= n {
                    break;
                }
            }
            if p < n && !self.at(p, n, b':') {
                return Err(());
            }
            let Some(l) = l else { return Err(()) };
            if l > start && !self.s[l].is_ascii_alphabetic() {
                return Err(());
            }
            Ok(p)
        }

        fn parse_ipv6_reference(&mut self, start: usize, n: usize) -> Parsed<usize> {
            let mut p = start;
            let mut compressed_zeros = false;
            match self.scan_hex_seq(p, n)? {
                Some(q) if q > p => {
                    p = q;
                    if self.at(p, n, b':') && self.at(p + 1, n, b':') {
                        compressed_zeros = true;
                        p = self.scan_hex_post(p + 2, n)?;
                    } else if self.at(p, n, b':') {
                        p = self.take_ipv4_address(p + 1, n)?;
                        self.ipv6_bytes += 4;
                    }
                }
                _ => {
                    if self.at(p, n, b':') && self.at(p + 1, n, b':') {
                        compressed_zeros = true;
                        p = self.scan_hex_post(p + 2, n)?;
                    }
                }
            }
            if p < n || self.ipv6_bytes > 16 || (!compressed_zeros && self.ipv6_bytes < 16) || (compressed_zeros && self.ipv6_bytes == 16) {
                return Err(());
            }
            Ok(p)
        }

        fn scan_hex_post(&mut self, start: usize, n: usize) -> Parsed<usize> {
            let mut p = start;
            if p == n {
                return Ok(p);
            }
            match self.scan_hex_seq(p, n)? {
                Some(q) if q > p => {
                    p = q;
                    if self.at(p, n, b':') {
                        p += 1;
                        p = self.take_ipv4_address(p, n)?;
                        self.ipv6_bytes += 4;
                    }
                }
                _ => {
                    p = self.take_ipv4_address(p, n)?;
                    self.ipv6_bytes += 4;
                }
            }
            Ok(p)
        }

        /// `scanHexSeq`: `Ok(None)` is its -1.
        fn scan_hex_seq(&mut self, start: usize, n: usize) -> Parsed<Option<usize>> {
            let mut p = start;
            let mut q = self.scan(p, n, hex, false)?;
            if q <= p || self.at(q, n, b'.') {
                return Ok(None);
            }
            if q > p + 4 {
                return Err(());
            }
            self.ipv6_bytes += 2;
            p = q;
            while p < n {
                if !self.at(p, n, b':') || self.at(p + 1, n, b':') {
                    break;
                }
                p += 1;
                q = self.scan(p, n, hex, false)?;
                if q <= p {
                    return Err(());
                }
                if self.at(q, n, b'.') {
                    p -= 1;
                    break;
                }
                if q > p + 4 {
                    return Err(());
                }
                self.ipv6_bytes += 2;
                p = q;
            }
            Ok(Some(p))
        }
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn urls() {
            for ok in ["https://example.com/a/b?c=d#e", "http://localhost:8080", "file:///tmp/x", "mailto:a@b.c", "http://[::1]:80/x", "ftp://u:p@h/x"] {
                assert!(super::to_uri_ok(ok), "{ok}");
            }
            for bad in ["example.com", "foo://bar", "\"https://example.com\"", "https://example.com/a b", "http://", "https://exa mple.com", "http://a/b#c#d", "http://h:x/"] {
                assert!(!super::to_uri_ok(bad), "{bad}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Compares the three URL exemptions with what the JVM says of the same lines: a file of
    /// `<url><markdown><reference>\t<line>` rows (each flag `0` or `1`), named by
    /// `GREENLIGHT_MLL_CORPUS`. Without the variable there is nothing to compare.
    #[test]
    fn url_exemptions_agree_with_the_jvm() {
        let Ok(path) = std::env::var("GREENLIGHT_MLL_CORPUS") else { println!("url exemptions: skipped (GREENLIGHT_MLL_CORPUS, a file made with a JVM, is not set)"); return };
        let text = std::fs::read_to_string(path).unwrap();
        let mut wrong = 0;
        for row in text.split('\n') {
            let Some((flags, line)) = row.split_once('\t') else { continue };
            let t = line.trim_end_matches(kotlin_is_whitespace);
            let got = format!(
                "{}{}{}",
                last_argument_matches_url(t) as u8,
                last_argument_matches_markdown_url_syntax(t) as u8,
                last_argument_matches_kotlin_reference_url_syntax(t) as u8
            );
            if got != flags {
                wrong += 1;
                if wrong <= 60 {
                    eprintln!("jvm {flags} greenlight {got}: {line}");
                }
            }
        }
        assert_eq!(wrong, 0);
    }
}
