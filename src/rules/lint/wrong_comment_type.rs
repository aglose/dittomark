//! lint's `WrongCommentTypeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongCommentTypeDetector.kt`.
//! Issues:
//! - WrongCommentType: Wrong Comment Type (kotlin-syntactic)
//!
//! lint visits every class, method and field (UAST), finds the comment in front of it, and if
//! that is a block comment (`/*`, not `/**`, no `(non-Javadoc)`) it rewrites it as a KDoc comment
//! (each line trimmed, one leading `*` dropped, prefixed with `* `), parses that with the Kotlin
//! compiler, and reports when the parse has a lower-case tag (`@see`, `@param`, …) or a markdown
//! inline link (`[text](url)`) at the top level of a section.
//!
//! Which declarations (Kotlin's UAST): classes, objects (also anonymous ones, and local classes),
//! enum entries, member and top-level functions, constructors, properties that have a backing
//! field or a default accessor, accessors written out, `val`/`var` constructor parameters. Not
//! local functions or variables, nor typealiases. Private ones are skipped, but the accessor of a
//! private property is not (its own modifiers say nothing): a quirk kept.
//!
//! Which comment: the first comment the compiler's tree binds to the declaration (its first
//! child), else the nearest comment before it with only white space between. The binders: a
//! doc comment binds (from the nearest one on), else plain comments on lines of their own with no
//! blank line after them; value parameters and object literals bind only doc comments; a comment
//! on the same line after the previous declaration belongs to that one.
//!
//! Where: at the tag's first line (or the link) as found by `indexOf` in the comment text, else
//! the comment's start. The parse is emulated by `kdoc::decide`, checked against the compiler on
//! generated comments (see the tests at the end).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WRONG_COMMENT_TYPE: RuleMeta = RuleMeta {
    id: "WrongCommentType",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_COMMENT_TYPE];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[
            K::Class,
            K::ObjectDeclaration,
            K::EnumEntry,
            K::Fun,
            K::Property,
            K::PropertyAccessor,
            K::PrimaryConstructor,
            K::SecondaryConstructor,
            K::ValueParameter,
        ]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.lexed.comments.is_empty() || !visited(f, n) || f.has_modifier(n, Soft::Private) {
            return;
        }
        let Some((c, bound)) = find_comment(f, n) else { return };
        let text = &f.src[c.0 as usize..c.1 as usize];
        if !text.starts_with(b"/*") || text.starts_with(b"/**") || contains(text, b"(non-Javadoc)") {
            return;
        }
        let Some(delta) = kdoc::decide(text) else { return };
        let at = c.0 + delta.unwrap_or(0) as u32;
        // The comment is the declaration's when bound to it, else its container's.
        let node = if bound { n } else { f.tree.parent_of(n).unwrap_or(n) };
        out.report(&WRONG_COMMENT_TYPE, node, at, "This block comment looks like it was intended to be a KDoc comment");
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Whether UAST has a class, method or field for this declaration.
fn visited(f: &KtFile, n: u32) -> bool {
    let parent = f.tree.parent_of(n).map(|p| f.tree.k(p));
    match f.tree.k(n) {
        K::Class | K::ObjectDeclaration | K::EnumEntry | K::SecondaryConstructor | K::PrimaryConstructor => true,
        // Local functions are lambdas in UAST; an anonymous function is an expression.
        K::Fun => matches!(parent, Some(K::File | K::ClassBody)) && f.name_node(n).is_some(),
        K::Property => matches!(parent, Some(K::File | K::ClassBody)) && property_is_visited(f, n),
        // An accessor written out, with a body or not, is its method's source.
        K::PropertyAccessor => true,
        // A `val`/`var` parameter of a primary constructor is a field.
        K::ValueParameter => {
            (f.own_token(n, T::Val).is_some() || f.own_token(n, T::Var).is_some())
                && f.tree.parent_of(n).and_then(|l| f.tree.parent_of(l)).is_some_and(|c| f.tree.k(c) == K::PrimaryConstructor)
        }
        _ => false,
    }
}

/// Whether an accessor is written with a body (`get() = …`, `set(v) { … }`).
fn accessor_body(f: &KtFile, acc: u32) -> bool {
    f.tree.children(acc).any(|c| !matches!(f.tree.k(c), K::ModifierList | K::ValueParameterList | K::TypeReference))
}

/// A property is a field when it has a backing field, and a method (its getter or setter) when
/// an accessor is not written out; either way UAST visits it with the property as its source.
fn property_is_visited(f: &KtFile, p: u32) -> bool {
    if initializer(f, p).is_some() || f.tree.child(p, K::PropertyDelegate).is_some() {
        return true;
    }
    let is_var = f.own_token(p, T::Var).is_some();
    let mut getter = false;
    let mut setter = false;
    for acc in f.tree.children(p).filter(|&c| f.tree.k(c) == K::PropertyAccessor) {
        if !accessor_body(f, acc) {
            continue;
        }
        let is_get = f.own_token(acc, T::Ident).is_some_and(|t| f.tok(t).soft() == Soft::Get);
        if is_get {
            getter = true;
        } else {
            setter = true;
        }
        // An accessor that uses `field` makes a backing field.
        if f.tree.descendants(acc).any(|d| f.tree.k(d) == K::NameRef && f.text(d) == b"field") {
            return true;
        }
    }
    !getter || (is_var && !setter)
}

#[derive(PartialEq)]
enum Binds {
    /// A doc comment, else plain comments (declarations).
    All,
    /// Only a doc comment (value parameters).
    Doc,
    /// Nothing (the object of an object literal, an expression).
    Nothing,
}

fn binds(f: &KtFile, n: u32) -> Binds {
    match f.tree.k(n) {
        K::ValueParameter => Binds::Doc,
        K::ObjectDeclaration if matches!(f.tree.parent_of(n).map(|p| f.tree.k(p)), Some(K::ObjectLiteral)) => Binds::Nothing,
        _ => Binds::All,
    }
}

fn is_declaration(k: K) -> bool {
    matches!(
        k,
        K::Class
            | K::ObjectDeclaration
            | K::Fun
            | K::Property
            | K::TypeAlias
            | K::SecondaryConstructor
            | K::EnumEntry
            | K::PropertyAccessor
            | K::ValueParameter
            | K::DestructuringDeclaration
    )
}

/// Whether the token before `n` ends a declaration (whose trailing-comment binder takes the
/// comments that follow it on the same line).
fn prev_token_ends_declaration(f: &KtFile, n: u32) -> bool {
    let first = f.tree.tok_start[n as usize];
    if first == 0 {
        return false;
    }
    // The compiler's declaration includes a `;` right after it, and so does lintel's tree; a
    // declaration may also end right before a `;` that is a separate statement terminator.
    let start = if f.tok(first - 1).kind == T::Semi { first - 1 } else { first };
    let ends_here = |e: u32| e == first || e == start;
    // The node before `n` that ends right where `n` starts.
    let mut cur = n;
    loop {
        let Some(p) = f.tree.parent_of(cur) else { return false };
        let mut prev = None;
        for c in f.tree.children(p) {
            if c == cur {
                break;
            }
            prev = Some(c);
        }
        match prev {
            Some(s) => {
                if !ends_here(f.tree.tok_end[s as usize]) {
                    return false;
                }
                // `s` or a last descendant of it ending at the same token.
                let mut d = s;
                loop {
                    if is_declaration(f.tree.k(d)) {
                        return true;
                    }
                    match f.tree.last_child(d) {
                        Some(l) if ends_here(f.tree.tok_end[l as usize]) => d = l,
                        _ => return false,
                    }
                }
            }
            None => {
                if f.tree.tok_start[p as usize] != first {
                    return false;
                }
                cur = p;
            }
        }
    }
}

/// lint's `findComment`: the comment and whether the tree binds it to the declaration.
fn find_comment(f: &KtFile, n: u32) -> Option<((u32, u32), bool)> {
    let start_tok = f.tree.tok_start[n as usize];
    let first = f.tok(start_tok).start;
    let prev_end = if start_tok == 0 { 0 } else { f.tok(start_tok - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo_all = comments[..hi].partition_point(|c| c.start < prev_end);
    let mut lo = lo_all;
    if lo == hi {
        return None;
    }
    // Comments on the previous declaration's last line belong to it (its trailing binder).
    if start_tok > 0 && prev_token_ends_declaration(f, n) {
        while lo < hi && !f.src[prev_end as usize..comments[lo].start as usize].contains(&b'\n') {
            lo += 1;
        }
    }
    let between = &comments[lo..hi];
    if between.is_empty() {
        return None;
    }
    let binds = binds(f, n);
    // A doc comment binds, from the nearest one on.
    if binds != Binds::Nothing {
        if let Some(k) = between.iter().rposition(|c| c.kind == CommentKind::KDoc) {
            if binds == Binds::All {
                // The declaration's first child: the doc comment (no finding).
                return Some(((between[k].start, between[k].end), true));
            }
            // A parameter: lint starts from the parameter itself (it has no modifier list), so
            // the doc comment inside it is passed over for the comment before it, if only white
            // space separates them.
            let c = between[..k].last()?;
            return Some(((c.start, c.end), false));
        }
    }
    if binds == Binds::All {
        // `PrecedingCommentsBinder`, walking back over the comments and the white space between
        // them: stop at white space with a blank line; a comment binds when it is the first
        // token after the previous code or white space with a line break comes before it.
        let mut bound = None;
        let mut next = first;
        for (i, c) in between.iter().enumerate().rev() {
            if f.src[c.end as usize..next as usize].iter().filter(|&&b| b == b'\n').count() > 1 {
                break;
            }
            let before_start = if i > 0 {
                between[i - 1].end
            } else if lo > lo_all {
                comments[lo - 1].end
            } else {
                prev_end
            };
            let before = &f.src[before_start as usize..c.start as usize];
            let first_token = i == 0 && lo == lo_all && before.is_empty();
            if first_token || before.contains(&b'\n') {
                bound = Some(c);
            }
            next = c.start;
        }
        if let Some(c) = bound {
            return Some(((c.start, c.end), true));
        }
    }
    // Not bound: the nearest comment, if only white space separates it from the declaration.
    let c = between.last()?;
    Some(((c.start, c.end), false))
}

pub(crate) mod kdoc {
    //! The KDoc lexer and parser of the Kotlin compiler lint 9.6 runs, as far as the check needs
    //! them: which lines start a tag (and where), the extent of each tag, and the tokens of the
    //! description before the first tag (text runs, `[name]` links, escapes, code spans, `(`, `)`).

    /// lint's `getFirstTag` and the location it reports: `None` when it reports nothing;
    /// `Some(Some(d))` at byte `d` of the comment; `Some(None)` at the comment's start.
    pub fn decide(text: &[u8]) -> Option<Option<usize>> {
        if !text.contains(&b'@') && !text.contains(&b'[') {
            return None;
        }
        let body = if text.len() >= 4 && text.starts_with(b"/*") && text.ends_with(b"*/") { &text[2..text.len() - 2] } else { text };
        let raw: Vec<&[u8]> = body
            .split(|&b| b == b'\n')
            .map(|l| {
                let l = ktrim(l);
                ktrim(l.strip_prefix(b"*").unwrap_or(l))
            })
            .collect();
        if !doc_comment_closes_at_end(&raw) {
            return None;
        }
        let n = raw.len();
        // The last line as the KDoc lexer ends it: its trailing `*`s are part of the closing
        // `*/`, unless a backslash escapes the first of them (or, with none, the `*` of `*/`).
        let mut last = raw[n - 1].to_vec();
        let stars = last.iter().rev().take_while(|&&b| b == b'*').count();
        let before = last.len() - stars;
        let backslashes = last[..before].iter().rev().take_while(|&&b| b == b'\\').count();
        if backslashes % 2 == 1 {
            // A backslash escapes the first `*` (with none left, the `*` of `*/`, and the text
            // runs on to the end), except as the end of the one word after a tag that takes a
            // reference (`@see name\`), which the lexer reads as a name.
            if stars > 0 {
                last.truncate(before + 1);
            } else if !reference_word_line(&last) {
                last.extend_from_slice(b"*/");
            }
        } else {
            last.truncate(before);
        }
        let mut lines: Vec<&[u8]> = raw.clone();
        lines[n - 1] = &last;
        let lex = Lexer::new(&lines);
        let kinds = lex.classify();
        let tags: Vec<(usize, usize)> = kinds.iter().enumerate().filter_map(|(i, k)| if let Line::Tag(off) = k { Some((i, *off)) } else { None }).collect();
        let first_tag = tags.first().map(|t| t.0).unwrap_or(n);
        // The description, before the first tag: a markdown inline link at the top level.
        if let Some(link) = lex.inline_link(&kinds, first_tag) {
            return match link {
                Link::Crash => None,
                Link::Text(t) => Some(find(text, &t)),
            };
        }
        for (k, &(t, off)) in tags.iter().enumerate() {
            let line = &lines[t][off..];
            let name0 = std::str::from_utf8(&line[1..]).ok().and_then(|s| s.chars().next());
            if !name0.is_some_and(crate::java::is_lower_case) {
                continue;
            }
            let end = tags.get(k + 1).map(|t| t.0).unwrap_or(n);
            if line.contains(&b'.') || (t + 1..end).any(|i| lines[i].contains(&b'.')) {
                return None;
            }
            return Some(find(text, line));
        }
        None
    }

    /// `@see name\` (a tag that takes a reference, white space, one word) or `@return\` (a tag
    /// name and the backslash): the lexer reads the backslash as part of a name.
    fn reference_word_line(l: &[u8]) -> bool {
        let Some(rest) = l.strip_prefix(b"@") else { return false };
        if let Some(name) = rest.strip_suffix(b"\\") {
            if !name.is_empty() && name.iter().all(|b| b.is_ascii_alphanumeric()) {
                return true;
            }
        }
        let name_end = rest.iter().position(|&b| b == b' ' || b == b'\t').unwrap_or(rest.len());
        let (name, after) = rest.split_at(name_end);
        let word = ktrim(after);
        matches!(name, b"see" | b"param" | b"throws" | b"exception" | b"property" | b"sample")
            && !word.is_empty()
            && !word.iter().any(|&b| b == b' ' || b == b'\t')
            && after.len() > word.len()
    }

    /// Whether the KDoc lint builds (`/**`, `\n`, each line as `* ` + line joined by `\n`, `*/`)
    /// is one comment to the Kotlin lexer, which nests `/* … */` inside comments: if it ends
    /// before its last `*/`, or never, the declaration lint parses has no KDoc and the check
    /// throws, which lint catches (no finding).
    fn doc_comment_closes_at_end(lines: &[&[u8]]) -> bool {
        let mut content = Vec::new();
        content.extend_from_slice(b"/**\n");
        for (i, l) in lines.iter().enumerate() {
            if i > 0 {
                content.push(b'\n');
            }
            content.extend_from_slice(b"* ");
            content.extend_from_slice(l);
        }
        content.extend_from_slice(b"*/");
        let mut depth = 1u32;
        let mut i = 3;
        while i + 1 < content.len() {
            if content[i] == b'/' && content[i + 1] == b'*' {
                depth += 1;
                i += 2;
            } else if content[i] == b'*' && content[i + 1] == b'/' {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return i == content.len();
                }
            } else {
                i += 1;
            }
        }
        false
    }

    fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
        if needle.is_empty() {
            return Some(0);
        }
        hay.windows(needle.len()).position(|w| w == needle)
    }

    /// Kotlin's `trim()`: `Char.isWhitespace` is Java's whitespace or a space character.
    fn ktrim(s: &[u8]) -> &[u8] {
        let Ok(st) = std::str::from_utf8(s) else { return s };
        let ws = |c: char| crate::java::is_whitespace(c) || crate::java::is_space_char(c);
        let t = st.trim_matches(ws);
        let off = t.as_ptr() as usize - st.as_ptr() as usize;
        &s[off..off + t.len()]
    }

    fn char_at(s: &[u8], p: usize) -> Option<char> {
        std::str::from_utf8(s.get(p..)?).ok()?.chars().next()
    }

    pub(super) enum Link {
        /// The text lint looks for: `[` + the text before `(` after its first `[`, `(`, the next
        /// token's text, `)`.
        Text(Vec<u8>),
        /// The `(` is the section's last token: lint's detector throws (no finding).
        Crash,
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Tk {
        Text,
        Link,
        Esc,
        Code,
        LPar,
        RPar,
        Break,
    }

    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Line {
        /// A tag starts at this byte of the line.
        Tag(usize),
        /// Text, starting inside a code span of this many backticks if one is open.
        Text(Option<usize>),
        /// A fence opening a code block, a line inside it, the line closing it, or the line of a
        /// fence that opens nothing: no tokens the check looks at.
        Code,
    }

    struct Lexer<'l> {
        lines: &'l [&'l [u8]],
    }

    impl<'l> Lexer<'l> {
        fn new(lines: &'l [&'l [u8]]) -> Self {
            Lexer { lines }
        }

        /// What each line is.
        fn classify(&self) -> Vec<Line> {
            let n = self.lines.len();
            let mut out = Vec::with_capacity(n);
            let mut fence: Option<(u8, usize)> = None;
            let mut span: Option<usize> = None;
            for i in 0..n {
                let l = self.lines[i];
                if let Some((c, run)) = fence {
                    if l.len() == run && l.iter().all(|&b| b == c) {
                        fence = None;
                    }
                    out.push(Line::Code);
                    continue;
                }
                if span.is_some() {
                    out.push(Line::Text(span));
                    span = self.scan(i, span, |_, _, _| {});
                    continue;
                }
                // A fence at the start, or after spaces and backtick runs that open no code span
                // (the lexer stays at the beginning of the line's contents across those).
                let mut p = 0;
                let mut fenced = false;
                loop {
                    if i + 1 < n {
                        match fence_at(l, p) {
                            Fence::Opens(c, run) => {
                                fence = Some((c, run));
                                out.push(Line::Code);
                                fenced = true;
                                break;
                            }
                            Fence::DeadLine => {
                                out.push(Line::Code);
                                fenced = true;
                                break;
                            }
                            Fence::No => {}
                        }
                    }
                    match l.get(p) {
                        Some(b' ') => p += 1,
                        Some(b'`') => {
                            let r = l[p..].iter().take_while(|&&b| b == b'`').count();
                            if self.span_closes(i, p + r, r) {
                                break;
                            }
                            p += r;
                        }
                        _ => break,
                    }
                }
                if fenced {
                    continue;
                }
                if l.get(p) == Some(&b'@') && char_at(l, p + 1).is_some_and(crate::java::is_java_identifier_start) {
                    out.push(Line::Tag(p));
                    // After a tag that takes a reference, the word that follows is a name, not
                    // text: a backtick there opens no code span. The rest of the line is text.
                    let name_end = p + 1 + l[p + 1..].iter().position(|&b| !b.is_ascii_alphanumeric() && b < 0x80).unwrap_or(l.len() - p - 1);
                    let mut q = name_end;
                    if matches!(&l[p + 1..name_end], b"see" | b"param" | b"throws" | b"exception" | b"property" | b"sample") {
                        while matches!(l.get(q), Some(b' ') | Some(b'\t')) {
                            q += 1;
                        }
                        while q < l.len() && !matches!(l[q], b' ' | b'\t') {
                            q += 1;
                        }
                    }
                    span = self.scan_from(i, q, |_, _, _| {});
                } else {
                    out.push(Line::Text(None));
                    span = self.scan(i, None, |_, _, _| {});
                }
            }
            out
        }

        /// Whether a closing run of exactly `run` backticks follows, from byte `pos` of line
        /// `line` on, within the paragraph (up to a blank line).
        fn span_closes(&self, line: usize, pos: usize, run: usize) -> bool {
            let mut i = line;
            let mut p = pos;
            loop {
                let l = self.lines[i];
                while p < l.len() {
                    if l[p] == b'`' {
                        let r = l[p..].iter().take_while(|&&b| b == b'`').count();
                        if r == run {
                            return true;
                        }
                        p += r;
                    } else {
                        p += 1;
                    }
                }
                i += 1;
                p = 0;
                if i >= self.lines.len() || self.lines[i].is_empty() {
                    return false;
                }
            }
        }

        /// Tokenize line `i` (offsets are in the line; the lexer's text has a space before it,
        /// which belongs to the first token), starting inside a code span of `span` backticks if
        /// one is open; return the span open at its end.
        fn scan(&self, i: usize, span: Option<usize>, tok: impl FnMut(Tk, usize, usize)) -> Option<usize> {
            self.scan_at(i, 0, span, tok)
        }

        /// `scan` from byte `from` of the line, outside any code span.
        fn scan_from(&self, i: usize, from: usize, tok: impl FnMut(Tk, usize, usize)) -> Option<usize> {
            self.scan_at(i, from, None, tok)
        }

        fn scan_at(&self, i: usize, from: usize, mut span: Option<usize>, mut tok: impl FnMut(Tk, usize, usize)) -> Option<usize> {
            let s = self.lines[i];
            let mut p = from;
            let mut text_start: Option<usize> = None;
            let mut code_start: Option<usize> = if span.is_some() { Some(from) } else { None };
            macro_rules! flush {
                ($at:expr) => {
                    if let Some(ts) = text_start.take() {
                        tok(Tk::Text, ts, $at);
                    }
                };
            }
            while p < s.len() {
                let c = s[p];
                if let Some(run) = span {
                    if c == b'`' {
                        let r = s[p..].iter().take_while(|&&b| b == b'`').count();
                        if r == run {
                            if let Some(cs) = code_start.take() {
                                tok(Tk::Code, cs, p);
                            }
                            span = None;
                            text_start = Some(p);
                        }
                        p += r;
                    } else {
                        p += 1;
                    }
                    continue;
                }
                match c {
                    b'\\' if p + 1 < s.len() && s[p + 1].is_ascii_punctuation() => {
                        flush!(p);
                        tok(Tk::Esc, p, p + 2);
                        p += 2;
                    }
                    b'`' => {
                        let r = s[p..].iter().take_while(|&&b| b == b'`').count();
                        text_start.get_or_insert(p);
                        p += r;
                        if self.span_closes(i, p, r) {
                            flush!(p);
                            span = Some(r);
                            code_start = Some(p);
                        }
                    }
                    b'[' => match link_end(s, p) {
                        Some(e) if !matches!(s.get(e), Some(b'(') | Some(b'[')) => {
                            flush!(p);
                            tok(Tk::Link, p, e);
                            p = e;
                        }
                        _ => {
                            text_start.get_or_insert(p);
                            p += 1;
                        }
                    },
                    b'(' => {
                        flush!(p);
                        tok(Tk::LPar, p, p + 1);
                        p += 1;
                    }
                    b')' => {
                        flush!(p);
                        tok(Tk::RPar, p, p + 1);
                        p += 1;
                    }
                    _ => {
                        text_start.get_or_insert(p);
                        p += 1;
                    }
                }
            }
            if let Some(cs) = code_start {
                tok(Tk::Code, cs, s.len());
            }
            flush!(s.len());
            span
        }

        /// The first `(` in the description (lines before `end`) whose previous token's text has
        /// a `[` before its first `]`.
        fn inline_link(&self, kinds: &[Line], end: usize) -> Option<Link> {
            let n = self.lines.len();
            // The tokens, each with its text; `Break` for the line break between lines.
            let mut toks: Vec<(Tk, usize, usize, usize)> = Vec::new(); // kind, line, start, end
            for (i, &kind) in kinds.iter().enumerate().take(end) {
                if i > 0 {
                    toks.push((Tk::Break, i, 0, 0));
                }
                if let Line::Text(span) = kind {
                    self.scan(i, span, |k, a, b| toks.push((k, i, a, b)));
                }
            }
            for j in 0..toks.len() {
                let (k, i, _, b) = toks[j];
                if k != Tk::LPar {
                    continue;
                }
                // The first token of a line carries the lexer's leading space.
                let text = |t: (Tk, usize, usize, usize)| -> Vec<u8> {
                    let (k, li, a, b) = t;
                    if k == Tk::Break {
                        return b"\n".to_vec();
                    }
                    let mut v = Vec::new();
                    if a == 0 {
                        v.push(b' ');
                    }
                    v.extend_from_slice(&self.lines[li][a..b]);
                    v
                };
                let prev = if j > 0 && toks[j - 1].0 != Tk::Break {
                    text(toks[j - 1])
                } else {
                    // Only the lexer's space after the line's asterisk.
                    b" ".to_vec()
                };
                let l = prev.iter().position(|&c| c == b'[');
                let r = prev.iter().position(|&c| c == b']');
                let (Some(l), Some(r)) = (l, r) else { continue };
                if l >= r {
                    continue;
                }
                let next = match toks.get(j + 1) {
                    Some(&t) => text(t),
                    None if b == self.lines[i].len() && i + 1 >= n => return Some(Link::Crash),
                    None => b"\n".to_vec(),
                };
                let mut t = vec![b'['];
                t.extend_from_slice(&prev[l + 1..]);
                t.push(b'(');
                t.extend_from_slice(&next);
                t.push(b')');
                return Some(Link::Text(t));
            }
            None
        }
    }

    enum Fence {
        /// A fence of this character and length opens a code block.
        Opens(u8, usize),
        /// The rest of the line is code block text, and no block follows.
        DeadLine,
        No,
    }

    /// A fence at byte `p` of a line (not the comment's last line): three or more backticks or
    /// tildes. A backtick fence's info string has no backtick; with an unescaped one the line is
    /// ordinary text, with only escaped ones after white space the rest of the line is code block
    /// text and no block follows (what the compiler's lexer does).
    fn fence_at(l: &[u8], p: usize) -> Fence {
        let Some(&c) = l.get(p) else { return Fence::No };
        if c != b'`' && c != b'~' {
            return Fence::No;
        }
        let run = l[p..].iter().take_while(|&&b| b == c).count();
        if run < 3 {
            return Fence::No;
        }
        let info = &l[p + run..];
        if c == b'~' || !info.contains(&b'`') {
            return Fence::Opens(c, run);
        }
        let unescaped = info.iter().enumerate().any(|(j, &b)| b == b'`' && (j == 0 || info[j - 1] != b'\\'));
        if !unescaped && matches!(info.first(), Some(b' ') | Some(b'\t')) {
            return Fence::DeadLine;
        }
        Fence::No
    }

    /// A KDoc link `[name]` at `p`: a name (a letter, or a backtick-quoted part, then letters,
    /// digits, `.` and backtick-quoted parts) in brackets. Its end, if it is one.
    fn link_end(s: &[u8], p: usize) -> Option<usize> {
        let st = std::str::from_utf8(&s[p + 1..]).ok()?;
        let mut it = st.char_indices();
        let mut first = true;
        while let Some((i, c)) = it.next() {
            if c == ']' {
                return if first { None } else { Some(p + 1 + i + 1) };
            }
            if c == '`' {
                let mut closed = false;
                let mut empty = true;
                for (_, d) in it.by_ref() {
                    if d == '`' {
                        closed = true;
                        break;
                    }
                    empty = false;
                }
                if !closed || empty {
                    return None;
                }
            } else if first {
                if !crate::java::is_java_identifier_start(c) {
                    return None;
                }
            } else if !(crate::java::is_java_identifier_part(c) || c == '.') {
                return None;
            }
            first = false;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    /// Compares `kdoc::decide` with the compiler's answers, on 3000 generated comments kept in
    /// `tests/fixtures/lint/wrong_comment_type/kdoc_corpus` (or on `WCT_CORPUS` / `WCT_EXPECTED`):
    /// comments separated by NUL bytes, and per comment the answer of lint's own `getFirstTag`
    /// and `indexOf` run on the compiler's KDoc parse (`NONE`, `-1 0`, `<byte offset> <length>`).
    #[test]
    fn kdoc_matches_compiler() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/lint/wrong_comment_type/kdoc_corpus");
        let c = std::env::var("WCT_CORPUS").unwrap_or_else(|_| format!("{dir}/corpus.bin"));
        let e = std::env::var("WCT_EXPECTED").unwrap_or_else(|_| format!("{dir}/expected.txt"));
        let corpus = std::fs::read(c).unwrap();
        let expected = std::fs::read_to_string(e).unwrap();
        let mut bad = 0;
        let mut total = 0;
        for (text, exp) in corpus.split(|&b| b == 0).filter(|t| !t.is_empty()).zip(expected.lines()) {
            total += 1;
            let got = match super::kdoc::decide(text) {
                None => "NONE".to_string(),
                Some(None) => "-1".to_string(),
                Some(Some(d)) => d.to_string(),
            };
            let want = exp.split(' ').next().unwrap();
            if got != want {
                bad += 1;
                if bad <= 40 {
                    eprintln!("MISMATCH got {got} want {want}: {:?}", String::from_utf8_lossy(text));
                }
            }
        }
        eprintln!("kdoc corpus: {total} comments, {bad} differ");
        assert_eq!(bad, 0);
    }
}
