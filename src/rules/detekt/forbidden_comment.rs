//! detekt `ForbiddenComment` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenComment.kt
//! Default options: {"comments": [{"reason": "Forbidden FIXME todo marker in comment, please fix the problem.", "value": "FIXME:"}, {"reason": "Forbidden STOPSHIP todo marker in comment, please address the problem before shipping the code.", "value": "STOPSHIP:"}, {"reason": "Forbidden TODO todo marker in comment, please do the changes.", "value": "TODO:"}], "allowedPatterns": ""}
//!
//! Every comment is turned into its "content" and each pattern is searched for in it:
//!
//! - a `//` comment: the text after `//` and one space;
//! - a `/* */` comment: detekt's own `getCommentContent` (delimiters, `*` aligners and the common
//!   indentation removed);
//! - a `/** */` comment: not the comment but each of its *sections*, with the Kotlin compiler's
//!   `KDocTag.getContent()`. That is the text before the first `@tag`; a section that begins with
//!   a tag (the ones `@property` and `@constructor` open, or `/**@tag`) is the text of that tag
//!   alone. Text of any other tag is never looked at, so `@param x TODO: …` goes unreported. The
//!   compiler's KDoc lexer and parser are ported below for this.
//!
//! The finding is at the comment, or at the section: the first thing after `/**` that is not
//! white space (the `*` of the second line, usually).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenComment",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_COMMENTS: [(&str, &str); 3] = [
    ("FIXME:", "Forbidden FIXME todo marker in comment, please fix the problem."),
    ("STOPSHIP:", "Forbidden STOPSHIP todo marker in comment, please address the problem before shipping the code."),
    ("TODO:", "Forbidden TODO todo marker in comment, please do the changes."),
];

struct Forbidden {
    value: String,
    matcher: Matcher,
    reason: Option<String>,
}

impl Forbidden {
    fn message(&self) -> String {
        match &self.reason {
            Some(reason) => reason.clone(),
            None => format!("This comment contains '{}' that has been defined as forbidden.", self.value),
        }
    }
}

/// How one of the `comments` patterns is looked for. detekt compiles each as a regular expression
/// with DOT_MATCHES_ALL and MULTILINE and asks `containsMatchIn(content)`.
enum Matcher {
    /// No regex syntax, and none of the characters that making a comment's content can remove
    /// (white space, `*`, `/`): it is in the content of a `//` or `/* */` comment exactly when it
    /// is in the comment as written, and it can be in a KDoc section only if it is in the KDoc.
    Literal(Vec<u8>),
    /// No regex syntax: a plain search of the content.
    Text(String),
    /// A match anywhere in the content.
    Search(Regex),
    /// A match of the whole content: how a pattern anchored with `\A` or `\Z` is run.
    Whole(Regex),
    /// Syntax the regex matcher does not have: it matches nothing.
    Unsupported,
}

impl Matcher {
    fn new(value: &str) -> Matcher {
        if !value.contains(|c| matches!(c, '\\' | '^' | '$' | '.' | '|' | '?' | '*' | '+' | '(' | ')' | '[' | ']' | '{' | '}')) {
            if !value.is_empty() && !value.contains(|c: char| c.is_whitespace() || c == '/' || c.is_control()) {
                return Matcher::Literal(value.as_bytes().to_vec());
            }
            return Matcher::Text(value.to_string());
        }
        compile(value).unwrap_or(Matcher::Unsupported)
    }

    fn matches(&self, content: &str) -> bool {
        match self {
            Matcher::Literal(l) => contains(content.as_bytes(), l),
            Matcher::Text(t) => content.contains(t.as_str()),
            Matcher::Search(r) => r.contains_match(content),
            Matcher::Whole(r) => r.matches(content),
            Matcher::Unsupported => false,
        }
    }
}

/// Compile a pattern as Java would with DOT_MATCHES_ALL and MULTILINE, within what the regex
/// matcher offers, and only where the result is exact:
///
/// - leading flag groups are read here, so that `(?-m)` and `(?-s)` can turn the defaults off;
/// - an `(?i)` further in (detekt's own example is `^\s*(?i)REVIEW\b`) is moved to the front when
///   nothing before it could tell the difference (anchors, `\s`-like classes, no letters);
/// - `\A` at the very start and `\Z` / `\z` at the very end become a whole-content match, since
///   the matcher's own `\A` and `\Z` are line anchors once MULTILINE is on;
/// - a MULTILINE `^` is given a lookahead for one more character: Java's never matches at the
///   very end of the input (so not in empty content either), the matcher's does.
///
/// Anything else it cannot express gives `None`.
fn compile(value: &str) -> Option<Matcher> {
    let (mut ignore_case, mut dot_all, mut multiline) = (false, true, true);
    let mut rest = value;
    // Leading `(?flags)` / `(?flags-flags)` groups.
    while let Some(group) = flag_group(rest) {
        let mut on = true;
        for c in group[2..group.len() - 1].chars() {
            match c {
                '-' => on = false,
                'i' => ignore_case = on,
                's' => dot_all = on,
                'm' => multiline = on,
                _ => return None,
            }
        }
        rest = &rest[group.len()..];
    }
    // A flag group further in: only `(?i)`, outside any group, after nothing a letter case could
    // matter to.
    let mut body = String::with_capacity(rest.len());
    let bytes = rest.as_bytes();
    let (mut i, mut depth, mut class, mut neutral) = (0usize, 0u32, 0u32, true);
    while i < bytes.len() {
        let c = bytes[i];
        if class > 0 && c != b'\\' {
            // Inside a character class nothing here applies; it ends at its `]`.
            match c {
                b'[' => class += 1,
                b']' => class -= 1,
                _ => {}
            }
            let len = std::str::from_utf8(&bytes[i..]).ok().and_then(|s| s.chars().next()).map_or(1, |ch| ch.len_utf8());
            body.push_str(&rest[i..i + len]);
            i += len;
            continue;
        }
        if c == b'\\' {
            // An escape: classes and anchors do not depend on case; `\x41`-like ones may.
            let next = bytes.get(i + 1).copied().unwrap_or(0);
            neutral &= matches!(next, b's' | b'S' | b'd' | b'D' | b'w' | b'W' | b'b' | b'B' | b'A' | b'z' | b'Z' | b't' | b'n' | b'r' | b'f') || next.is_ascii_punctuation();
            let len = 1 + std::str::from_utf8(&bytes[i + 1..]).ok().and_then(|s| s.chars().next()).map_or(0, |ch| ch.len_utf8());
            body.push_str(&rest[i..i + len]);
            i += len;
            continue;
        }
        if c == b'(' {
            if let Some(group) = flag_group(&rest[i..]) {
                if group != "(?i)" || depth != 0 || !neutral {
                    return None;
                }
                ignore_case = true;
                i += group.len();
                continue;
            }
            depth += 1;
        } else if c == b')' {
            depth = depth.saturating_sub(1);
        } else if c == b'[' {
            class = 1;
            neutral = false;
        } else if c.is_ascii_alphabetic() || c >= 0x80 {
            neutral = false;
        } else if c == b'^' && multiline {
            // Java's multiline `^` does not match at the very end of the text, not after a final
            // line break and not in an empty text ("Perl does not match ^ at end of input even
            // after newline"). The matcher's does, so ask for one more character.
            body.push_str("^(?=[\\s\\S])");
            i += 1;
            continue;
        }
        let len = std::str::from_utf8(&bytes[i..]).ok().and_then(|s| s.chars().next()).map_or(1, |ch| ch.len_utf8());
        body.push_str(&rest[i..i + len]);
        i += len;
    }
    // `\A` first, `\Z` / `\z` last; anywhere else they cannot be expressed.
    let mut body = body.as_str();
    let from_start = body.starts_with("\\A");
    if from_start {
        body = &body[2..];
    }
    let to_end = if ends_with_escape(body, 'Z') {
        Some('Z')
    } else if ends_with_escape(body, 'z') {
        Some('z')
    } else {
        None
    };
    if to_end.is_some() {
        body = &body[..body.len() - 2];
    }
    if has_escape(body, &['A', 'Z', 'z']) {
        return None;
    }
    let mut pattern = String::from("(?");
    for (flag, on) in [('i', ignore_case), ('s', dot_all), ('m', multiline)] {
        if on {
            pattern.push(flag);
        }
    }
    if pattern.len() == 2 {
        pattern.clear();
    } else {
        pattern.push(')');
    }
    if !from_start && to_end.is_none() {
        pattern.push_str(body);
        return Regex::new(&pattern).ok().map(Matcher::Search);
    }
    if !from_start {
        pattern.push_str("[\\s\\S]*");
    }
    pattern.push_str("(?:");
    pattern.push_str(body);
    pattern.push(')');
    match to_end {
        // `\Z`: the end, but for a final line terminator.
        Some('Z') => pattern.push_str("(?:\\r\\n|[\\n\\r\\u0085\\u2028\\u2029])?"),
        Some(_) => {}
        None => pattern.push_str("[\\s\\S]*"),
    }
    Regex::new(&pattern).ok().map(Matcher::Whole)
}

/// A `(?flags)` group at the start of a pattern, if it starts with one.
fn flag_group(pattern: &str) -> Option<&str> {
    let rest = pattern.strip_prefix("(?")?;
    let close = rest.find(')')?;
    if close == 0 || !rest[..close].chars().all(|c| c.is_ascii_alphabetic() || c == '-') {
        return None;
    }
    Some(&pattern[..close + 3])
}

/// Whether a pattern ends with the escape `\c` (and not with an escaped backslash and a `c`).
fn ends_with_escape(pattern: &str, c: char) -> bool {
    let b = pattern.as_bytes();
    if b.len() < 2 || b[b.len() - 1] != c as u8 {
        return false;
    }
    let backslashes = b[..b.len() - 1].iter().rev().take_while(|&&x| x == b'\\').count();
    backslashes % 2 == 1
}

/// Whether a pattern has one of the escapes `\c` anywhere.
fn has_escape(pattern: &str, escapes: &[char]) -> bool {
    let mut chars = pattern.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.next() {
                if escapes.contains(&next) {
                    return true;
                }
            }
        }
    }
    false
}

/// `allowedPatterns`: a comment whose content it is found in is not reported at all.
enum Allowed {
    Nothing,
    Pattern(Regex),
}

pub struct Rule {
    comments: Vec<Forbidden>,
    allowed: Allowed,
    /// Every pattern is a `Matcher::Literal`: a comment none of them occurs in needs no work.
    only_literals: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { comments: Vec::new(), allowed: Allowed::Nothing, only_literals: true };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The entries of a `valuesWithReason` option: each a value and, perhaps, the reason given for it.
///
/// `RuleConfig` hands over the values only (`list` reads `- value: x` and drops the `reason:`
/// beside it), so until it can say more every configured entry comes back without its reason and
/// is reported with detekt's message for an entry that has none.
fn values_with_reason(cfg: &RuleConfig, key: &str) -> Vec<(String, Option<String>)> {
    cfg.list(key, &[]).into_iter().map(|value| (value, None)).collect()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let entries = if cfg.has("comments") {
            values_with_reason(cfg, "comments")
        } else {
            DEFAULT_COMMENTS.iter().map(|(value, reason)| (value.to_string(), Some(reason.to_string()))).collect()
        };
        self.comments = entries.into_iter().map(|(value, reason)| Forbidden { matcher: Matcher::new(&value), value, reason }).collect();
        self.only_literals = self.comments.iter().all(|c| matches!(c.matcher, Matcher::Literal(_)));
        let allowed = cfg.str("allowedPatterns", "");
        self.allowed = match Regex::new(&allowed) {
            Ok(pattern) if !allowed.is_empty() => Allowed::Pattern(pattern),
            // Empty: nothing is allowed. Not compilable: nothing can be shown to be allowed.
            _ => Allowed::Nothing,
        };
    }

    fn file(&self, f: &KtFile, out: &mut Sink) {
        if self.comments.is_empty() {
            return;
        }
        for c in f.lexed.comments.iter() {
            let raw = &f.src[c.start as usize..c.end as usize];
            if self.only_literals && !self.comments.iter().any(|p| matches!(&p.matcher, Matcher::Literal(l) if contains(raw, l))) {
                continue;
            }
            self.comment(f, c, raw, out);
        }
    }
}

impl Rule {
    /// A comment that may hold a forbidden pattern.
    fn comment(&self, f: &KtFile, c: &crate::kotlin::Comment, raw: &[u8], out: &mut Sink) {
        let Ok(text) = std::str::from_utf8(raw) else { return };
        // The node the finding is about, for `@Suppress`: found once, when something is reported.
        let mut owner = None;
        match c.kind {
            CommentKind::Line => {
                let content = text.strip_prefix("//").unwrap_or(text);
                let content = content.strip_prefix(' ').unwrap_or(content);
                self.content(f, c, c.start, content, &mut owner, out);
            }
            CommentKind::Block => self.content(f, c, c.start, &block_content(text), &mut owner, out),
            CommentKind::KDoc => {
                for (start, content) in kdoc::sections(text) {
                    self.content(f, c, c.start + start as u32, &content, &mut owner, out);
                }
            }
        }
    }

    /// One finding for each pattern found in a comment's (or a KDoc section's) content.
    fn content(&self, f: &KtFile, c: &crate::kotlin::Comment, off: u32, content: &str, owner: &mut Option<u32>, out: &mut Sink) {
        let mut allowed_checked = false;
        for p in &self.comments {
            if !p.matcher.matches(content) {
                continue;
            }
            if !allowed_checked {
                if let Allowed::Pattern(allowed) = &self.allowed {
                    if allowed.contains_match(content) {
                        return;
                    }
                }
                allowed_checked = true;
            }
            let node = *owner.get_or_insert_with(|| comment_owner(f, c));
            out.at(node, off, p.message());
        }
    }
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    let Some(&first) = needle.first() else { return true };
    let mut from = 0;
    while let Some(p) = hay[from..].iter().position(|&b| b == first) {
        if hay[from + p..].starts_with(needle) {
            return true;
        }
        from += p + 1;
    }
    false
}

// --- the content of a block comment ---------------------------------------------------------

/// Kotlin's `Char.isWhitespace()`.
fn kt_whitespace(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | '\u{1c}'..='\u{20}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

fn kt_blank(s: &str) -> bool {
    s.chars().all(kt_whitespace)
}

/// Kotlin's `lines()`: split at `\r\n`, `\n` or `\r`, keeping a last empty line.
fn kt_lines(s: &str) -> Vec<&str> {
    let b = s.as_bytes();
    let mut lines = Vec::new();
    let (mut start, mut i) = (0, 0);
    while i < b.len() {
        if b[i] == b'\n' || b[i] == b'\r' {
            lines.push(&s[start..i]);
            if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
                i += 1;
            }
            start = i + 1;
        }
        i += 1;
    }
    lines.push(&s[start..]);
    lines
}

/// The byte index of a string's first character that is not white space.
fn indent_end(s: &str) -> Option<usize> {
    s.char_indices().find(|&(_, c)| !kt_whitespace(c)).map(|(i, _)| i)
}

/// Drop a string's first `n` characters.
fn drop_chars(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[i..],
        None => "",
    }
}

/// detekt's `String.getCommentContent()` for a `/* */` comment.
fn block_content(text: &str) -> String {
    let lines = kt_lines(text);
    // `trimIndentIgnoringFirstLine`: Kotlin's `trimIndent()` on all lines but the first. It takes
    // the smallest indentation of the lines that are not blank off every line, and drops the
    // first and the last of them if blank.
    let mut kept: Vec<&str> = vec![lines[0]];
    if text.contains('\n') {
        let rest = &lines[1..];
        let width = |l: &str| l.chars().take_while(|&c| kt_whitespace(c)).count();
        let min = rest.iter().filter(|l| !kt_blank(l)).map(|l| width(l)).min().unwrap_or(0);
        let mut trimmed: Vec<&str> = Vec::with_capacity(rest.len());
        for (i, line) in rest.iter().enumerate() {
            if (i == 0 || i + 1 == rest.len()) && kt_blank(line) {
                continue;
            }
            trimmed.push(drop_chars(line, min));
        }
        // What `trimIndent()` returns is joined to the first line and split into lines again:
        // with nothing left of it there is still one, empty, line.
        if trimmed.is_empty() {
            trimmed.push("");
        }
        kept.extend(trimmed);
    }
    let mut out = String::with_capacity(text.len());
    let mut started = false;
    for line in kept {
        // The starting, aligning and ending markers, and one space beside each.
        let trimmed = line.trim_start_matches(kt_whitespace);
        let line = if let Some(rest) = trimmed.strip_prefix("/*") {
            rest.strip_prefix(' ').unwrap_or(rest)
        } else if trimmed.starts_with('*') && !trimmed.starts_with("*/") {
            let rest = &trimmed[1..];
            rest.strip_prefix(' ').unwrap_or(rest)
        } else {
            line
        };
        let line = match line.strip_suffix("*/") {
            Some(rest) => rest.strip_suffix(' ').unwrap_or(rest),
            None => line,
        };
        // `dropWhile(String::isEmpty)`: the empty lines at the top go.
        if !started && line.is_empty() {
            continue;
        }
        if started {
            out.push('\n');
        }
        started = true;
        out.push_str(line);
    }
    out
}

// --- KDoc: the compiler's lexer, parser and KDocTag.getContent() ----------------------------

mod kdoc {
    use super::{drop_chars, indent_end, kt_blank, kt_lines, kt_whitespace};

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Ty {
        Start,
        End,
        LeadingAsterisk,
        Text,
        CodeBlockText,
        CodeSpanText,
        TagName,
        MarkdownLink,
        MarkdownEscapedChar,
        LPar,
        RPar,
        WhiteSpace,
        BadCharacter,
    }

    impl Ty {
        /// `KDocTokens.CONTENT_TOKENS`.
        fn is_content(self) -> bool {
            matches!(
                self,
                Ty::Text | Ty::CodeBlockText | Ty::CodeSpanText | Ty::TagName | Ty::MarkdownLink | Ty::MarkdownEscapedChar | Ty::LPar | Ty::RPar
            )
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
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

    #[derive(Clone, Copy)]
    struct Tok {
        ty: Ty,
        start: usize,
        end: usize,
    }

    /// `KDocKnownTag`: (name, isReferenceRequired, isSectionStart).
    const KNOWN_TAGS: [(&str, bool, bool); 12] = [
        ("author", false, false),
        ("throws", true, false),
        ("exception", true, false),
        ("param", true, false),
        ("receiver", false, false),
        ("return", false, false),
        ("see", true, false),
        ("since", false, false),
        ("constructor", false, true),
        ("property", true, true),
        ("sample", true, false),
        ("suppress", false, false),
    ];

    /// `KDocKnownTag.findByTagName`, for a tag name with its `@`.
    fn known_tag(name: &str) -> Option<(bool, bool)> {
        let name = name.strip_prefix('@').unwrap_or(name);
        KNOWN_TAGS.iter().find(|(n, _, _)| n.eq_ignore_ascii_case(name)).map(|&(_, reference, section)| (reference, section))
    }

    fn is_space(b: u8) -> bool {
        b == b' ' || b == b'\t' || b == 0x0c
    }

    fn is_line_break(b: u8) -> bool {
        b == b'\r' || b == b'\n'
    }

    fn run(s: &[u8], i: usize, pred: impl Fn(u8) -> bool) -> usize {
        s[i..].iter().take_while(|&&b| pred(b)).count()
    }

    fn char_at(s: &[u8], i: usize) -> (char, usize) {
        let len = match s[i] {
            b if b < 0x80 => 1,
            b if b >= 0xf0 => 4,
            b if b >= 0xe0 => 3,
            _ => 2,
        };
        let end = (i + len).min(s.len());
        let c = std::str::from_utf8(&s[i..end]).ok().and_then(|t| t.chars().next()).unwrap_or('\u{fffd}');
        (c, end - i)
    }

    /// JFlex's `[:jletter:]`: `Character.isJavaIdentifierStart`.
    fn is_jletter(c: char) -> bool {
        c.is_alphabetic() || c == '_' || c == '$' || matches!(c, '\u{a2}'..='\u{a5}' | '\u{20a0}'..='\u{20cf}' | '\u{203f}' | '\u{2040}')
    }

    /// `PLAIN_IDENTIFIER = {LETTER} ({LETTER} | {DIGIT})*`: its length at `i`, or 0.
    fn plain_identifier(s: &[u8], i: usize) -> usize {
        let mut j = i;
        while j < s.len() {
            let (c, len) = char_at(s, j);
            if is_jletter(c) || (j > i && c.is_ascii_digit()) {
                j += len;
            } else {
                break;
            }
        }
        j - i
    }

    /// `IDENTIFIER = {PLAIN_IDENTIFIER} | `[^`\n]+``.
    fn identifier(s: &[u8], i: usize) -> usize {
        if i < s.len() && s[i] == b'`' {
            let inner = run(s, i + 1, |b| b != b'`' && b != b'\n');
            if inner > 0 && s.get(i + 1 + inner) == Some(&b'`') {
                return inner + 2;
            }
            return 0;
        }
        plain_identifier(s, i)
    }

    /// `QUALIFIED_NAME = {IDENTIFIER} ([\.] {IDENTIFIER}?)*`.
    fn qualified_name(s: &[u8], i: usize) -> usize {
        let mut j = i + identifier(s, i);
        if j == i {
            return 0;
        }
        while j < s.len() && s[j] == b'.' {
            j += 1;
            j += identifier(s, j);
        }
        j - i
    }

    /// `CODE_LINK = \[{QUALIFIED_NAME}\]`.
    fn code_link(s: &[u8], i: usize) -> usize {
        if s[i] != b'[' {
            return 0;
        }
        let name = qualified_name(s, i + 1);
        if name > 0 && s.get(i + 1 + name) == Some(&b']') {
            name + 2
        } else {
            0
        }
    }

    /// `CODE_FENCE_START / {LINE_BREAK_CHAR}`: three or more backticks and an info string without
    /// one, or three or more tildes and anything, up to the end of the line.
    fn code_fence_start(s: &[u8], i: usize) -> usize {
        let c = s[i];
        if c != b'`' && c != b'~' {
            return 0;
        }
        let fence = run(s, i, |b| b == c);
        if fence < 3 {
            return 0;
        }
        let info = run(s, i + fence, |b| !is_line_break(b) && (c == b'~' || b != b'`'));
        let end = i + fence + info;
        if end < s.len() && is_line_break(s[end]) {
            end - i
        } else {
            0
        }
    }

    struct Lexer<'a> {
        s: &'a [u8],
        pos: usize,
        state: State,
        /// Line breaks since the last text; white space and leading asterisks do not reset it.
        consecutive_line_breaks: u32,
        code_fence_char: u8,
        code_fence_length: usize,
        /// `lastBlockType == BlockType.Paragraph` (it starts as neither paragraph nor code).
        last_block_is_paragraph: bool,
    }

    impl Lexer<'_> {
        /// The lexer's `yybeginAndUpdate`.
        fn begin(&mut self, state: State) {
            self.consecutive_line_breaks =
                if state == State::LineBeginning || state == State::CodeBlockLineBeginning { self.consecutive_line_breaks + 1 } else { 0 };
            self.state = state;
        }

        fn start_fence(&mut self, c: u8) {
            self.code_fence_char = c;
            self.code_fence_length = run(self.s, self.pos, |b| b == c);
        }

        fn end_fence(&mut self) {
            self.code_fence_char = 0;
            self.code_fence_length = usize::MAX;
        }

        /// The rules shared by LINE_BEGINNING, CONTENTS_BEGINNING and CONTENTS.
        fn contents(&mut self) -> (Ty, usize) {
            let (s, i) = (self.s, self.pos);
            let c = s[i];
            if is_line_break(c) {
                self.begin(State::LineBeginning);
                return (Ty::WhiteSpace, 1);
            }
            if is_space(c) {
                let n = run(s, i, is_space);
                // After the leading asterisk, four spaces or a tab begin an indented code block,
                // unless a paragraph is still going on (no blank line since).
                if self.state == State::ContentsBeginning
                    && (n >= 4 || c == b'\t' || s[i + n - 1] == b'\t')
                    && (!self.last_block_is_paragraph || self.consecutive_line_breaks >= 2)
                {
                    self.state = State::IndentedCodeBlock;
                    self.last_block_is_paragraph = false;
                    return (Ty::CodeBlockText, n);
                }
                if self.state != State::ContentsBeginning {
                    self.state = State::Contents;
                }
                return (Ty::Text, n);
            }
            self.last_block_is_paragraph = true;
            self.begin(State::Contents);
            if c == b'\\' && i + 1 < s.len() && b"!#$%&'()*+,-./:;<=>?@_`{|}~\"^[\\]".contains(&s[i + 1]) {
                return (Ty::MarkdownEscapedChar, 2);
            }
            if c == b'(' {
                return (Ty::LPar, 1);
            }
            if c == b')' {
                return (Ty::RPar, 1);
            }
            if c == b'[' {
                // A link, unless `(` or `[` follows it (or nothing does).
                let link = code_link(s, i);
                if link > 0 && i + link < s.len() && s[i + link] != b'(' && s[i + link] != b'[' {
                    return (Ty::MarkdownLink, link);
                }
            }
            (Ty::Text, char_at(s, i).1)
        }

        /// A closing fence in a fenced code block: backticks or tildes, then only spaces to the
        /// end of the line.
        fn code_fence_end(&mut self) -> Option<(Ty, usize)> {
            let (s, i) = (self.s, self.pos);
            let c = s[i];
            if c != b'`' && c != b'~' {
                return None;
            }
            let n = run(s, i, |b| b == c);
            let after = i + n + run(s, i + n, is_space);
            if s.get(after) != Some(&b'\n') {
                return None;
            }
            if n == self.code_fence_length && c == self.code_fence_char {
                self.end_fence();
                self.begin(State::Contents);
                Some((Ty::Text, n))
            } else {
                Some((Ty::CodeBlockText, n))
            }
        }

        /// The rules shared by the code block states.
        fn code_block(&mut self) -> (Ty, usize) {
            let (s, i) = (self.s, self.pos);
            let c = s[i];
            let indented = self.state == State::IndentedCodeBlock;
            if is_line_break(c) {
                self.begin(if indented { State::LineBeginning } else { State::CodeBlockLineBeginning });
                return (Ty::WhiteSpace, 1);
            }
            if is_space(c) {
                return (Ty::CodeBlockText, run(s, i, is_space));
            }
            self.begin(if indented { State::IndentedCodeBlock } else { State::CodeBlock });
            (Ty::CodeBlockText, char_at(s, i).1)
        }

        fn next(&mut self) -> Option<Tok> {
            let (s, i) = (self.s, self.pos);
            if i >= s.len() {
                return None;
            }
            let c = s[i];
            let stars = if c == b'*' { run(s, i, |b| b == b'*') } else { 0 };
            let (ty, len) = if stars > 0 && s.get(i + stars) == Some(&b'/') {
                // In every state: asterisks and a slash end the comment if nothing follows them,
                // and are text otherwise. It is the longest match wherever it applies.
                (if i + stars + 1 == s.len() { Ty::End } else { Ty::Text }, stars + 1)
            } else {
                match self.state {
                    State::Initial => {
                        if s[i..].starts_with(b"/**") {
                            self.begin(State::ContentsBeginning);
                            (Ty::Start, 3)
                        } else {
                            self.last_block_is_paragraph = true;
                            (Ty::BadCharacter, char_at(s, i).1)
                        }
                    }
                    State::LineBeginning => {
                        if is_space(c) {
                            (Ty::WhiteSpace, run(s, i, is_space))
                        } else if stars > 0 {
                            self.state = State::ContentsBeginning;
                            (Ty::LeadingAsterisk, stars)
                        } else {
                            self.contents()
                        }
                    }
                    State::ContentsBeginning | State::Contents => {
                        let beginning = self.state == State::ContentsBeginning;
                        let tag = if beginning && c == b'@' { plain_identifier(s, i + 1) } else { 0 };
                        let fence = if beginning { code_fence_start(s, i) } else { 0 };
                        if tag > 0 {
                            self.last_block_is_paragraph = true;
                            let reference = known_tag(std::str::from_utf8(&s[i..i + 1 + tag]).unwrap_or("")).map_or(false, |t| t.0);
                            self.begin(if reference { State::TagBeginning } else { State::TagTextBeginning });
                            (Ty::TagName, 1 + tag)
                        } else if fence > 0 {
                            self.last_block_is_paragraph = false;
                            self.start_fence(c);
                            self.begin(State::CodeBlockLineBeginning);
                            (Ty::Text, fence)
                        } else if c == b'`' {
                            self.start_fence(c);
                            self.begin(State::CodeSpanContents);
                            (Ty::Text, self.code_fence_length)
                        } else {
                            self.contents()
                        }
                    }
                    State::TagBeginning | State::TagTextBeginning => {
                        let subject = self.state == State::TagBeginning;
                        if is_line_break(c) {
                            self.begin(State::LineBeginning);
                            (Ty::WhiteSpace, 1)
                        } else if is_space(c) {
                            (Ty::WhiteSpace, run(s, i, is_space))
                        } else {
                            // `@param name`, `@return[x]`: the subject is lexed as a link.
                            let link = if c == b'[' { code_link(s, i) } else { 0 };
                            let link = if link == 0 && subject { qualified_name(s, i) } else { link };
                            if link > 0 {
                                self.begin(if subject { State::TagTextBeginning } else { State::Contents });
                                (Ty::MarkdownLink, link)
                            } else {
                                self.begin(State::Contents);
                                (Ty::Text, char_at(s, i).1)
                            }
                        }
                    }
                    State::CodeSpanContents => {
                        if is_line_break(c) {
                            self.begin(State::CodeSpanLineBeginning);
                            (Ty::WhiteSpace, 1)
                        } else if c == b'`' {
                            let n = run(s, i, |b| b == b'`');
                            if n == self.code_fence_length && c == self.code_fence_char {
                                self.end_fence();
                                self.begin(State::Contents);
                                (Ty::Text, n)
                            } else {
                                (Ty::CodeSpanText, n)
                            }
                        } else {
                            (Ty::CodeSpanText, char_at(s, i).1)
                        }
                    }
                    State::CodeSpanLineBeginning => {
                        if is_space(c) {
                            (Ty::WhiteSpace, run(s, i, is_space))
                        } else if stars > 0 {
                            self.begin(State::CodeSpanContents);
                            (Ty::LeadingAsterisk, stars)
                        } else {
                            // A code span's next line that does not start with an asterisk: no rule
                            // of this state takes it, and the state does not change.
                            self.last_block_is_paragraph = true;
                            (Ty::BadCharacter, char_at(s, i).1)
                        }
                    }
                    State::CodeBlockLineBeginning => {
                        if is_space(c) {
                            (Ty::WhiteSpace, run(s, i, is_space))
                        } else if stars > 0 {
                            self.state = State::CodeBlockContentsBeginning;
                            (Ty::LeadingAsterisk, stars)
                        } else if let Some(t) = self.code_fence_end() {
                            t
                        } else {
                            self.code_block()
                        }
                    }
                    State::CodeBlockContentsBeginning => match self.code_fence_end() {
                        Some(t) => t,
                        None => self.code_block(),
                    },
                    State::CodeBlock | State::IndentedCodeBlock => self.code_block(),
                }
            };
            self.pos = i + len;
            Some(Tok { ty, start: i, end: i + len })
        }
    }

    /// The tokens of a KDoc comment as `KDocLexer` gives them: the lexer's, with runs of text, of
    /// code and of white space merged.
    fn tokens(text: &str) -> Vec<Tok> {
        let s = text.as_bytes();
        let mut lexer = Lexer {
            s,
            pos: 0,
            state: State::Initial,
            consecutive_line_breaks: 0,
            code_fence_char: 0,
            code_fence_length: usize::MAX,
            last_block_is_paragraph: false,
        };
        let mut raw: Vec<Tok> = Vec::new();
        while let Some(t) = lexer.next() {
            raw.push(t);
        }
        let mut out: Vec<Tok> = Vec::with_capacity(raw.len());
        let mut i = 0;
        while i < raw.len() {
            let mut t = raw[i];
            i += 1;
            let is_fence = |t: &Tok| {
                let text = &s[t.start..t.end];
                text.len() >= 3 && (text.iter().all(|&b| b == b'`') || text.iter().all(|&b| b == b'~'))
            };
            if t.ty == Ty::CodeBlockText && i < raw.len() && raw[i].ty == Ty::Text && is_fence(&raw[i]) {
                // Code block text right before the closing fence (the fence's indentation) is not
                // code: the two make one text token, and nothing more is merged into it.
                t.ty = Ty::Text;
                t.end = raw[i].end;
                i += 1;
            } else if matches!(t.ty, Ty::CodeBlockText | Ty::CodeSpanText | Ty::Text | Ty::WhiteSpace) {
                while i < raw.len() && raw[i].ty == t.ty {
                    t.end = raw[i].end;
                    i += 1;
                }
            }
            out.push(t);
        }
        out
    }

    /// `KDocTag.getContent()` over a tag's or a section's child tokens.
    fn content(text: &str, toks: &[Tok]) -> String {
        let mut builder = String::new();
        let mut code = String::new();
        let mut in_code = false;
        let (mut content_started, mut after_asterisk, mut indented_code_block) = (false, false, false);
        for t in toks {
            let node = &text[t.start..t.end];
            let is_indented = node.starts_with("    ") || node.starts_with('\t');
            if t.ty == Ty::CodeBlockText {
                indented_code_block = (!in_code || indented_code_block) && is_indented;
                in_code = true;
            } else if t.ty.is_content() {
                if in_code {
                    builder.push_str(&trim_common_indent(&code, indented_code_block));
                    code.clear();
                    in_code = false;
                }
                indented_code_block = false;
            }
            let target = if in_code { &mut code } else { &mut builder };
            if t.ty.is_content() {
                let trim = (!content_started || after_asterisk) && !(in_code || is_indented);
                target.push_str(if trim { node.trim_start_matches(kt_whitespace) } else { node });
                content_started = true;
                after_asterisk = false;
            }
            if t.ty == Ty::LeadingAsterisk {
                after_asterisk = true;
            }
            if t.ty == Ty::WhiteSpace && content_started {
                for _ in node.bytes().filter(|&b| b == b'\n') {
                    target.push('\n');
                }
            }
        }
        if in_code {
            builder.push_str(&trim_common_indent(&code, indented_code_block));
        }
        builder.truncate(builder.trim_end_matches([' ', '\t']).len());
        builder
    }

    /// `KDocTag.trimCommonIndent`.
    fn trim_common_indent(code: &str, prepend_four_spaces: bool) -> String {
        let lines = kt_lines(code);
        let min = lines.iter().filter(|l| !kt_blank(l)).filter_map(|l| indent_end(l).map(|end| l[..end].chars().count())).min().unwrap_or(0);
        let mut out = String::with_capacity(code.len());
        for (i, line) in lines.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            if !kt_blank(line) {
                if prepend_four_spaces {
                    out.push_str("    ");
                }
                out.push_str(drop_chars(line, min));
            }
        }
        out
    }

    /// The sections of a KDoc comment, as `KDocParser` cuts them: where each starts in the
    /// comment, and its `getContent()`.
    pub(super) fn sections(text: &str) -> Vec<(usize, String)> {
        let toks = tokens(text);
        let n = toks.len();
        // The parser does not see white space.
        let skip = |mut i: usize| {
            while i < n && toks[i].ty == Ty::WhiteSpace {
                i += 1;
            }
            i
        };
        // An element ends before the white space that precedes what follows it.
        let trim = |start: usize, mut end: usize| {
            while end > start && toks[end - 1].ty == Ty::WhiteSpace {
                end -= 1;
            }
            end
        };
        let mut out = Vec::new();
        // A section from token `start` up to token `end`; `tag` is its first tag, if it has one.
        let mut close = |start: usize, end: usize, tag: Option<(usize, usize)>| {
            let offset = if start < n { toks[start].start } else { text.len() };
            let end = trim(start, end);
            let body = match tag {
                // The section begins with a tag: its content is that tag's, after the tag's name
                // and, for a tag that names something, the name.
                Some((tag_start, tag_end)) if tag_start == start => {
                    let mut from = tag_start + 1;
                    while from < tag_end && toks[from].ty == Ty::WhiteSpace {
                        from += 1;
                    }
                    let reference = known_tag(&text[toks[tag_start].start..toks[tag_start].end]).map_or(false, |t| t.0);
                    if reference && from < tag_end && toks[from].ty == Ty::MarkdownLink {
                        from += 1;
                    }
                    content(text, &toks[from..tag_end])
                }
                // Otherwise it is the section's own text, which stops at its first tag.
                Some((tag_start, _)) => content(text, &toks[start..tag_start]),
                None => content(text, &toks[start..end]),
            };
            out.push((offset, body));
        };
        let mut p = skip(if n > 0 && toks[0].ty == Ty::Start { 1 } else { 0 });
        let mut section = Some(p);
        let mut first_tag: Option<(usize, usize)> = None;
        while p < n {
            match toks[p].ty {
                Ty::TagName => {
                    if known_tag(&text[toks[p].start..toks[p].end]).map_or(false, |t| t.1) {
                        if let Some(start) = section {
                            close(start, p, first_tag);
                        }
                        section = Some(p);
                        first_tag = None;
                    }
                    let tag_start = p;
                    p = skip(p + 1);
                    // A tag runs to the end of the comment, or to a line that begins another.
                    while p < n {
                        if toks[p].ty == Ty::End {
                            break;
                        }
                        if toks[p].ty == Ty::LeadingAsterisk {
                            let mut q = skip(p + 1);
                            if q < n && toks[q].ty == Ty::Text {
                                q = skip(q + 1);
                            }
                            if q < n && toks[q].ty == Ty::TagName {
                                break;
                            }
                        }
                        p = skip(p + 1);
                    }
                    if first_tag.is_none() {
                        first_tag = Some((tag_start, trim(tag_start, p)));
                    }
                }
                Ty::End => {
                    if let Some(start) = section.take() {
                        close(start, p, first_tag);
                    }
                    p = skip(p + 1);
                }
                _ => p = skip(p + 1),
            }
        }
        if let Some(start) = section {
            close(start, n, first_tag);
        }
        out
    }
}

// --- which declaration a comment belongs to -------------------------------------------------

/// Which comments the Kotlin parser makes part of the declaration that follows them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Binds {
    Nothing,
    /// The nearest doc comment, and what lies between it and the declaration.
    Doc,
    /// That, or else the plain comments directly above.
    Plain,
}

/// The binder the parser gives a node (`closeDeclarationWithCommentBinders`): declarations at top
/// level, in a class body and in a block, enum entries and property accessors take plain comments;
/// local variables and parameters take doc comments only; a lambda's or a `for`'s parameters and
/// an object literal take nothing.
fn binder(f: &KtFile, n: u32) -> Binds {
    let tree = f.tree;
    let parent = tree.parent_of(n).map(|p| tree.k(p));
    match tree.k(n) {
        K::Fun | K::Class | K::TypeAlias | K::SecondaryConstructor | K::ClassInitializer | K::EnumEntry | K::PropertyAccessor => Binds::Plain,
        K::ObjectDeclaration if parent != Some(K::ObjectLiteral) => Binds::Plain,
        K::Property if is_local(f, n) => Binds::Doc,
        K::Property => Binds::Plain,
        K::DestructuringDeclaration if !matches!(parent, Some(K::ValueParameter) | Some(K::For)) => Binds::Doc,
        K::ValueParameter if parent == Some(K::ValueParameterList) => {
            let owner = tree.parent_of(n).and_then(|l| tree.parent_of(l)).map(|o| tree.k(o));
            if matches!(owner, Some(K::FunctionLiteral) | Some(K::PropertyAccessor)) {
                Binds::Nothing
            } else {
                Binds::Doc
            }
        }
        _ => Binds::Nothing,
    }
}

/// The innermost node that has token `t` among its tokens.
fn innermost_at(f: &KtFile, t: u32) -> u32 {
    let tree = f.tree;
    let mut n = (tree.tok_start.partition_point(|&s| s <= t) as u32).saturating_sub(1);
    while tree.tok_end[n as usize] <= t {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => return n,
        }
    }
    n
}

/// The declaration that the `,` or `;` at token `t` is the last token of in the compiler's tree.
///
/// The Kotlin parser makes the separator part of what it ends: an enum entry takes its `,` or `;`,
/// and a function without a block body, a type alias and a property that is not a local variable
/// take a `;` (even one on the next line). lintel's nodes stop before it.
fn terminated_at(f: &KtFile, t: u32) -> Option<u32> {
    let tree = f.tree;
    let semicolon = match f.tok(t).kind {
        T::Semi => true,
        T::Comma => false,
        _ => return None,
    };
    if t == 0 {
        return None;
    }
    let mut n = innermost_at(f, t - 1);
    while tree.tok_end[n as usize] == t {
        let takes = match tree.k(n) {
            K::EnumEntry => true,
            K::TypeAlias => semicolon,
            K::Property => semicolon && !is_local(f, n),
            K::Fun => semicolon && tree.child(n, K::Block).is_none(),
            K::PropertyAccessor => semicolon && tree.child(n, K::Block).is_none() && tree.child(n, K::ValueParameterList).is_some(),
            _ => false,
        };
        if takes {
            return Some(n);
        }
        n = tree.parent_of(n)?;
    }
    None
}

/// The innermost declaration that ends with token `t` and takes the comments trailing it.
fn trailing_binder_at(f: &KtFile, t: u32) -> Option<u32> {
    let tree = f.tree;
    if let Some(decl) = terminated_at(f, t) {
        return Some(decl);
    }
    let mut n = innermost_at(f, t);
    while tree.tok_end[n as usize] == t + 1 {
        if binder(f, n) != Binds::Nothing {
            return Some(n);
        }
        n = tree.parent_of(n)?;
    }
    None
}

/// Where the comments end that `TrailingCommentsBinder` gives the declaration ending at offset
/// `from`: the plain comments after it on its line (a doc comment or a line break stops it).
fn trailing_end(f: &KtFile, from: u32, limit: u32) -> u32 {
    let comments = &f.lexed.comments;
    let mut end = from;
    for c in &comments[comments.partition_point(|c| c.start < from)..] {
        if c.start >= limit || c.kind == CommentKind::KDoc || f.src[end as usize..c.start as usize].contains(&b'\n') {
            break;
        }
        end = c.end;
    }
    end
}

/// Where a node starts in the Kotlin compiler's tree: at the comments its parser binds to it.
///
/// This is `PrecedingCommentsBinder` / `PrecedingDocCommentsBinder` as the PSI builder applies
/// them. The comments on offer are those between the node and whatever comes before it, less the
/// ones trailing a declaration that ends there. The nearest doc comment among them is bound, with
/// everything after it. Failing that, and for a declaration that takes plain comments, a comment
/// is bound if a line break comes before it or if it sits right against the code before it, and
/// then so is everything after it; a blank line ends the search. Nothing at all is on offer when
/// an enclosing element starts at the same token (a function that is a call's argument, say):
/// that element's edge is placed first and takes no comments. A lambda's body is the exception: it
/// takes every comment before its first statement, and the statement may then bind them.
pub(super) fn bound_start(f: &KtFile, n: u32) -> u32 {
    let tree = f.tree;
    let first = f.span(n).0;
    let binds = binder(f, n);
    if binds == Binds::Nothing {
        return first;
    }
    let t = tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    if hi == 0 || comments[hi - 1].start < prev_end {
        return first;
    }
    let mut from = prev_end;
    match tree.parent_of(n) {
        Some(p) if tree.tok_start[p as usize] == t && tree.k(p) != K::File => {
            if tree.k(p) != K::Block || tree.parent_of(p).map(|g| tree.k(g)) != Some(K::FunctionLiteral) {
                return first;
            }
            // The lambda's body begins at the first comment; that comment is then the first thing
            // on offer, as if it sat right against the code before it.
            from = comments[comments[..hi].partition_point(|c| c.start < prev_end)].start;
        }
        _ => {
            if t > 0 && trailing_binder_at(f, t - 1).is_some() {
                from = trailing_end(f, prev_end, first);
            }
        }
    }
    let lo = comments[..hi].partition_point(|c| c.start < from);
    let between = &comments[lo..hi];
    if let Some(doc) = between.iter().rev().find(|c| c.kind == CommentKind::KDoc) {
        return doc.start;
    }
    if binds != Binds::Plain {
        return first;
    }
    let mut start = first;
    let mut next = first;
    for (i, c) in between.iter().enumerate().rev() {
        if f.src[c.end as usize..next as usize].iter().filter(|&&b| b == b'\n').count() > 1 {
            break;
        }
        let before = &f.src[if i == 0 { from } else { between[i - 1].end } as usize..c.start as usize];
        if (i == 0 && before.is_empty()) || before.contains(&b'\n') {
            start = c.start;
        }
        next = c.start;
    }
    start
}

/// The node a comment is inside in the compiler's tree, for `@Suppress`: a declaration it trails
/// on its line, a declaration it is bound to from above, or else the innermost node around it.
fn comment_owner(f: &KtFile, c: &crate::kotlin::Comment) -> u32 {
    let tree = f.tree;
    let toks = f.toks();
    let next = toks.partition_point(|t| t.start < c.end) as u32;
    if next == 0 && toks.is_empty() {
        return 0;
    }
    if next > 0 {
        // Trailing the declaration that ends right before it?
        let prev_end = toks[next as usize - 1].end;
        if c.kind != CommentKind::KDoc {
            if let Some(decl) = trailing_binder_at(f, next - 1) {
                if trailing_end(f, prev_end, c.end) >= c.end {
                    return decl;
                }
            }
        }
    }
    // Bound to a declaration that starts right after it? The nodes that start at the next token
    // are one inside the other; only the outermost can have comments bound to it.
    let mut n = tree.tok_start.partition_point(|&s| s < next) as u32;
    while n < tree.len() && tree.tok_start[n as usize] == next {
        if tree.tok_end[n as usize] > next && bound_start(f, n) <= c.start {
            return n;
        }
        n += 1;
    }
    // Otherwise the innermost node that holds the tokens on both sides of it.
    if next == 0 {
        return 0;
    }
    // (Before the `,` or `;` that ends a declaration it is inside that declaration.)
    if let Some(decl) = terminated_at(f, next) {
        return decl;
    }
    let mut n = innermost_at(f, next - 1);
    while tree.tok_end[n as usize] <= next {
        match tree.parent_of(n) {
            Some(p) => n = p,
            None => break,
        }
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_comment_content() {
        // detekt's own table (ForbiddenCommentSpec, `comment getContent`).
        let cases: &[(&str, &str)] = &[
            ("/* comment */", "comment"),
            ("/*  comment  */", " comment "),
            ("/* */", ""),
            ("/*  */", ""),
            ("/*comment*/", "comment"),
            ("/*** comment ***/", "** comment **"),
            ("/*\n* good\n* good\n*/", "good\ngood\n"),
            ("/*\n*bad\n* good\n*/", "bad\ngood\n"),
            ("/*\n*bad\n*   good\n*/", "bad\n  good\n"),
            ("/*\ncomment\n* a\n* b\n* c*/", "comment\na\nb\nc"),
            ("/*comment\n* a\n* b\n* c*/", "comment\na\nb\nc"),
            ("/*  comment\n* a\n* b\n* c  */", " comment\na\nb\nc "),
            ("/*\n * good\n * good\n */", "good\ngood\n"),
            ("/*\n *bad\n * good\n */", "bad\ngood\n"),
            ("/*\n *bad\n *   good\n */", "bad\n  good\n"),
            ("/*\n   comment\n * a\n * b\n * c*/", "  comment\na\nb\nc"),
            ("/*comment\n * a\n * b\n * c*/", "comment\na\nb\nc"),
            ("/*\na\nb\nc\n*/", "a\nb\nc\n"),
            ("/*\na\nb\n\nc\n*/", "a\nb\n\nc\n"),
            ("/*\n\n\n*/", ""),
            ("/*\n\na\n\n*/", "a\n\n"),
            ("/*\n\n\n */", ""),
            ("/*\n\n  a\n\n */", " a\n\n"),
            (" /*\na\n  b\n    c\n  */", "a\n  b\n    c\n "),
            ("/*\n\n * a\n\n */", "a\n\n"),
            ("/*\n * foo\n * bar\n * baz\n*/", "foo\nbar\nbaz\n"),
            ("/*\n * foo\n* bar\n * baz\n */", "foo\nbar\nbaz\n"),
            ("  /*\n\na\n b\n  c\n   d\n   *e\n   * f\n   *  g\n     * h\n    *   i\n   */", "a\n b\n  c\n   d\ne\nf\n g\nh\n  i\n  "),
        ];
        for (comment, content) in cases {
            assert_eq!(block_content(comment), *content, "{comment:?}");
        }
    }

    fn sections(text: &str) -> Vec<(usize, String)> {
        kdoc::sections(text)
    }

    #[test]
    fn kdoc_sections() {
        assert_eq!(sections("/** TODO: x */"), vec![(3, "TODO: x".to_string())]);
        assert_eq!(sections("/**\n * TODO: x\n */"), vec![(5, "TODO: x".to_string())]);
        assert_eq!(sections("/**\n * Summary.\n * @param x TODO: y\n */"), vec![(5, "Summary.\n".to_string())]);
        assert_eq!(sections("/**\n * A.\n * @property x TODO: y\n * more\n */"), vec![(5, "A.\n".to_string()), (13, "TODO: y\nmore".to_string())]);
        assert_eq!(sections("/**@author TODO: me */"), vec![(3, "TODO: me".to_string())]);
        assert_eq!(sections("/***/"), vec![(3, String::new())]);
    }

    #[test]
    fn patterns() {
        let m = |p: &str, t: &str| Matcher::new(p).matches(t);
        assert!(m("TODO:", "a TODO: b"));
        assert!(m("^(?i)REVIEW\\b", "review foo") && !m("^(?i)REVIEW\\b", "a preview"));
        assert!(m("^baz", "foo bar\nbaz qux") && !m("(?-m)^baz", "foo bar\nbaz qux"));
        assert!(m("bar$", "foo bar\nbaz qux") && !m("(?-m)bar$", "foo bar\nbaz qux"));
        assert!(m("\\Afoo", "foo bar\nbaz qux") && !m("\\Abaz", "foo bar\nbaz qux"));
        assert!(m("qux\\Z", "foo bar\nbaz qux") && !m("bar\\Z", "foo bar\nbaz qux"));
        assert!(m("^foo.*qux$", "foo bar\nbaz qux") && !m("(?-s)^foo.*qux$", "foo bar\nbaz qux"));
        assert!(!m("^$", "") && !m("^$", "a\n") && m("^$", "a\n\nb") && m("(?-m)^$", ""));
        assert!(m("[^a]$", "ab") && !m("[^b]$", "ab"));
    }
}
