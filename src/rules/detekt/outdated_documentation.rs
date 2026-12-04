//! detekt `OutdatedDocumentation` (comments).
//!
//! detekt source: detekt-rules-comments/src/main/kotlin/dev/detekt/rules/comments/OutdatedDocumentation.kt
//! Default options: {"matchTypeParameters": true, "matchDeclarationsOrder": true, "allowParamOnConstructorProperties": false, "exhaustive": true}
//!
//! This file also holds the KDoc reader the rules of the `comments` set share (`kdoc`, below),
//! until there is a shared one: what detekt sees as a declaration's doc comment, a tag, a tag's
//! subject and a section's content is whatever the compiler's KDoc lexer and parser say it is.

use super::undocumented_public_class::{modifiers, report_at_name, M_INTERNAL, M_OVERRIDE, M_PRIVATE};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "OutdatedDocumentation",
    origin: Origin::Detekt,
    set: "comments",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub(super) mod kdoc {
    //! What the `comments` rules ask of a doc comment, answered as the Kotlin compiler's KDoc
    //! PSI would: one function per question. A stand-in for a shared KDoc reader, to be swapped
    //! for it when there is one; the rules use nothing else from this module.
    //!
    //! - [`doc_comment`]: `KtDeclaration.docComment`, the doc comment a declaration owns;
    //! - [`text`]: `KDoc.text`;
    //! - [`count_tags_named`]: how many tags of a name its sections have (`findTagsByName`);
    //! - [`for_each_tag`]: every `KDocTag` with its name, subject (`getSubjectName`) and text;
    //! - [`with_default_section`]: `getDefaultSection()`, where it starts and its `getContent()`.
    //! - [`is_known_tag`]: `KDocTag.knownTag`, by name (`findByTagName` ignores case).
    //!
    //! Underneath is a port of the compiler's `KDoc.flex` / `KDocLexer` (Kotlin 2.4.10, the
    //! version detekt 2.0.0-alpha.7 embeds), checked token for token against the real lexer on
    //! 38,338 doc comments (real ones and mutations of them) and on every character of the Basic
    //! Multilingual Plane as an identifier letter, and the part of `KDocParser` that decides where
    //! a tag ends.
    //! detekt reads every file with its line separators converted to `\n`, so here `\r\n` and a
    //! lone `\r` are each one line break.
    //!
    //! The callbacks run while the module's per-thread buffers are borrowed: they must not call
    //! back into this module.

    use crate::rules::prelude::*;
    use std::cell::RefCell;

    // --------------------------------------------------------------------------------------
    // The questions
    // --------------------------------------------------------------------------------------

    /// `KDoc.text`: the doc comment `doc` (an index into `f.lexed.comments`) as written.
    pub fn text<'a>(f: &KtFile<'a>, doc: usize) -> &'a [u8] {
        let c = &f.lexed.comments[doc];
        &f.src[c.start as usize..c.end as usize]
    }

    /// `getAllSections().sumOf { it.findTagsByName(name).size }`: how many tags called `name`
    /// (without the `@`; compared as written, case included) the comment has.
    pub fn count_tags_named(f: &KtFile, doc: usize, name: &[u8]) -> usize {
        let src = f.src;
        let t = text(f, doc);
        // Every tag's name is in the text after an `@`.
        if !t.windows(name.len() + 1).any(|w| w[0] == b'@' && &w[1..] == name) {
            return 0;
        }
        let c = f.lexed.comments[doc];
        with_tokens(src, c.start, c.end, |toks| toks.iter().filter(|t| t.kind == KT::TagName && &src[t.start as usize + 1..t.end as usize] == name).count())
    }

    /// One `KDocTag`, as [`for_each_tag`] hands it out.
    pub struct Tag<'a> {
        /// `KDocTag.name`: the name without `@`, as written.
        pub name: &'a [u8],
        /// `KDocTag.getSubjectName()`: for a tag that takes a subject (`KDocKnownTag`'s
        /// `isReferenceRequired`: `@param`, `@property`, `@throws`, `@exception`, `@see`,
        /// `@sample`, whatever their case), the link right after the name, brackets removed.
        pub subject: Option<&'a [u8]>,
        /// `KDocTag.text`: from the `@` to the end of the tag's last token.
        pub text: &'a [u8],
    }

    /// `KDocTag.knownTag`, by name: `KDocKnownTag.findByTagName` upper-cases it first.
    pub fn is_known_tag(name: &[u8], known: &[u8]) -> bool {
        name.eq_ignore_ascii_case(known)
    }

    /// Every `KDocTag` of the comment in source order, a section's own tag (`@property`,
    /// `@constructor`) included.
    pub fn for_each_tag<'a>(f: &KtFile<'a>, doc: usize, mut visit: impl FnMut(Tag<'a>)) {
        let src = f.src;
        let c = f.lexed.comments[doc];
        with_tokens(src, c.start, c.end, |toks| {
            let mut i = 0;
            while i < toks.len() {
                if toks[i].kind != KT::TagName {
                    i += 1;
                    continue;
                }
                let end = tag_end(toks, i);
                visit(Tag {
                    name: &src[toks[i].start as usize + 1..toks[i].end as usize],
                    subject: subject(toks, src, i, end).map(|j| link_text(src, toks[j])),
                    text: &src[toks[i].start as usize..toks[end - 1].end as usize],
                });
                i = end;
            }
        })
    }

    /// `getDefaultSection()`: hands `then` the offset where the section starts and its
    /// `getContent()` (leading asterisks and the indentation after them removed, code blocks
    /// re-indented). `None`, without calling `then`, when that content is empty.
    pub fn with_default_section<R>(f: &KtFile, doc: usize, then: impl FnOnce(u32, &str) -> R) -> Option<R> {
        let src = f.src;
        let c = f.lexed.comments[doc];
        with_tokens(src, c.start, c.end, |toks| {
            CONTENT.with(|cell| {
                let (text, code) = &mut *cell.borrow_mut();
                let start = default_section(src, toks, text, code)?;
                Some(then(start, &String::from_utf8_lossy(text)))
            })
        })
    }

    // --------------------------------------------------------------------------------------
    // Which doc comment a declaration owns
    // --------------------------------------------------------------------------------------

    /// Whether the Kotlin parser lets this declaration take the doc comment in front of it
    /// (`PrecedingCommentsBinder` / `PrecedingDocCommentsBinder` on its marker).
    fn binds_preceding_doc(f: &KtFile, decl: u32) -> bool {
        let tree = f.tree;
        let parent = tree.parent_of(decl);
        let pk = parent.map(|p| tree.k(p));
        let binds = match tree.k(decl) {
            K::Class | K::TypeAlias | K::SecondaryConstructor | K::ClassInitializer | K::EnumEntry | K::PropertyAccessor | K::Fun | K::Property => true,
            // The object of an object expression is not parsed as a declaration.
            K::ObjectDeclaration => pk != Some(K::ObjectLiteral),
            // `for ((a, b) in …)` and `{ (a, b) -> … }` are not.
            K::DestructuringDeclaration => !matches!(pk, Some(K::For) | Some(K::ValueParameter)),
            // Parameters of functions, constructors, function types and `catch`; not those of
            // lambdas, setters or `for`.
            K::ValueParameter => {
                pk == Some(K::ValueParameterList)
                    && matches!(
                        parent.and_then(|p| tree.parent_of(p)).map(|g| tree.k(g)),
                        Some(K::Fun) | Some(K::PrimaryConstructor) | Some(K::SecondaryConstructor) | Some(K::FunctionType) | Some(K::Catch)
                    )
            }
            _ => false,
        };
        if !binds {
            return false;
        }
        // A marker cannot reach left past the start of the marker before it: a declaration that is
        // the first token of an enclosing expression (`fun() {}.also { }`) leaves the comment to its
        // parent. The file, and a lambda's body (which starts at its first statement here), start
        // before the comment in the compiler's tree.
        match parent {
            Some(p) if !matches!(tree.k(p), K::File | K::Block) => tree.tok_start[p as usize] != tree.tok_start[decl as usize],
            _ => true,
        }
    }

    /// A lambda parameter (or a destructuring declaration or entry in one) that is no declaration
    /// at all in the compiler's tree. lintel's parser accepts annotations and modifiers on lambda
    /// parameters; the Kotlin parser parses no modifier list there, so when any parameter of the
    /// list has one it rolls the list back and the lambda has no parameters (shared issue: lambda
    /// parameter modifiers). Their doc comments then belong to nothing.
    fn in_rolled_back_lambda_parameters(f: &KtFile, decl: u32) -> bool {
        let tree = f.tree;
        let param = match tree.k(decl) {
            K::ValueParameter => decl,
            K::DestructuringDeclaration | K::DestructuringEntry => match tree.ancestor(decl, &[K::ValueParameter]) {
                Some(p) => p,
                None => return false,
            },
            _ => return false,
        };
        let Some(list) = tree.parent_of(param) else { return false };
        if tree.parent_of(list).map(|l| tree.k(l)) != Some(K::FunctionLiteral) {
            return false;
        }
        tree.children(list).any(|p| tree.k(p) == K::ValueParameter && tree.child(p, K::ModifierList).is_some())
    }

    /// `KtDeclaration.docComment` (`findDocComment`): the first doc comment that is a direct child of
    /// the declaration or of its modifier list. Returns its index in `f.lexed.comments`.
    ///
    /// That is the doc comment the parser bound in front of the declaration (the nearest one before
    /// its first token), or failing that one written inside its header: after its annotations
    /// (`@Ann /** doc */ fun f()`), between its modifiers, or anywhere else between its parts.
    pub fn doc_comment(f: &KtFile, decl: u32) -> Option<usize> {
        let comments = &f.lexed.comments;
        if comments.is_empty() {
            return None;
        }
        let tree = f.tree;
        let ts = tree.tok_start[decl as usize];
        let te = tree.tok_end[decl as usize];
        if te <= ts {
            return None;
        }
        if in_rolled_back_lambda_parameters(f, decl) {
            return None;
        }
        let first = f.tok(ts).start;
        let hi = comments.partition_point(|c| c.start < first);
        if hi > 0 && binds_preceding_doc(f, decl) {
            let prev_end = if ts == 0 { 0 } else { f.tok(ts - 1).end };
            let mut i = hi;
            while i > 0 && comments[i - 1].start >= prev_end {
                i -= 1;
                if comments[i].kind == CommentKind::KDoc {
                    return Some(i);
                }
            }
        }
        let end = f.tok(te - 1).end;
        if hi >= comments.len() || comments[hi].start >= end {
            return None;
        }
        let mut i = hi;
        kdoc_between_children(f, decl, &mut i, end, true)
    }

    /// The first doc comment lying between the children of `node` (not inside one), from comment
    /// `*i` on. A doc comment directly in front of a child that binds it belongs to that child.
    fn kdoc_between_children(f: &KtFile, node: u32, i: &mut usize, end: u32, into_modifiers: bool) -> Option<usize> {
        let comments = &f.lexed.comments;
        let tree = f.tree;
        for c in tree.children(node) {
            let (cs, ce) = f.span(c);
            let mut first_doc = None;
            let mut last_doc = None;
            while *i < comments.len() && comments[*i].start < cs {
                if comments[*i].kind == CommentKind::KDoc {
                    first_doc.get_or_insert(*i);
                    last_doc = Some(*i);
                }
                *i += 1;
            }
            if let Some(d) = first_doc {
                if first_doc != last_doc || !binds_preceding_doc(f, c) {
                    return Some(d);
                }
            }
            if *i >= comments.len() || comments[*i].start >= end {
                return None;
            }
            if into_modifiers && tree.k(c) == K::ModifierList {
                if let Some(d) = kdoc_between_children(f, c, i, ce, false) {
                    return Some(d);
                }
            }
            *i += comments[*i..].partition_point(|x| x.start < ce);
            if *i >= comments.len() || comments[*i].start >= end {
                return None;
            }
        }
        while *i < comments.len() && comments[*i].start < end {
            if comments[*i].kind == CommentKind::KDoc {
                return Some(*i);
            }
            *i += 1;
        }
        None
    }

    // --------------------------------------------------------------------------------------
    // The lexer, and the little of the parser the questions need
    // --------------------------------------------------------------------------------------


    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum KT {
        Start,
        End,
        LeadingAsterisk,
        Text,
        CodeBlockText,
        CodeSpanText,
        TagName,
        /// `KDocTokens.MARKDOWN_LINK`: `[name]`, or the subject of a tag.
        Link,
        EscapedChar,
        LPar,
        RPar,
        WhiteSpace,
        Bad,
    }

    #[derive(Clone, Copy, Debug)]
    struct KTok {
        kind: KT,
        start: u32,
        end: u32,
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum St {
        Initial,
        LineBeginning,
        ContentsBeginning,
        TagBeginning,
        TagTextBeginning,
        Contents,
        CodeBlock,
        CodeBlockLineBeginning,
        CodeBlockContentsBeginning,
        IndentedCodeBlock,
        CodeSpanContents,
        CodeSpanLineBeginning,
    }

    const NONE: u8 = 0;
    const PARAGRAPH: u8 = 1;
    const CODE: u8 = 2;

    struct Lexer<'a> {
        b: &'a [u8],
        pos: usize,
        st: St,
        /// `consecutiveLineBreakCount`.
        breaks: u32,
        fence_char: u8,
        fence_len: usize,
        last_block: u8,
    }

    #[inline]
    fn is_ws(c: u8) -> bool {
        c == b' ' || c == b'\t' || c == 0x0c
    }

    /// The length of the line break at the start of `s` (0 if there is none).
    #[inline]
    fn lb_len(s: &[u8]) -> usize {
        match s.first() {
            Some(b'\n') => 1,
            Some(b'\r') => {
                if s.get(1) == Some(&b'\n') {
                    2
                } else {
                    1
                }
            }
            _ => 0,
        }
    }

    #[inline]
    fn run(s: &[u8], c: u8) -> usize {
        s.iter().take_while(|&&b| b == c).count()
    }

    #[inline]
    fn ws_run(s: &[u8]) -> usize {
        s.iter().take_while(|&&b| is_ws(b)).count()
    }

    /// The byte length of the character at the start of `s`.
    #[inline]
    fn char_len(s: &[u8]) -> usize {
        let n = match s[0] {
            0..=0x7f => 1,
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            _ => 1,
        };
        n.min(s.len())
    }

    /// `[:jletter:]`: `Character.isJavaIdentifierStart` (checked against the real lexer for every
    /// character of the Basic Multilingual Plane).
    fn letter_len(s: &[u8]) -> usize {
        match s.first() {
            None => 0,
            Some(&c) if c < 0x80 => (c.is_ascii_alphabetic() || c == b'_' || c == b'$') as usize,
            Some(_) => {
                let n = char_len(s);
                match std::str::from_utf8(&s[..n]).ok().and_then(|t| t.chars().next()) {
                    Some(ch) if crate::java::is_java_identifier_start(ch) => n,
                    _ => 0,
                }
            }
        }
    }

    /// `PLAIN_IDENTIFIER = {LETTER} ({LETTER} | {DIGIT})*`
    fn plain_identifier(s: &[u8]) -> usize {
        let mut n = letter_len(s);
        if n == 0 {
            return 0;
        }
        loop {
            let rest = &s[n..];
            let l = letter_len(rest);
            if l > 0 {
                n += l;
            } else if rest.first().map_or(false, |c| c.is_ascii_digit()) {
                n += 1;
            } else {
                return n;
            }
        }
    }

    /// `IDENTIFIER = {PLAIN_IDENTIFIER} | `[^`\n]+``
    fn identifier(s: &[u8]) -> usize {
        if s.first() == Some(&b'`') {
            let inner = s[1..].iter().take_while(|&&b| b != b'`' && b != b'\n' && b != b'\r').count();
            if inner > 0 && s.get(1 + inner) == Some(&b'`') {
                return inner + 2;
            }
            return 0;
        }
        plain_identifier(s)
    }

    /// `QUALIFIED_NAME = {IDENTIFIER} ([\.] {IDENTIFIER}?)*`
    fn qualified_name(s: &[u8]) -> usize {
        let mut n = identifier(s);
        if n == 0 {
            return 0;
        }
        while s.get(n) == Some(&b'.') {
            n += 1;
            n += identifier(&s[n..]);
        }
        n
    }

    /// `CODE_LINK = \[{QUALIFIED_NAME}\]`
    fn code_link(s: &[u8]) -> Option<usize> {
        if s.first() != Some(&b'[') {
            return None;
        }
        // The name is matched greedily; it can be shortened only by giving back a trailing
        // identifier or dot, and neither of those can be followed by `]` when the whole cannot.
        let n = qualified_name(&s[1..]);
        if n > 0 && s.get(1 + n) == Some(&b']') {
            Some(n + 2)
        } else {
            None
        }
    }

    /// `CODE_FENCE_START / LINE_BREAK_CHAR`: three or more backticks and an info string without
    /// backticks, or three or more tildes and anything, up to the end of the line.
    fn code_fence_start(s: &[u8]) -> Option<usize> {
        let c = s[0];
        let n = run(s, c);
        if n < 3 {
            return None;
        }
        let rest = &s[n..];
        let m = if c == b'`' {
            rest.iter().take_while(|&&b| b != b'`' && b != b'\n' && b != b'\r').count()
        } else {
            rest.iter().take_while(|&&b| b != b'\n' && b != b'\r').count()
        };
        if lb_len(&rest[m..]) > 0 {
            Some(n + m)
        } else {
            None
        }
    }

    /// `CODE_FENCE_END / [ \t\f]* [\n]`: a run of backticks or tildes alone at the end of its line.
    fn code_fence_end(s: &[u8]) -> Option<usize> {
        let c = s[0];
        if c != b'`' && c != b'~' {
            return None;
        }
        let n = run(s, c);
        let rest = &s[n..];
        if lb_len(&rest[ws_run(rest)..]) > 0 {
            Some(n)
        } else {
            None
        }
    }

    fn is_escapable(c: u8) -> bool {
        matches!(c, b'!' | b'#' | b'$' | b'%' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b'-' | b'.' | b'/' | b':' | b';' | b'<' | b'=' | b'>' | b'?' | b'@' | b'_' | b'`' | b'{' | b'|' | b'}' | b'~' | b'"' | b'^' | b'[' | b'\\' | b']')
    }

    /// `KDocKnownTag.findByTagName` (it upper-cases the name, so `@Param` is `@param`):
    /// whether the tag takes a subject, and whether it starts a section.
    fn known_tag(name: &[u8]) -> (bool, bool) {
        const TAGS: &[(&[u8], bool, bool)] = &[
            (b"author", false, false),
            (b"throws", true, false),
            (b"exception", true, false),
            (b"param", true, false),
            (b"receiver", false, false),
            (b"return", false, false),
            (b"see", true, false),
            (b"since", false, false),
            (b"constructor", false, true),
            (b"property", true, true),
            (b"sample", true, false),
            (b"suppress", false, false),
        ];
        for &(t, reference, section) in TAGS {
            if name.eq_ignore_ascii_case(t) {
                return (reference, section);
            }
        }
        (false, false)
    }

    impl<'a> Lexer<'a> {
        /// `yybeginAndUpdate`.
        #[inline]
        fn begin(&mut self, st: St) {
            self.breaks = if st == St::LineBeginning || st == St::CodeBlockLineBeginning { self.breaks + 1 } else { 0 };
            self.st = st;
        }

        /// The rules `LINE_BEGINNING`, `CONTENTS_BEGINNING` and `CONTENTS` share for anything
        /// that is not white space.
        fn content(&mut self, s: &[u8]) -> (KT, usize) {
            let c = s[0];
            let tok = if c == b'\\' && s.len() > 1 && is_escapable(s[1]) {
                (KT::EscapedChar, 2)
            } else if c == b'(' {
                (KT::LPar, 1)
            } else if c == b')' {
                (KT::RPar, 1)
            } else if c == b'[' {
                // A link, unless `(` or `[` follows: then it is a Markdown link.
                match code_link(s) {
                    Some(n) if n < s.len() && s[n] != b'(' && s[n] != b'[' => (KT::Link, n),
                    _ => (KT::Text, 1),
                }
            } else {
                (KT::Text, char_len(s))
            };
            self.last_block = PARAGRAPH;
            self.begin(St::Contents);
            tok
        }

        fn next(&mut self) -> Option<(KT, usize, usize)> {
            let b = self.b;
            let s = &b[self.pos..];
            if s.is_empty() {
                return None;
            }
            let start = self.pos;
            let c = s[0];
            // `"*"+ "/"` is a rule in every state and, being longer, wins wherever it matches.
            // It ends the comment only at its very end (comments nest).
            if c == b'*' {
                let n = run(s, b'*');
                if s.get(n) == Some(&b'/') {
                    self.pos += n + 1;
                    return Some((if self.pos == b.len() { KT::End } else { KT::Text }, start, self.pos));
                }
            }
            let lb = lb_len(s);
            let (kind, len) = match self.st {
                St::Initial => {
                    if s.starts_with(b"/**") {
                        self.begin(St::ContentsBeginning);
                        (KT::Start, 3)
                    } else {
                        self.last_block = PARAGRAPH;
                        (KT::Bad, char_len(s))
                    }
                }
                St::LineBeginning => {
                    if lb > 0 {
                        self.begin(St::LineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        (KT::WhiteSpace, ws_run(s))
                    } else if c == b'*' {
                        // Not `yybeginAndUpdate`: the asterisk keeps the line-break count.
                        self.st = St::ContentsBeginning;
                        (KT::LeadingAsterisk, run(s, b'*'))
                    } else {
                        self.content(s)
                    }
                }
                St::ContentsBeginning => {
                    let tag = if c == b'@' { plain_identifier(&s[1..]) } else { 0 };
                    if tag > 0 {
                        self.last_block = PARAGRAPH;
                        let (reference, _) = known_tag(&s[1..1 + tag]);
                        self.begin(if reference { St::TagBeginning } else { St::TagTextBeginning });
                        (KT::TagName, 1 + tag)
                    } else if c == b'`' || c == b'~' {
                        if let Some(n) = code_fence_start(s) {
                            self.last_block = CODE;
                            self.fence_char = c;
                            self.fence_len = run(s, c);
                            self.begin(St::CodeBlockLineBeginning);
                            (KT::Text, n)
                        } else if c == b'`' {
                            let n = run(s, c);
                            self.fence_char = c;
                            self.fence_len = n;
                            self.begin(St::CodeSpanContents);
                            (KT::Text, n)
                        } else {
                            self.content(s)
                        }
                    } else if lb > 0 {
                        self.begin(St::LineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        let n = ws_run(s);
                        // An indented code block: four spaces or a tab after the asterisk, and
                        // after a paragraph only when a blank line separates them.
                        if (n >= 4 || c == b'\t' || s[n - 1] == b'\t') && (self.last_block != PARAGRAPH || self.breaks >= 2) {
                            self.st = St::IndentedCodeBlock;
                            self.last_block = CODE;
                            (KT::CodeBlockText, n)
                        } else {
                            (KT::Text, n)
                        }
                    } else {
                        self.content(s)
                    }
                }
                St::Contents => {
                    if c == b'`' {
                        let n = run(s, c);
                        self.fence_char = c;
                        self.fence_len = n;
                        self.begin(St::CodeSpanContents);
                        (KT::Text, n)
                    } else if lb > 0 {
                        self.begin(St::LineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        self.st = St::Contents;
                        (KT::Text, ws_run(s))
                    } else if matches!(c, b'\\' | b'(' | b')' | b'[' | b'*') {
                        self.content(s)
                    } else {
                        // Plain text: every character of it is a TEXT token that leaves the
                        // state as it is, and the tokens are merged afterwards; take the run.
                        let n = s.iter().take_while(|&&x| !matches!(x, b'\\' | b'(' | b')' | b'[' | b'*' | b'`' | b'\n' | b'\r')).count();
                        // (The state is entered with the line-break count at zero; white
                        // space alone does not make a paragraph.)
                        if s[..n].iter().any(|&x| !is_ws(x)) {
                            self.last_block = PARAGRAPH;
                        }
                        (KT::Text, n)
                    }
                }
                St::TagBeginning => {
                    if lb > 0 {
                        self.begin(St::LineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        (KT::WhiteSpace, ws_run(s))
                    } else {
                        // The tag's subject: `[name]` or a bare qualified name.
                        let link = if c == b'[' { code_link(s) } else { Some(qualified_name(s)).filter(|&n| n > 0) };
                        match link {
                            Some(n) => {
                                self.begin(St::TagTextBeginning);
                                (KT::Link, n)
                            }
                            None => {
                                self.begin(St::Contents);
                                (KT::Text, char_len(s))
                            }
                        }
                    }
                }
                St::TagTextBeginning => {
                    if lb > 0 {
                        self.begin(St::LineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        (KT::WhiteSpace, ws_run(s))
                    } else {
                        let link = code_link(s);
                        self.begin(St::Contents);
                        match link {
                            Some(n) => (KT::Link, n),
                            None => (KT::Text, char_len(s)),
                        }
                    }
                }
                St::CodeSpanContents => {
                    if lb > 0 {
                        self.begin(St::CodeSpanLineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if c == b'`' {
                        let n = run(s, c);
                        if n == self.fence_len && self.fence_char == b'`' {
                            self.fence_len = usize::MAX;
                            self.fence_char = 0;
                            self.begin(St::Contents);
                            (KT::Text, n)
                        } else {
                            (KT::CodeSpanText, n)
                        }
                    } else {
                        (KT::CodeSpanText, char_len(s))
                    }
                }
                St::CodeSpanLineBeginning => {
                    if lb == 0 && is_ws(c) {
                        (KT::WhiteSpace, ws_run(s))
                    } else if c == b'*' {
                        self.begin(St::CodeSpanContents);
                        (KT::LeadingAsterisk, run(s, b'*'))
                    } else {
                        // A line of a code span that does not start with an asterisk: no rule
                        // of this state matches, so every character up to the next asterisk is
                        // a bad character (line breaks included).
                        self.last_block = PARAGRAPH;
                        (KT::Bad, if lb > 0 { lb } else { char_len(s) })
                    }
                }
                St::CodeBlockLineBeginning | St::CodeBlockContentsBeginning => {
                    let line_beginning = self.st == St::CodeBlockLineBeginning;
                    if lb > 0 {
                        self.begin(St::CodeBlockLineBeginning);
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        (if line_beginning { KT::WhiteSpace } else { KT::CodeBlockText }, ws_run(s))
                    } else if line_beginning && c == b'*' {
                        self.st = St::CodeBlockContentsBeginning;
                        (KT::LeadingAsterisk, run(s, b'*'))
                    } else if let Some(n) = code_fence_end(s) {
                        // The closing fence is the one as long as the opening one.
                        if n == self.fence_len && c == self.fence_char {
                            self.fence_char = 0;
                            self.fence_len = usize::MAX;
                            self.begin(St::Contents);
                            (KT::Text, n)
                        } else {
                            (KT::CodeBlockText, n)
                        }
                    } else {
                        self.begin(St::CodeBlock);
                        (KT::CodeBlockText, char_len(s))
                    }
                }
                St::CodeBlock | St::IndentedCodeBlock => {
                    let indented = self.st == St::IndentedCodeBlock;
                    if lb > 0 {
                        self.begin(if indented { St::LineBeginning } else { St::CodeBlockLineBeginning });
                        (KT::WhiteSpace, lb)
                    } else if is_ws(c) {
                        (KT::CodeBlockText, ws_run(s))
                    } else {
                        self.breaks = 0;
                        (KT::CodeBlockText, char_len(s))
                    }
                }
            };
            self.pos += len;
            Some((kind, start, self.pos))
        }
    }

    /// The text of a closing fence, as `KDocLexer`'s merge function tests it: `` `{3,}|~{3,} ``.
    fn is_fence(t: &[u8]) -> bool {
        t.len() >= 3 && (t[0] == b'`' || t[0] == b'~') && t.iter().all(|&b| b == t[0])
    }

    /// The tokens of the doc comment at `start..end` of `src`, as `KDocLexer` yields them:
    /// the flex lexer's tokens with runs of text, code and white space merged, and a code
    /// block's last piece merged into its closing fence.
    fn lex(src: &[u8], start: u32, end: u32, out: &mut Vec<KTok>) {
        out.clear();
        let mut lx = Lexer { b: &src[start as usize..end as usize], pos: 0, st: St::Initial, breaks: 0, fence_char: 0, fence_len: usize::MAX, last_block: NONE };
        let mut la = lx.next();
        while let Some((mut kind, s, mut e)) = la {
            la = lx.next();
            match la {
                Some((KT::Text, ls, le)) if kind == KT::CodeBlockText && is_fence(&lx.b[ls..le]) => {
                    kind = KT::Text;
                    e = le;
                    la = lx.next();
                }
                _ => {
                    if matches!(kind, KT::CodeBlockText | KT::CodeSpanText | KT::Text | KT::WhiteSpace) {
                        while let Some((k2, _, e2)) = la {
                            if k2 != kind {
                                break;
                            }
                            e = e2;
                            la = lx.next();
                        }
                    }
                }
            }
            out.push(KTok { kind, start: start + s as u32, end: start + e as u32 });
        }
    }

    thread_local! {
        static TOKS: RefCell<Vec<KTok>> = const { RefCell::new(Vec::new()) };
    }

    /// Lex a doc comment into a per-thread buffer and hand the tokens to `then`.
    fn with_tokens<R>(src: &[u8], start: u32, end: u32, then: impl FnOnce(&[KTok]) -> R) -> R {
        TOKS.with(|cell| {
            let mut toks = cell.borrow_mut();
            lex(src, start, end, &mut toks);
            then(&toks)
        })
    }

    /// The next token from `i` on that is not white space (the parser never sees white space).
    #[inline]
    fn skip_ws(toks: &[KTok], mut i: usize) -> usize {
        while i < toks.len() && toks[i].kind == KT::WhiteSpace {
            i += 1;
        }
        i
    }

    /// `KDocParser.isAtEndOfTag`, for a token that is not white space: the end of the comment,
    /// or the asterisk of a line that starts with a tag.
    fn at_end_of_tag(toks: &[KTok], j: usize) -> bool {
        match toks[j].kind {
            KT::End => true,
            KT::LeadingAsterisk => {
                let mut a = skip_ws(toks, j + 1);
                if a < toks.len() && toks[a].kind == KT::Text {
                    a = skip_ws(toks, a + 1);
                }
                a < toks.len() && toks[a].kind == KT::TagName
            }
            _ => false,
        }
    }

    /// The tokens of the tag whose name is token `i`: up to, not including, the returned index.
    /// White space at the end is not part of the tag.
    fn tag_end(toks: &[KTok], i: usize) -> usize {
        let mut last = i;
        let mut j = i + 1;
        while j < toks.len() {
            if toks[j].kind != KT::WhiteSpace {
                if at_end_of_tag(toks, j) {
                    break;
                }
                last = j;
            }
            j += 1;
        }
        last + 1
    }

    /// `KDocTag.getSubjectLink`: the link right after the name of a tag that takes a subject.
    fn subject(toks: &[KTok], src: &[u8], i: usize, end: usize) -> Option<usize> {
        let name = &src[toks[i].start as usize + 1..toks[i].end as usize];
        if !known_tag(name).0 {
            return None;
        }
        let j = skip_ws(toks, i + 1);
        (j < end && toks[j].kind == KT::Link).then_some(j)
    }

    /// `KDocLink.getLinkText`: the link without its brackets.
    fn link_text<'a>(src: &'a [u8], t: KTok) -> &'a [u8] {
        let text = &src[t.start as usize..t.end as usize];
        if text.len() >= 2 && text[0] == b'[' && text[text.len() - 1] == b']' {
            &text[1..text.len() - 1]
        } else {
            text
        }
    }

    // --------------------------------------------------------------------------------------
    // `KDocTag.getContent()`
    // --------------------------------------------------------------------------------------

    thread_local! {
        static CONTENT: RefCell<(Vec<u8>, Vec<u8>)> = const { RefCell::new((Vec::new(), Vec::new())) };
    }

    fn is_content(k: KT) -> bool {
        matches!(k, KT::Text | KT::CodeBlockText | KT::CodeSpanText | KT::TagName | KT::Link | KT::EscapedChar | KT::LPar | KT::RPar)
    }

    /// Kotlin's `trimStart()`: `Char.isWhitespace`, not Rust's notion of white space.
    fn trim_start(t: &[u8]) -> &[u8] {
        match std::str::from_utf8(t) {
            Ok(s) => s.trim_start_matches(crate::java::kotlin_is_whitespace).as_bytes(),
            Err(_) => &t[t.iter().take_while(|b| b.is_ascii_whitespace()).count()..],
        }
    }

    /// `KDocTag.trimCommonIndent`: the lines of a code block without the indentation they share,
    /// each indented by four spaces again if the block was an indented one.
    fn flush_code_block(out: &mut Vec<u8>, code: &mut Vec<u8>, prepend: bool) {
        let text = String::from_utf8_lossy(code);
        // `isBlank()` and `calcIndent` go by Kotlin's `Char.isWhitespace`.
        let is_blank = |l: &str| l.chars().all(crate::java::kotlin_is_whitespace);
        let indent_of = |l: &str| l.chars().take_while(|&c| crate::java::kotlin_is_whitespace(c)).count();
        // Kotlin's `lines()`.
        let lines = || text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l));
        let min_indent = lines().filter(|l| !is_blank(l)).map(indent_of).min().unwrap_or(0);
        for (i, line) in lines().enumerate() {
            if i > 0 {
                out.push(b'\n');
            }
            if !is_blank(line) {
                if prepend {
                    out.extend_from_slice(b"    ");
                }
                let skip = line.char_indices().nth(min_indent).map_or(line.len(), |(at, _)| at);
                out.extend_from_slice(line[skip..].as_bytes());
            }
        }
        drop(text);
        code.clear();
    }

    /// `KDocTag.getContent()` over the children `toks` of a section or tag (after its name and
    /// subject): the text with leading asterisks and the indentation after them removed.
    fn content(src: &[u8], toks: &[KTok], out: &mut Vec<u8>, code: &mut Vec<u8>) {
        out.clear();
        code.clear();
        let mut in_code = false;
        let mut started = false;
        let mut after_asterisk = false;
        let mut indented = false;
        for t in toks {
            let text = &src[t.start as usize..t.end as usize];
            let text_indented = text.starts_with(b"    ") || text.starts_with(b"\t");
            let is_content = is_content(t.kind);
            if t.kind == KT::CodeBlockText {
                // An indented code block is one whose every piece is indented.
                indented = (!in_code || indented) && text_indented;
                in_code = true;
            } else if is_content {
                if in_code {
                    flush_code_block(out, code, indented);
                    in_code = false;
                }
                indented = false;
            }
            if is_content {
                // The first piece of a line loses its leading spaces, unless it is code or
                // indented text (which may be a nested list).
                let trim = (!started || after_asterisk) && !(in_code || text_indented);
                let piece = if trim { trim_start(text) } else { text };
                if in_code {
                    code.extend_from_slice(piece);
                } else {
                    out.extend_from_slice(piece);
                }
                started = true;
                after_asterisk = false;
            }
            match t.kind {
                KT::LeadingAsterisk => after_asterisk = true,
                KT::WhiteSpace if started => {
                    // One `\n` per line break in the white space (`\r\n` is one: detekt reads
                    // files with their line separators converted).
                    let mut n = 0;
                    for (i, &b) in text.iter().enumerate() {
                        if b == b'\n' || (b == b'\r' && text.get(i + 1) != Some(&b'\n')) {
                            n += 1;
                        }
                    }
                    let target = if in_code { &mut *code } else { &mut *out };
                    target.extend(std::iter::repeat(b'\n').take(n));
                }
                _ => {}
            }
        }
        if in_code {
            flush_code_block(out, code, indented);
        }
        while matches!(out.last(), Some(b' ' | b'\t')) {
            out.pop();
        }
    }

    /// `KDoc.getDefaultSection().getContent()`: fills `out` and returns where the section starts,
    /// or `None` if it has no content.
    fn default_section(src: &[u8], toks: &[KTok], out: &mut Vec<u8>, code: &mut Vec<u8>) -> Option<u32> {
        if toks.first().map(|t| t.kind) != Some(KT::Start) {
            return None;
        }
        // The section starts at the first token after `/**` that is not white space.
        let s0 = skip_ws(toks, 1);
        if s0 >= toks.len() || toks[s0].kind == KT::End {
            return None;
        }
        let (from, to) = if toks[s0].kind == KT::TagName {
            // `/**@tag …`: the comment starts with a tag. If the tag starts a section of its own
            // the default section is empty; otherwise the tag is the section's first child and,
            // by `KDocSection.getContent`, the section's content is that tag's content.
            let name = &src[toks[s0].start as usize + 1..toks[s0].end as usize];
            if known_tag(name).1 {
                return None;
            }
            let end = tag_end(toks, s0);
            let mut j = skip_ws(toks, s0 + 1);
            if subject(toks, src, s0, end) == Some(j) {
                j += 1;
            }
            (j.min(end), end)
        } else {
            // Up to the first tag (a child the content stops at, or the start of the next
            // section) or the end of the comment; white space at the end is outside the section.
            let mut e = s0;
            while e < toks.len() && !matches!(toks[e].kind, KT::TagName | KT::End) {
                e += 1;
            }
            while e > s0 && toks[e - 1].kind == KT::WhiteSpace {
                e -= 1;
            }
            (s0, e)
        };
        content(src, &toks[from..to], out, code);
        if out.is_empty() {
            None
        } else {
            Some(toks[s0].start)
        }
    }

    #[cfg(test)]
    pub fn dump(src: &[u8], out: &mut String) {
        use std::fmt::Write;
        let mut toks = Vec::new();
        lex(src, 0, src.len() as u32, &mut toks);
        for t in &toks {
            if t.kind == KT::Bad {
                // The flex lexer yields one bad character per token; here a line break is one.
                continue;
            }
            let name = match t.kind {
                KT::Start => "KDOC_START",
                KT::End => "KDOC_END",
                KT::LeadingAsterisk => "KDOC_LEADING_ASTERISK",
                KT::Text => "KDOC_TEXT",
                KT::CodeBlockText => "KDOC_CODE_BLOCK_TEXT",
                KT::CodeSpanText => "KDOC_CODE_SPAN_TEXT",
                KT::TagName => "KDOC_TAG_NAME",
                KT::Link => "KDOC_MARKDOWN_LINK",
                KT::EscapedChar => "KDOC_MARKDOWN_ESCAPED_CHAR",
                KT::LPar => "KDOC_LPAR",
                KT::RPar => "KDOC_RPAR",
                KT::WhiteSpace => "WHITE_SPACE",
                KT::Bad => "BAD_CHARACTER",
            };
            let _ = writeln!(out, "{} {} {}", name, t.start, t.end);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DType {
    Param,
    TypedParam,
    Property,
    Any,
}

impl DType {
    /// `DeclarationType.name.toLowerCaseAsciiOnly()`.
    fn display(self) -> &'static str {
        match self {
            DType::Param => "param",
            DType::TypedParam => "typed_param",
            DType::Property => "property",
            DType::Any => "any",
        }
    }
}

type Decl<'a> = (&'a [u8], DType);

pub struct Rule {
    match_type_parameters: bool,
    match_declarations_order: bool,
    allow_param_on_constructor_properties: bool,
    exhaustive: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { match_type_parameters: true, match_declarations_order: true, allow_param_on_constructor_properties: false, exhaustive: true };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The lines of a text as Kotlin's `lineSequence()` splits it: at `\r\n`, `\n` or `\r`.
fn lines(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    let mut rest = Some(text);
    std::iter::from_fn(move || {
        let t = rest?;
        match t.iter().position(|&b| b == b'\n' || b == b'\r') {
            Some(p) => {
                let skip = if t[p] == b'\r' && t.get(p + 1) == Some(&b'\n') { 2 } else { 1 };
                rest = Some(&t[p + skip..]);
                Some(&t[..p])
            }
            None => {
                rest = None;
                Some(t)
            }
        }
    })
}

/// Kotlin's `trim()`: `Char.isWhitespace`, not Rust's notion of white space.
fn trim(t: &[u8]) -> &[u8] {
    std::str::from_utf8(t).map(|s| s.trim_matches(crate::java::kotlin_is_whitespace).as_bytes()).unwrap_or(t)
}

/// detekt's `swallowedTagRegex`, `^@(param|property)\s+\[?([^\s\[\]]+)]?`, on one line: the
/// tag's kind and its subject.
fn swallowed_tag(line: &[u8]) -> Option<Decl<'_>> {
    let (rest, ty) = if let Some(r) = line.strip_prefix(b"@param") {
        (r, DType::Param)
    } else if let Some(r) = line.strip_prefix(b"@property") {
        (r, DType::Property)
    } else {
        return None;
    };
    // Java's `\s`: space, tab, line feed, vertical tab, form feed, carriage return.
    let is_space = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r');
    let ws = rest.iter().take_while(|&&b| is_space(b)).count();
    if ws == 0 {
        return None;
    }
    let mut rest = &rest[ws..];
    if rest.first() == Some(&b'[') {
        // `\[?` gives the bracket back if no name follows it, and then the name cannot start
        // with it either: no match both ways.
        rest = &rest[1..];
    }
    let n = rest.iter().take_while(|&&b| !is_space(b) && b != b'[' && b != b']').count();
    (n > 0).then(|| (&rest[..n], ty))
}

impl Rule {
    /// `getDocDeclarations`: what the doc comment's `@param` and `@property` tags name, in order.
    fn doc_declarations<'a>(&self, f: &KtFile<'a>, doc: usize, out: &mut Vec<Decl<'a>>) {
        kdoc::for_each_tag(f, doc, |tag| {
            if let Some(subject) = tag.subject {
                if kdoc::is_known_tag(tag.name, b"param") {
                    out.push((subject, DType::Param));
                } else if kdoc::is_known_tag(tag.name, b"property") {
                    out.push((subject, DType::Property));
                }
            }
            // `findSwallowedDeclarations`: a line of the tag's text that itself looks like a
            // `@param` or `@property` tag (the lexer did not make it one: it is inside an
            // unclosed code span, or has no leading asterisk) counts as one, unless it is
            // inside a fenced code block.
            let mut fenced = false;
            for line in lines(tag.text).skip(1) {
                let line = std::str::from_utf8(line).map(|s| s.trim_start_matches(crate::java::kotlin_is_whitespace).as_bytes()).unwrap_or(line);
                let line = trim(line.strip_prefix(b"*").unwrap_or(line));
                if line.starts_with(b"```") {
                    fenced = !fenced;
                    continue;
                }
                if fenced {
                    continue;
                }
                if let Some(d) = swallowed_tag(line) {
                    out.push(d);
                }
            }
        });
    }

    /// `getDeclarationsForValueParameters`, for a primary (`primary`) or secondary constructor.
    fn constructor_declarations<'a>(&self, f: &KtFile<'a>, ctor: u32, primary: bool, out: &mut Vec<Decl<'a>>) {
        for p in value_params(f, ctor) {
            let m = modifiers(f, p);
            if m & M_OVERRIDE != 0 {
                continue;
            }
            let Some(name) = f.name(p) else { continue };
            let property = primary && m & M_PRIVATE == 0 && (f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some());
            let ty = if !property {
                DType::Param
            } else if self.allow_param_on_constructor_properties {
                DType::Any
            } else {
                DType::Property
            };
            out.push((name, ty));
        }
    }

    fn type_parameters<'a>(&self, f: &KtFile<'a>, decl: u32, out: &mut Vec<Decl<'a>>) {
        if !self.match_type_parameters {
            return;
        }
        if let Some(list) = f.tree.child(decl, K::TypeParameterList) {
            for tp in f.tree.children(list) {
                if f.tree.k(tp) == K::TypeParameter {
                    if let Some(name) = f.name(tp) {
                        out.push((name, DType::TypedParam));
                    }
                }
            }
        }
    }

    /// `getDeclarationsMismatches`: one message per problem.
    fn mismatches(&self, doc: &[Decl], element: &[Decl], mut report: impl FnMut(String)) {
        let in_element = |d: &Decl| element.iter().any(|e| e.0 == d.0);
        let in_doc = |e: &Decl| doc.iter().any(|d| d.0 == e.0);
        for d in doc.iter().filter(|d| !in_element(d)) {
            report(format!("@{} {} doesn't have corresponding public declaration.", d.1.display(), String::from_utf8_lossy(d.0)));
        }
        if self.exhaustive {
            for e in element.iter().filter(|e| !in_doc(e)) {
                report(format!("Documentation of {} is missing.", String::from_utf8_lossy(e.0)));
            }
        }
        let mut doc_present: Vec<&Decl> = doc.iter().filter(|d| in_element(d)).collect();
        let mut element_present: Vec<&Decl> = element.iter().filter(|e| in_doc(e)).collect();
        if !self.match_declarations_order {
            doc_present.sort_by(|a, b| a.0.cmp(b.0));
            element_present.sort_by(|a, b| a.0.cmp(b.0));
        }
        // `zip` stops at the shorter list.
        let pairs = doc_present.iter().zip(element_present.iter());
        if !pairs.clone().all(|(d, e)| d.0 == e.0) {
            report("Documentation elements order is mismatched with declaration.".to_string());
            return;
        }
        for (d, e) in pairs {
            let matches = e.1 == DType::Any || if d.1 == DType::Param { matches!(e.1, DType::Param | DType::TypedParam) } else { d.1 == e.1 };
            if !matches {
                report(format!(
                    "@{} {} type doesn't match corresponding declaration of type {}.",
                    d.1.display(),
                    String::from_utf8_lossy(d.0),
                    e.1.display()
                ));
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.match_type_parameters = cfg.bool("matchTypeParameters", true);
        self.match_declarations_order = cfg.bool("matchDeclarationsOrder", true);
        self.allow_param_on_constructor_properties = cfg.bool("allowParamOnConstructorProperties", false);
        self.exhaustive = cfg.bool("exhaustive", true);
    }

    // `visitClass` is also called for enum entries (`KtEnumEntry` is a `KtClass`).
    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::EnumEntry, K::SecondaryConstructor, K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(ci) = kdoc::doc_comment(f, n) else { return };
        // Nothing to compare unless the comment has a `@param` or `@property` (the tag names
        // are matched whatever their case).
        let text = kdoc::text(f, ci);
        if !text.windows(2).any(|w| w[0] == b'@' && (w[1] | 0x20) == b'p') {
            return;
        }
        let mut doc: Vec<Decl> = Vec::new();
        self.doc_declarations(f, ci, &mut doc);
        if doc.is_empty() {
            return;
        }

        let tree = f.tree;
        let mut element: Vec<Decl> = Vec::new();
        match tree.k(n) {
            K::Fun => {
                self.type_parameters(f, n, &mut element);
                element.extend(value_params(f, n).filter_map(|p| f.name(p)).map(|name| (name, DType::Param)));
            }
            K::SecondaryConstructor => self.constructor_declarations(f, n, false, &mut element),
            _ => {
                let ctor = tree.child(n, K::PrimaryConstructor);
                if let Some(ctor) = ctor {
                    // A documented name that is an `override` constructor property is ignored.
                    doc.retain(|d| !value_params(f, ctor).any(|p| f.name(p) == Some(d.0) && modifiers(f, p) & M_OVERRIDE != 0));
                    if doc.is_empty() {
                        return;
                    }
                }
                self.type_parameters(f, n, &mut element);
                if let Some(ctor) = ctor {
                    self.constructor_declarations(f, ctor, true, &mut element);
                }
                // Only properties can be documented when the constructor is not part of the
                // public API (or there is none).
                if ctor.map_or(true, |c| modifiers(f, c) & (M_INTERNAL | M_PRIVATE) != 0) {
                    element.retain(|e| e.1 != DType::Param);
                }
            }
        }
        self.mismatches(&doc, &element, |msg| report_at_name(f, n, out, msg));
    }
}

#[cfg(test)]
mod tests {
    /// Differential test against the compiler's own `KDocLexer`: `KDOC_CASES` names a file of
    /// doc comments separated by lines of `\u{1}`, `KDOC_DUMP` the file to write the tokens to.
    #[test]
    fn dump_kdoc_tokens() {
        let (Ok(cases), Ok(dump)) = (std::env::var("KDOC_CASES"), std::env::var("KDOC_DUMP")) else { return };
        let src = std::fs::read(cases).unwrap();
        let mut out = String::new();
        for (i, case) in src.split(|&b| b == 1).enumerate() {
            out.push_str(&format!("# {i}\n"));
            super::kdoc::dump(case, &mut out);
        }
        std::fs::write(dump, out).unwrap();
    }
}
