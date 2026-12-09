//! Regular expressions as `java.util.regex` has them: detekt's and lint's options that are
//! patterns are compiled by `Pattern.compile` and run with `Matcher.matches` / `find`, so a rule
//! that runs one here must get Java's answer, quirks included.
//!
//! The parser is a port of `java.util.regex.Pattern`'s own (JDK 21): the same recursive descent
//! over code points, the same errors, the same `\Q…\E` rewriting, the same flag scoping (an inline
//! `(?i)` lasts to the end of the group it is written in, `(?i:…)` to its own end), the same
//! character-class algebra (`[a[b]]`, `&&`, `^` only first). The matcher backtracks as Java's does:
//! leftmost match, alternatives in order, greedy / lazy / possessive quantifiers, atomic groups,
//! lookahead and lookbehind (with Java's `TreeInfo` length arithmetic, overflow included),
//! backreferences (also case-insensitive), captures restored on backtracking, and Java's rule that
//! an iteration that matches nothing ends the loop. Where Java runs an iteration of a quantified
//! atom as a single first match (`Ques`, `Curly`, `GroupCurly`: any atom but a group whose body
//! Java's `study` finds non-deterministic), so does this one; it is visible only with `\R`.
//!
//! Semantics as Java's, by default: `.` excludes `\n \r \u0085    ` (only `\n` under
//! `(?d)`); `^` and `$`, `\A \Z \z \G`, multiline anchors with Java's line terminators (`\r\n` is
//! one; `(?m)^` never matches at the very end); `\w \d \s \b` are ASCII unless `(?U)` (`\b` also
//! sees a non-spacing mark after a letter or digit as part of the word); case-insensitivity is
//! ASCII-only unless `(?u)`, and then uses Java's simple case mappings; `\p{…}` has Java's
//! categories (`Lu`, `L`, `IsL`, `gc=Lu`, …), POSIX classes (`Alpha`, `Punct`: ASCII unless
//! `(?U)`), binary properties (`IsAlphabetic`, `IsWhite_Space`, …), `java…` methods, scripts
//! (`IsLatin`, `IsLatn`, `sc=Grek`, `script=…`: `UnicodeScript.forName`, tried after the
//! properties and categories) and blocks (`InGreek`, `InBasic Latin`, `blk=GreekAndCoptic`,
//! `block=…`: `UnicodeBlock.forName`'s names, historical ones included), all from JDK 21's
//! `Character` tables. As in Java, scripts and blocks ignore case-insensitivity. Flags:
//! `i m s d u x U` inline, and `with_flags` for Java's `Pattern.compile(p, flags)` (with `LITERAL`).
//!
//! Not supported, and `Regex::new` says so with an error rather than guess: `\p{IsEmoji…}`,
//! `\p{IsIdeographic}`, `\p{javaIdeographic}`, `\p{javaMirrored}`, `\p{javaUnicodeIdentifier…}`,
//! `\X`, `\b{g}`, `\N{name}`, `CANON_EQ` / `(?c)`, and backreferences in a pattern with more than
//! 63 groups.
//!
//! Matching allocates nothing: it reads the `&str`'s bytes in place (positions are byte offsets),
//! decodes UTF-8 as it goes, and keeps captures, when a backreference needs them, in a small array
//! on the stack. It recurses once per node of the pattern and once per iteration of a quantified
//! group (a quantified single character is a loop), as Java does.
//!
//! Known differences, all with input that is not text a rule sees: Java may start a match, or a
//! lookbehind, between the two halves of a surrogate pair, and a pattern can name a lone surrogate
//! (`\uD83D`), which can only match such a half; here text is whole characters. Lookbehind
//! lengths are counted in characters where Java counts UTF-16 units.

use std::cell::Cell;

/// `java.util.regex.Pattern`'s flags, for `Regex::with_flags`.
pub mod flags {
    pub const UNIX_LINES: u32 = 0x01;
    pub const CASE_INSENSITIVE: u32 = 0x02;
    pub const COMMENTS: u32 = 0x04;
    pub const MULTILINE: u32 = 0x08;
    pub const LITERAL: u32 = 0x10;
    pub const DOTALL: u32 = 0x20;
    pub const UNICODE_CASE: u32 = 0x40;
    pub const CANON_EQ: u32 = 0x80;
    pub const UNICODE_CHARACTER_CLASS: u32 = 0x100;
}
use flags::*;

/// Java's `MAX_REPS`: the `max` of an unbounded quantifier.
const MAX_REPS: u32 = 0x7FFF_FFFF;
/// A capture slot that has not matched.
const NONE: usize = usize::MAX;
/// Groups whose captures a backreference can read (the stack array's size).
const MAX_CAPTURE_GROUPS: usize = 64;
/// Memo words kept on the stack: 4096 position bits across the top loops.
const MEMO_STACK_WORDS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Greedy,
    Lazy,
    Possessive,
}

/// What one character must be: Java's `CharPredicate`s.
#[derive(Debug, Clone)]
enum Pred {
    Single(u32),
    /// ASCII case-insensitive: either case.
    SingleI(u32, u32),
    /// Unicode case-insensitive: the character is this one, or folds to it.
    SingleU(u32),
    Range(u32, u32),
    CIRange(u32, u32),
    CIRangeU(u32, u32),
    /// A `BitClass` of the class being compiled (characters below 256), by index; Java mutates
    /// one while parsing a class, so it is shared, not copied.
    Bits(u32),
    /// A mask of general categories (`1 << Character.getType`).
    Cat(u32),
    /// A mask of `java.util.regex.ASCII` types, for characters below 128.
    Ctype(u32),
    Fn(fn(char) -> bool),
    /// `UnicodeScript.of(ch) == script` (`\p{IsLatin}`, `\p{sc=Latn}`).
    Script(crate::java::UnicodeScript),
    /// `UnicodeBlock.of(ch) == block` (`\p{InGreek}`, `\p{blk=Greek}`).
    Block(crate::java::UnicodeBlock),
    Not(Box<Pred>),
    Or(Box<Pred>, Box<Pred>),
    And(Box<Pred>, Box<Pred>),
    /// A compiled predicate: its answers for ASCII as bits, the rest for the others.
    Fast([u64; 2], Box<Pred>),
}

#[derive(Debug, Clone)]
enum Node {
    Char(Pred),
    Slice(Vec<Pred>),
    /// `^` without MULTILINE, `\A`.
    Begin,
    /// `\z`.
    End,
    /// `$` and `\Z` (`multiline` false); `unix`: UNIX_LINES.
    Dollar {
        multiline: bool,
        unix: bool,
    },
    /// `^` with MULTILINE.
    Caret {
        unix: bool,
    },
    /// `\G`.
    LastMatch,
    /// `\b` (`both`) or `\B`; `unicode`: UNICODE_CHARACTER_CLASS.
    Bound {
        both: bool,
        unicode: bool,
    },
    /// `\R`.
    LineEnding,
    /// A group; `cap` is its number, 0 for a non-capturing one.
    Group {
        alts: Vec<Vec<Node>>,
        cap: u32,
    },
    /// `(?>…)`.
    Atomic(Vec<Vec<Node>>),
    Look {
        behind: bool,
        negative: bool,
        alts: Vec<Vec<Node>>,
        rmin: i32,
        rmax: i32,
    },
    /// `atomic`: each iteration is the atom's first match (Java's `Ques`, `Curly`, `GroupCurly`),
    /// not a point to backtrack into (`Loop`, `Branch`).
    Repeat {
        node: Box<Node>,
        min: u32,
        max: u32,
        kind: Kind,
        atomic: bool,
        /// A greedy unbounded loop at the top (Java's "top closure node"): failed positions are
        /// remembered, so that `(a*)*b` is not exponential. 1-based index; 0 for none.
        memo: u32,
    },
    /// `ci`: 0 exact, 1 ASCII case-insensitive, 2 Unicode case-insensitive.
    BackRef {
        group: u32,
        ci: u8,
    },
}

/// A compiled pattern.
#[derive(Debug, Clone)]
pub struct Regex {
    alts: Vec<Vec<Node>>,
    bits: Vec<[u64; 4]>,
    /// Whether any backreference reads captures (only then are they recorded).
    backrefs: bool,
    /// Capturing groups, plus one (Java's `capturingGroupCount`).
    groups: u32,
    /// The pattern starts with `^`/`\A`: a search tries only the start.
    anchored: bool,
    /// The first character of any match, when it is one ASCII byte.
    first_byte: Option<u8>,
    /// Loops with a memo of failed positions.
    loops: u32,
}

impl Regex {
    /// `Pattern.compile(pattern)`.
    pub fn new(pattern: &str) -> Result<Regex, String> {
        Regex::with_flags(pattern, 0)
    }

    /// `Pattern.compile(pattern, flags)`, with `flags::*`.
    pub fn with_flags(pattern: &str, mut flags: u32) -> Result<Regex, String> {
        if flags & CANON_EQ != 0 {
            return Err(format!("CANON_EQ is not supported in pattern `{pattern}`"));
        }
        if flags & UNICODE_CHARACTER_CLASS != 0 {
            flags |= UNICODE_CASE;
        }
        let mut p = Parser::new(pattern, flags);
        let alts = p.compile()?;
        if p.backrefs && p.groups as usize > MAX_CAPTURE_GROUPS {
            return Err(format!("backreferences in a pattern with more than {} groups are not supported: `{pattern}`", MAX_CAPTURE_GROUPS - 1));
        }
        let (anchored, first_byte) = match alts.as_slice() {
            [seq] => match seq.first() {
                Some(Node::Begin) => (true, None),
                Some(Node::Char(Pred::Single(c))) if *c < 0x80 => (false, Some(*c as u8)),
                Some(Node::Slice(s)) => match s.first() {
                    Some(Pred::Single(c)) if *c < 0x80 => (false, Some(*c as u8)),
                    _ => (false, None),
                },
                _ => (false, None),
            },
            _ => (false, None),
        };
        let mut alts = alts;
        // Java remembers failed positions only for top loops, and not at all in a pattern with a
        // backreference.
        let top: Vec<u32> = if p.backrefs { Vec::new() } else { p.tcn.clone() };
        for seq in &mut alts {
            speed_up(seq, &p.bits);
            number_loops(seq, &top);
        }
        Ok(Regex { alts, bits: p.bits, backrefs: p.backrefs, groups: p.groups, anchored, first_byte, loops: top.len() as u32 })
    }

    /// Whether the whole text matches (`Matcher.matches`, Kotlin's `Regex.matches`).
    pub fn matches(&self, text: &str) -> bool {
        let t = text.as_bytes();
        self.with_state(t.len(), |caps, memo, words| {
            let m = M { re: self, t, caps, memo, words, last: 0 };
            m.alts(&self.alts, 0, &mut |e| e == t.len())
        })
    }

    /// Whether any part of the text matches (`Matcher.find`, Kotlin's `Regex.containsMatchIn`).
    pub fn contains_match(&self, text: &str) -> bool {
        self.find(text).is_some()
    }

    /// The first match, as a range of byte offsets.
    pub fn find(&self, text: &str) -> Option<(usize, usize)> {
        self.find_at(text, 0)
    }

    /// The first match at or after byte offset `start` (`Matcher.find(int)`: `^` still means the
    /// start of the text, lookbehind sees what is before `start`, `\G` is `start`).
    pub fn find_at(&self, text: &str, start: usize) -> Option<(usize, usize)> {
        let t = text.as_bytes();
        if start > t.len() || !text.is_char_boundary(start) {
            return None;
        }
        self.with_state(t.len(), |caps, memo, words| {
            let m = M { re: self, t, caps, memo, words, last: start };
            let mut p = start;
            loop {
                if let Some(b) = self.first_byte {
                    match t[p..].iter().position(|&x| x == b) {
                        Some(d) => p += d,
                        None => return None,
                    }
                }
                let mut end = NONE;
                if m.alts(&self.alts, p, &mut |e| {
                    end = e;
                    true
                }) {
                    return Some((p, end));
                }
                if self.anchored || p >= t.len() {
                    return None;
                }
                p += utf8_len(t[p]);
            }
        })
    }

    /// Run a match with its state: captures (when a backreference reads them) and the loops'
    /// memos (a bit per loop and position; on the stack unless the text is long).
    fn with_state<R>(&self, len: usize, f: impl FnOnce(&[Cell<usize>], &[Cell<u64>], usize) -> R) -> R {
        let with_memo = |caps: &[Cell<usize>]| {
            if self.loops == 0 {
                return f(caps, &[], 0);
            }
            let words = (len + 1).div_ceil(64);
            let total = words * self.loops as usize;
            if total <= MEMO_STACK_WORDS {
                let memo: [Cell<u64>; MEMO_STACK_WORDS] = std::array::from_fn(|_| Cell::new(0));
                f(caps, &memo[..total], words)
            } else {
                let memo: Vec<Cell<u64>> = (0..total).map(|_| Cell::new(0)).collect();
                f(caps, &memo, words)
            }
        };
        if self.backrefs {
            let caps: [Cell<usize>; 2 * MAX_CAPTURE_GROUPS] = std::array::from_fn(|_| Cell::new(NONE));
            with_memo(&caps[..2 * self.groups as usize])
        } else {
            with_memo(&[])
        }
    }
}

/// Number the loops that keep a memo 1, 2, …; the others 0.
fn number_loops(seq: &mut [Node], top: &[u32]) {
    for node in seq {
        match node {
            Node::Group { alts, .. } | Node::Atomic(alts) | Node::Look { alts, .. } => alts.iter_mut().for_each(|s| number_loops(s, top)),
            Node::Repeat { node, memo, .. } => {
                *memo = top.iter().position(|&id| id == *memo && *memo != 0).map_or(0, |i| i as u32 + 1);
                number_loops(std::slice::from_mut(&mut **node), top);
            }
            _ => {}
        }
    }
}

/// Give every character predicate its ASCII answers as a bit map, computed once.
fn speed_up(seq: &mut [Node], bits: &[[u64; 4]]) {
    fn fast(p: &mut Pred, bits: &[[u64; 4]]) {
        let mut map = [0u64; 2];
        for x in 0u8..128 {
            if p.is(x as char, bits) {
                map[(x >> 6) as usize] |= 1 << (x & 63);
            }
        }
        let rest = std::mem::replace(p, Pred::Single(0));
        *p = Pred::Fast(map, Box::new(rest));
    }
    for node in seq {
        match node {
            Node::Char(p) => fast(p, bits),
            Node::Slice(ps) => ps.iter_mut().for_each(|p| fast(p, bits)),
            Node::Group { alts, .. } | Node::Atomic(alts) | Node::Look { alts, .. } => alts.iter_mut().for_each(|s| speed_up(s, bits)),
            Node::Repeat { node, .. } => speed_up(std::slice::from_mut(&mut **node), bits),
            _ => {}
        }
    }
}

#[inline(always)]
fn utf8_len(b: u8) -> usize {
    if b < 0x80 {
        1
    } else if b < 0xE0 {
        2
    } else if b < 0xF0 {
        3
    } else {
        4
    }
}

// --- the parser: java.util.regex.Pattern's, step for step -----------------------------------------

/// An escape's meaning: a character, a class of characters, or a node of its own.
enum Esc {
    Char(u32),
    Pred(Pred),
    Node(Node),
}

/// Length bounds of a subpattern, as Java's `TreeInfo` computes them (in `int`, overflow and all).
#[derive(Clone, Copy)]
struct Info {
    min: i32,
    max: i32,
    max_valid: bool,
    det: bool,
}

impl Info {
    fn new() -> Info {
        Info { min: 0, max: 0, max_valid: true, det: true }
    }
}

struct Parser<'a> {
    src: &'a str,
    /// The pattern as code points, followed by two zeros (Java's `temp`).
    t: Vec<u32>,
    len: usize,
    cur: usize,
    flags: u32,
    /// Capturing groups so far, plus one.
    groups: u32,
    names: Vec<(String, u32)>,
    backrefs: bool,
    bits: Vec<[u64; 4]>,
    /// Loops numbered so far, and those still at the top.
    next_loop: u32,
    tcn: Vec<u32>,
}

const fn c(ch: char) -> u32 {
    ch as u32
}

fn is_ascii_space(ch: u32) -> bool {
    matches!(ch, 0x20 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0D)
}

fn is_ascii_digit(ch: u32) -> bool {
    (c('0')..=c('9')).contains(&ch)
}

fn is_hex(ch: u32) -> bool {
    is_ascii_digit(ch) || (c('a')..=c('f')).contains(&ch) || (c('A')..=c('F')).contains(&ch)
}

fn hex_value(ch: u32) -> u32 {
    char::from_u32(ch).and_then(|x| x.to_digit(16)).unwrap_or(0)
}

fn is_ascii_alpha(ch: u32) -> bool {
    (c('a')..=c('z')).contains(&ch) || (c('A')..=c('Z')).contains(&ch)
}

fn ascii_lower(ch: u32) -> u32 {
    if (c('A')..=c('Z')).contains(&ch) {
        ch + 0x20
    } else {
        ch
    }
}

fn ascii_upper(ch: u32) -> u32 {
    if (c('a')..=c('z')).contains(&ch) {
        ch - 0x20
    } else {
        ch
    }
}

fn or(a: Pred, b: Pred) -> Pred {
    Pred::Or(Box::new(a), Box::new(b))
}

fn and(a: Pred, b: Pred) -> Pred {
    Pred::And(Box::new(a), Box::new(b))
}

fn not(a: Pred) -> Pred {
    Pred::Not(Box::new(a))
}

impl<'a> Parser<'a> {
    fn new(src: &'a str, flags: u32) -> Parser<'a> {
        let mut t: Vec<u32> = src.chars().map(|ch| ch as u32).collect();
        let len = t.len();
        t.push(0);
        t.push(0);
        Parser { src, t, len, cur: 0, flags, groups: 1, names: Vec::new(), backrefs: false, bits: Vec::new(), next_loop: 0, tcn: Vec::new() }
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} near index {} in pattern `{}`", self.cur.saturating_sub(1), self.src))
    }

    fn unsupported<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} is not supported (pattern `{}`)", self.src))
    }

    fn has(&self, f: u32) -> bool {
        self.flags & f != 0
    }

    #[inline]
    fn at(&self, i: usize) -> u32 {
        self.t.get(i).copied().unwrap_or(0)
    }

    fn compile(&mut self) -> Result<Vec<Vec<Node>>, String> {
        if self.has(LITERAL) {
            let preds: Vec<Pred> = (0..self.len).map(|i| self.single(self.t[i])).collect();
            return Ok(vec![vec![Node::Slice(preds)]]);
        }
        self.remove_qe_quoting();
        let alts = self.expr()?;
        if self.cur != self.len {
            if self.peek() == c(')') {
                return self.err("Unmatched closing ')'");
            } else if self.cur == self.len + 1 && self.len > 0 && self.t[self.len - 1] == c('\\') {
                return self.err("Unescaped trailing backslash");
            }
            return self.err("Unexpected internal error");
        }
        Ok(alts)
    }

    /// `\Q…\E` becomes escapes, as `Pattern.RemoveQEQuoting` does it.
    fn remove_qe_quoting(&mut self) {
        let plen = self.len;
        let t = &self.t;
        let mut i = 0;
        while i + 1 < plen {
            if t[i] != c('\\') {
                i += 1;
            } else if t[i + 1] != c('Q') {
                i += 2;
            } else {
                break;
            }
        }
        if i + 1 >= plen {
            return;
        }
        let mut out: Vec<u32> = t[..i].to_vec();
        i += 2;
        let mut in_quote = true;
        let mut begin_quote = true;
        while i < plen {
            let ch = t[i];
            i += 1;
            if ch >= 0x80 || is_ascii_alpha(ch) {
                out.push(ch);
            } else if is_ascii_digit(ch) {
                if begin_quote {
                    // A `\x3` before a digit, so that no escape before the quote takes it in.
                    out.extend_from_slice(&[c('\\'), c('x'), c('3')]);
                }
                out.push(ch);
            } else if ch != c('\\') {
                if in_quote {
                    out.push(c('\\'));
                }
                out.push(ch);
            } else if in_quote {
                if t.get(i) == Some(&c('E')) {
                    i += 1;
                    in_quote = false;
                } else {
                    out.push(c('\\'));
                    out.push(c('\\'));
                }
            } else if t.get(i) == Some(&c('Q')) {
                i += 1;
                in_quote = true;
                begin_quote = true;
                continue;
            } else {
                out.push(ch);
                if i != plen {
                    out.push(t[i]);
                    i += 1;
                }
            }
            begin_quote = false;
        }
        self.len = out.len();
        out.push(0);
        out.push(0);
        self.t = out;
    }

    // Reading, with COMMENTS mode's skipping of white space and `#` comments.

    fn peek(&mut self) -> u32 {
        let ch = self.at(self.cur);
        if self.has(COMMENTS) {
            self.peek_past_whitespace(ch)
        } else {
            ch
        }
    }

    fn read(&mut self) -> u32 {
        let ch = self.at(self.cur);
        self.cur += 1;
        if self.has(COMMENTS) {
            self.parse_past_whitespace(ch)
        } else {
            ch
        }
    }

    fn next(&mut self) -> u32 {
        self.cur += 1;
        let ch = self.at(self.cur);
        if self.has(COMMENTS) {
            self.peek_past_whitespace(ch)
        } else {
            ch
        }
    }

    fn next_escaped(&mut self) -> u32 {
        self.cur += 1;
        self.at(self.cur)
    }

    fn skip(&mut self) -> u32 {
        let ch = self.at(self.cur + 1);
        self.cur += 2;
        ch
    }

    fn unread(&mut self) {
        self.cur -= 1;
    }

    fn accept(&mut self, ch: u32, msg: &str) -> Result<(), String> {
        let mut test = self.at(self.cur);
        self.cur += 1;
        if self.has(COMMENTS) {
            test = self.parse_past_whitespace(test);
        }
        if ch != test {
            return self.err(msg);
        }
        Ok(())
    }

    fn peek_past_whitespace(&mut self, mut ch: u32) -> u32 {
        while is_ascii_space(ch) || ch == c('#') {
            while is_ascii_space(ch) {
                self.cur += 1;
                ch = self.at(self.cur);
            }
            if ch == c('#') {
                ch = self.peek_past_line();
            }
        }
        ch
    }

    fn parse_past_whitespace(&mut self, mut ch: u32) -> u32 {
        while is_ascii_space(ch) || ch == c('#') {
            while is_ascii_space(ch) {
                ch = self.at(self.cur);
                self.cur += 1;
            }
            if ch == c('#') {
                ch = self.parse_past_line();
            }
        }
        ch
    }

    fn parse_past_line(&mut self) -> u32 {
        let mut ch = self.at(self.cur);
        self.cur += 1;
        while ch != 0 && !self.is_line_separator(ch) {
            ch = self.at(self.cur);
            self.cur += 1;
        }
        if ch == 0 && self.cur > self.len {
            self.cur = self.len;
            ch = self.at(self.cur);
            self.cur += 1;
        }
        ch
    }

    fn peek_past_line(&mut self) -> u32 {
        self.cur += 1;
        let mut ch = self.at(self.cur);
        while ch != 0 && !self.is_line_separator(ch) {
            self.cur += 1;
            ch = self.at(self.cur);
        }
        if ch == 0 && self.cur > self.len {
            self.cur = self.len;
            ch = self.at(self.cur);
        }
        ch
    }

    fn is_line_separator(&self, ch: u32) -> bool {
        if self.has(UNIX_LINES) {
            ch == c('\n')
        } else {
            ch == c('\n') || ch == c('\r') || (ch | 1) == 0x2029 || ch == 0x85
        }
    }

    // The grammar.

    fn expr(&mut self) -> Result<Vec<Vec<Node>>, String> {
        let mut alts = Vec::new();
        loop {
            alts.push(self.sequence()?);
            if self.peek() != c('|') {
                return Ok(alts);
            }
            self.next();
        }
    }

    fn sequence(&mut self) -> Result<Vec<Node>, String> {
        let mut seq = Vec::new();
        loop {
            let ch = self.peek();
            let node = match char::from_u32(ch).unwrap_or('\0') {
                '(' => {
                    // A group parses its own quantifier.
                    if let Some(node) = self.group0()? {
                        seq.push(node);
                    }
                    continue;
                }
                '[' => Node::Char(self.clazz(true)?),
                '\\' => {
                    let ch = self.next_escaped();
                    if ch == c('p') || ch == c('P') {
                        let comp = ch == c('P');
                        let mut one_letter = true;
                        if self.next() != c('{') {
                            self.unread();
                        } else {
                            one_letter = false;
                        }
                        Node::Char(self.family(one_letter, comp)?)
                    } else {
                        self.unread();
                        self.atom()?
                    }
                }
                '^' => {
                    self.next();
                    if self.has(MULTILINE) {
                        Node::Caret { unix: self.has(UNIX_LINES) }
                    } else {
                        Node::Begin
                    }
                }
                '$' => {
                    self.next();
                    Node::Dollar { multiline: self.has(MULTILINE), unix: self.has(UNIX_LINES) }
                }
                '.' => {
                    self.next();
                    let p: fn(char) -> bool = if self.has(DOTALL) {
                        |_| true
                    } else if self.has(UNIX_LINES) {
                        |x| x != '\n'
                    } else {
                        |x| !matches!(x, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
                    };
                    Node::Char(Pred::Fn(p))
                }
                '|' | ')' => break,
                ']' | '}' => self.atom()?,
                '?' | '*' | '+' => {
                    self.next();
                    return self.err(&format!("Dangling meta character '{}'", char::from_u32(ch).unwrap_or('?')));
                }
                '\0' if self.cur >= self.len => break,
                _ => self.atom()?,
            };
            let node = match self.closure()? {
                Some((min, max, kind)) => Node::Repeat { node: Box::new(node), min, max, kind, atomic: true, memo: 0 },
                None => node,
            };
            seq.push(node);
        }
        Ok(seq)
    }

    /// A run of literal characters (a single one if a quantifier follows), or one escape.
    fn atom(&mut self) -> Result<Node, String> {
        let mut buf: Vec<u32> = Vec::new();
        let mut prev = 0usize;
        let mut ch = self.peek();
        loop {
            match char::from_u32(ch).unwrap_or('\0') {
                '*' | '+' | '?' | '{' => {
                    if buf.len() > 1 {
                        // The quantifier is for the last character alone.
                        self.cur = prev;
                        buf.pop();
                    }
                    break;
                }
                '$' | '.' | '^' | '(' | '[' | '|' | ')' => break,
                '\\' => {
                    let e = self.next_escaped();
                    if e == c('p') || e == c('P') {
                        if !buf.is_empty() {
                            self.unread();
                            break;
                        }
                        let comp = e == c('P');
                        let mut one_letter = true;
                        if self.next() != c('{') {
                            self.unread();
                        } else {
                            one_letter = false;
                        }
                        return Ok(Node::Char(self.family(one_letter, comp)?));
                    }
                    self.unread();
                    prev = self.cur;
                    match self.escape(false, buf.is_empty(), false)? {
                        Esc::Char(x) => {
                            buf.push(x);
                            ch = self.peek();
                            continue;
                        }
                        Esc::Pred(p) if buf.is_empty() => return Ok(Node::Char(p)),
                        Esc::Node(n) if buf.is_empty() => return Ok(n),
                        _ => {
                            // A class or an assertion ends the run; it is read again on its own.
                            self.cur = prev;
                            break;
                        }
                    }
                }
                '\0' if self.cur >= self.len => break,
                _ => {
                    prev = self.cur;
                    buf.push(ch);
                    ch = self.next();
                    continue;
                }
            }
        }
        if buf.len() == 1 {
            Ok(Node::Char(self.single(buf[0])))
        } else {
            Ok(Node::Slice(buf.iter().map(|&x| self.single(x)).collect()))
        }
    }

    fn reference(&mut self, mut num: u32) -> Node {
        loop {
            let ch = self.peek();
            if is_ascii_digit(ch) {
                let n = num.saturating_mul(10).saturating_add(ch - c('0'));
                // More digits only while they still name a group that exists.
                if self.groups - 1 < n {
                    break;
                }
                num = n;
                self.read();
            } else {
                break;
            }
        }
        self.backrefs = true;
        Node::BackRef { group: num, ci: self.ci_kind() }
    }

    fn ci_kind(&self) -> u8 {
        if !self.has(CASE_INSENSITIVE) {
            0
        } else if self.has(UNICODE_CASE) {
            2
        } else {
            1
        }
    }

    fn escape(&mut self, inclass: bool, _create: bool, isrange: bool) -> Result<Esc, String> {
        let ch = self.skip();
        let uwc = self.has(UNICODE_CHARACTER_CLASS);
        let x = char::from_u32(ch).unwrap_or('\u{fffd}');
        Ok(match x {
            '0' => Esc::Char(self.octal()?),
            '1'..='9' if !inclass => Esc::Node(self.reference(ch - c('0'))),
            'A' if !inclass => Esc::Node(Node::Begin),
            'B' if !inclass => Esc::Node(Node::Bound { both: false, unicode: uwc }),
            'D' => Esc::Pred(not(digit_pred(uwc))),
            'G' if !inclass => Esc::Node(Node::LastMatch),
            'H' => Esc::Pred(not(Pred::Fn(horiz_ws))),
            'N' => return self.unsupported("\\N{name}"),
            'R' if !inclass => Esc::Node(Node::LineEnding),
            'S' => Esc::Pred(not(space_pred(uwc))),
            'V' => Esc::Pred(not(Pred::Fn(vert_ws))),
            'W' => Esc::Pred(not(word_pred(uwc))),
            'X' if !inclass => return self.unsupported("\\X"),
            'Z' if !inclass => Esc::Node(Node::Dollar { multiline: false, unix: self.has(UNIX_LINES) }),
            'a' => Esc::Char(7),
            'b' if !inclass => {
                if self.peek() == c('{') {
                    return self.unsupported("\\b{g}");
                }
                Esc::Node(Node::Bound { both: true, unicode: uwc })
            }
            'c' => {
                if self.cur < self.len {
                    Esc::Char(self.read() ^ 64)
                } else {
                    return self.err("Illegal control escape sequence");
                }
            }
            'd' => Esc::Pred(digit_pred(uwc)),
            'e' => Esc::Char(0x1B),
            'f' => Esc::Char(0x0C),
            'h' => Esc::Pred(Pred::Fn(horiz_ws)),
            'k' if !inclass => {
                if self.read() != c('<') {
                    return self.err("\\k is not followed by '<' for named capturing group");
                }
                let first = self.read();
                let name = self.group_name(first)?;
                let Some(&(_, num)) = self.names.iter().find(|(n, _)| *n == name) else {
                    return self.err(&format!("named capturing group <{name}> does not exist"));
                };
                self.backrefs = true;
                Esc::Node(Node::BackRef { group: num, ci: self.ci_kind() })
            }
            'n' => Esc::Char(0x0A),
            'r' => Esc::Char(0x0D),
            's' => Esc::Pred(space_pred(uwc)),
            't' => Esc::Char(0x09),
            'u' => Esc::Char(self.unicode_escape()?),
            'v' => {
                if isrange {
                    Esc::Char(0x0B)
                } else {
                    Esc::Pred(Pred::Fn(vert_ws))
                }
            }
            'w' => Esc::Pred(word_pred(uwc)),
            'x' => Esc::Char(self.hex_escape()?),
            'z' if !inclass => Esc::Node(Node::End),
            '0'..='9'
            | 'A'
            | 'B'
            | 'C'
            | 'E'
            | 'F'
            | 'G'
            | 'I'
            | 'J'
            | 'K'
            | 'L'
            | 'M'
            | 'O'
            | 'P'
            | 'Q'
            | 'R'
            | 'T'
            | 'U'
            | 'X'
            | 'Y'
            | 'Z'
            | 'b'
            | 'g'
            | 'i'
            | 'j'
            | 'k'
            | 'l'
            | 'm'
            | 'o'
            | 'p'
            | 'q'
            | 'y'
            | 'z' => return self.err("Illegal/unsupported escape sequence"),
            _ => Esc::Char(ch),
        })
    }

    fn octal(&mut self) -> Result<u32, String> {
        let is_oct = |x: u32| (c('0')..=c('7')).contains(&x);
        let n = self.read();
        if is_oct(n) {
            let m = self.read();
            if is_oct(m) {
                let o = self.read();
                if is_oct(o) && (c('0')..=c('3')).contains(&n) {
                    return Ok((n - c('0')) * 64 + (m - c('0')) * 8 + (o - c('0')));
                }
                self.unread();
                return Ok((n - c('0')) * 8 + (m - c('0')));
            }
            self.unread();
            return Ok(n - c('0'));
        }
        self.err("Illegal octal escape sequence")
    }

    fn hex_escape(&mut self) -> Result<u32, String> {
        let n = self.read();
        if is_hex(n) {
            let m = self.read();
            if is_hex(m) {
                return Ok(hex_value(n) * 16 + hex_value(m));
            }
        } else if n == c('{') && is_hex(self.peek()) {
            let mut ch: u32 = 0;
            let mut n;
            loop {
                n = self.read();
                if !is_hex(n) {
                    break;
                }
                ch = (ch << 4) + hex_value(n);
                if ch > 0x10FFFF {
                    return self.err("Hexadecimal codepoint is too big");
                }
            }
            if n != c('}') {
                return self.err("Unclosed hexadecimal escape sequence");
            }
            return Ok(ch);
        }
        self.err("Illegal hexadecimal escape sequence")
    }

    fn uxxxx(&mut self) -> Result<u32, String> {
        let mut n = 0;
        for _ in 0..4 {
            let ch = self.read();
            if !is_hex(ch) {
                return self.err("Illegal Unicode escape sequence");
            }
            n = n * 16 + hex_value(ch);
        }
        Ok(n)
    }

    fn unicode_escape(&mut self) -> Result<u32, String> {
        let n = self.uxxxx()?;
        if (0xD800..0xDC00).contains(&n) {
            let save = self.cur;
            if self.read() == c('\\') && self.read() == c('u') {
                let n2 = self.uxxxx()?;
                if (0xDC00..0xE000).contains(&n2) {
                    return Ok(0x10000 + ((n - 0xD800) << 10) + (n2 - 0xDC00));
                }
            }
            self.cur = save;
        }
        Ok(n)
    }

    fn group_name(&mut self, mut ch: u32) -> Result<String, String> {
        if !is_ascii_alpha(ch) {
            return self.err("capturing group name does not start with a Latin letter");
        }
        let mut name = String::new();
        loop {
            name.push(char::from_u32(ch).unwrap_or('?'));
            ch = self.read();
            if !(is_ascii_alpha(ch) || is_ascii_digit(ch)) {
                break;
            }
        }
        if ch != c('>') {
            return self.err("named capturing group is missing trailing '>'");
        }
        Ok(name)
    }

    // Character classes.

    fn new_bits(&mut self) -> u32 {
        self.bits.push([0; 4]);
        (self.bits.len() - 1) as u32
    }

    fn bits_add(&mut self, idx: u32, ch: u32) {
        let mut set = |x: u32| {
            if x < 256 {
                self.bits[idx as usize][(x >> 6) as usize] |= 1 << (x & 63);
            }
        };
        if self.flags & CASE_INSENSITIVE != 0 {
            if ch < 0x80 {
                set(ascii_upper(ch));
                set(ascii_lower(ch));
            } else if self.flags & UNICODE_CASE != 0 {
                set(lower_u32(ch));
                set(upper_u32(ch));
            }
        }
        set(ch);
    }

    fn clazz(&mut self, consume: bool) -> Result<Pred, String> {
        let mut prev: Option<Pred> = None;
        let mut curr: Option<Pred> = None;
        let bits = self.new_bits();
        let mut has_bits = false;
        let mut is_neg = false;
        let mut ch = self.next();
        if ch == c('^') && self.at(self.cur - 1) == c('[') {
            ch = self.next();
            is_neg = true;
        }
        loop {
            match char::from_u32(ch).unwrap_or('\u{fffd}') {
                '[' => {
                    let inner = self.clazz(true)?;
                    curr = Some(inner.clone());
                    prev = Some(match prev {
                        None => inner,
                        Some(p) => or(p, inner),
                    });
                    ch = self.peek();
                    continue;
                }
                '&' => {
                    ch = self.next();
                    if ch == c('&') {
                        ch = self.next();
                        let mut right: Option<Pred> = None;
                        while ch != c(']') && ch != c('&') {
                            let part = if ch == c('[') {
                                self.clazz(true)?
                            } else {
                                // abc&&def
                                self.unread();
                                self.clazz(false)?
                            };
                            right = Some(match right {
                                None => part,
                                Some(r) => or(r, part),
                            });
                            ch = self.peek();
                        }
                        if has_bits {
                            // Characters before the `&&` bind tighter than it.
                            match prev.take() {
                                None => {
                                    prev = Some(Pred::Bits(bits));
                                    curr = Some(Pred::Bits(bits));
                                }
                                Some(p) => prev = Some(or(p, Pred::Bits(bits))),
                            }
                            has_bits = false;
                        }
                        if let Some(r) = &right {
                            curr = Some(r.clone());
                        }
                        match prev.take() {
                            None => match right {
                                None => return self.err("Bad class syntax"),
                                Some(r) => prev = Some(r),
                            },
                            Some(p) => match &curr {
                                None => return self.err("Bad intersection syntax"),
                                Some(cu) => prev = Some(and(p, cu.clone())),
                            },
                        }
                        continue;
                    }
                    // A literal `&`.
                    self.unread();
                }
                '\0' if self.cur >= self.len => return self.err("Unclosed character class"),
                ']' if prev.is_some() || has_bits => {
                    if consume {
                        self.next();
                    }
                    let mut result = match prev {
                        None => Pred::Bits(bits),
                        Some(p) if has_bits => or(p, Pred::Bits(bits)),
                        Some(p) => p,
                    };
                    if is_neg {
                        result = not(result);
                    }
                    return Ok(result);
                }
                _ => {}
            }
            match self.range(bits)? {
                None => has_bits = true,
                Some(r) => {
                    curr = Some(r.clone());
                    prev = Some(match prev {
                        None => r,
                        Some(p) => or(p, r),
                    });
                }
            }
            ch = self.peek();
        }
    }

    /// One character or range of a class: `None` when it went into the class's bits.
    fn range(&mut self, bits: u32) -> Result<Option<Pred>, String> {
        let mut ch = self.peek();
        if ch == c('\\') {
            ch = self.next_escaped();
            if ch == c('p') || ch == c('P') {
                let comp = ch == c('P');
                let mut one_letter = true;
                if self.next() != c('{') {
                    self.unread();
                } else {
                    one_letter = false;
                }
                return Ok(Some(self.family(one_letter, comp)?));
            }
            let isrange = self.at(self.cur + 1) == c('-');
            self.unread();
            match self.escape(true, true, isrange)? {
                Esc::Char(x) => ch = x,
                Esc::Pred(p) => return Ok(Some(p)),
                Esc::Node(_) => return self.err("Unexpected node in a character class"),
            }
        } else {
            self.next();
        }
        if self.peek() == c('-') {
            let end_range = self.at(self.cur + 1);
            if end_range == c('[') {
                return Ok(self.bits_or_single(bits, ch));
            }
            if end_range != c(']') {
                self.next();
                let mut m = self.peek() as i64;
                if m == c('\\') as i64 {
                    m = match self.escape(true, false, true)? {
                        Esc::Char(x) => x as i64,
                        _ => -1,
                    };
                } else {
                    self.next();
                }
                if m < ch as i64 {
                    return self.err("Illegal character range");
                }
                let m = m as u32;
                return Ok(Some(if self.has(CASE_INSENSITIVE) {
                    if self.has(UNICODE_CASE) {
                        Pred::CIRangeU(ch, m)
                    } else {
                        Pred::CIRange(ch, m)
                    }
                } else {
                    Pred::Range(ch, m)
                }));
            }
        }
        Ok(self.bits_or_single(bits, ch))
    }

    fn bits_or_single(&mut self, bits: u32, ch: u32) -> Option<Pred> {
        // Characters whose case partner is outside Latin-1 go to `single`.
        let special = self.has(CASE_INSENSITIVE) && self.has(UNICODE_CASE) && matches!(ch, 0xff | 0xb5 | 0x49 | 0x69 | 0x53 | 0x73 | 0x4b | 0x6b | 0xc5 | 0xe5);
        if ch < 256 && !special {
            self.bits_add(bits, ch);
            return None;
        }
        Some(self.single(ch))
    }

    fn single(&self, ch: u32) -> Pred {
        if self.has(CASE_INSENSITIVE) {
            if self.has(UNICODE_CASE) {
                let upper = upper_u32(ch);
                let lower = lower_u32(upper);
                if upper != lower {
                    return Pred::SingleU(lower);
                }
            } else if ch < 0x80 {
                let (lower, upper) = (ascii_lower(ch), ascii_upper(ch));
                if lower != upper {
                    return Pred::SingleI(lower, upper);
                }
            }
        }
        Pred::Single(ch)
    }

    /// `\p{…}` / `\pL`, after the `p`.
    fn family(&mut self, single_letter: bool, comp: bool) -> Result<Pred, String> {
        self.next();
        let name: String = if single_letter {
            let ch = self.at(self.cur);
            self.read();
            char::from_u32(ch).map(String::from).unwrap_or_default()
        } else {
            let i = self.cur;
            self.t[self.len] = c('}');
            while self.read() != c('}') {}
            self.t[self.len] = 0;
            let j = self.cur;
            if j > self.len {
                return self.err("Unclosed character family");
            }
            if i + 1 >= j {
                return self.err("Empty character family");
            }
            self.t[i..j - 1].iter().filter_map(|&x| char::from_u32(x)).collect()
        };
        let ci = self.has(CASE_INSENSITIVE);
        // Scripts and blocks ignore CASE_INSENSITIVE: Java's predicates for them take no flags.
        let unknown = |name: &str| format!("Unknown character property name {{{name}}}");
        let p = if let Some(eq) = name.find('=') {
            let value = &name[eq + 1..];
            let key = name[..eq].to_lowercase();
            let found = match key.as_str() {
                "sc" | "script" => script(value),
                "blk" | "block" => block(value),
                "gc" | "general_category" => for_property(value, ci),
                _ => Prop::None,
            };
            match found {
                Prop::Some(p) => p,
                Prop::Unsupported => return self.unsupported(&format!("\\p{{{name}}}")),
                Prop::None => return self.err(&format!("Unknown Unicode property {{name=<{key}>, value=<{value}>}}")),
            }
        } else if let Some(block_name) = name.strip_prefix("In") {
            match block(block_name) {
                Prop::Some(p) => p,
                _ => return self.err(&unknown(&name)),
            }
        } else if let Some(short) = name.strip_prefix("Is") {
            // `\p{IsX}`: a binary property, else a category, else a script (`CharPredicates`'
            // order in `Pattern.family`).
            let mut found = for_unicode_property(short, ci);
            if let Prop::None = found {
                found = for_property(short, ci);
            }
            if let Prop::None = found {
                found = script(short);
            }
            match found {
                Prop::Some(p) => p,
                Prop::Unsupported => return self.unsupported(&format!("\\p{{{name}}}")),
                Prop::None => return self.err(&unknown(&name)),
            }
        } else {
            let mut found = Prop::None;
            if self.has(UNICODE_CHARACTER_CLASS) {
                found = posix(&name.to_uppercase(), ci);
            }
            if let Prop::None = found {
                found = for_property(&name, ci);
            }
            match found {
                Prop::Some(p) => p,
                Prop::Unsupported => return self.unsupported(&format!("\\p{{{name}}}")),
                Prop::None => return self.err(&unknown(&name)),
            }
        };
        Ok(if comp { not(p) } else { p })
    }

    // Groups and quantifiers.

    fn group0(&mut self) -> Result<Option<Node>, String> {
        let save = self.flags;
        let save_tcn = self.tcn.len();
        let ch = self.next();
        let node;
        let mut is_group = false;
        if ch == c('?') {
            let ch = self.skip();
            match char::from_u32(ch).unwrap_or('\u{fffd}') {
                ':' => {
                    node = Node::Group { alts: self.expr()?, cap: 0 };
                    is_group = true;
                }
                '=' | '!' => {
                    node = Node::Look { behind: false, negative: ch == c('!'), alts: self.expr()?, rmin: 0, rmax: 0 };
                }
                '>' => node = Node::Atomic(self.expr()?),
                '<' => {
                    let ch = self.read();
                    if ch != c('=') && ch != c('!') {
                        let name = self.group_name(ch)?;
                        if self.names.iter().any(|(n, _)| *n == name) {
                            return self.err(&format!("Named capturing group <{name}> is already defined"));
                        }
                        let num = self.groups;
                        self.groups += 1;
                        self.names.push((name, num));
                        node = Node::Group { alts: self.expr()?, cap: num };
                        is_group = true;
                    } else {
                        let alts = self.expr()?;
                        // No remembered failures inside a lookbehind.
                        self.tcn.truncate(save_tcn);
                        let info = study_alts(&alts, Info::new(), &self.bits);
                        if !info.max_valid {
                            return self.err("Look-behind group does not have an obvious maximum length");
                        }
                        node = Node::Look { behind: true, negative: ch == c('!'), alts, rmin: info.min, rmax: info.max };
                    }
                }
                '$' | '@' => return self.err("Unknown group type"),
                _ => {
                    // Inline flags: `(?i)`, or `(?i:…)`.
                    self.unread();
                    self.add_flag();
                    let ch = self.read();
                    if ch == c(')') {
                        // The flags last until the end of the enclosing group.
                        if self.has(CANON_EQ) {
                            return self.unsupported("CANON_EQ (?c)");
                        }
                        return Ok(None);
                    }
                    if ch != c(':') {
                        return self.err("Unknown inline modifier");
                    }
                    if self.has(CANON_EQ) {
                        return self.unsupported("CANON_EQ (?c)");
                    }
                    node = Node::Group { alts: self.expr()?, cap: 0 };
                    is_group = true;
                }
            }
        } else {
            let num = self.groups;
            self.groups += 1;
            node = Node::Group { alts: self.expr()?, cap: num };
            is_group = true;
        }
        self.accept(c(')'), "Unclosed group")?;
        self.flags = save;
        let Some((min, max, kind)) = self.closure()? else { return Ok(Some(node)) };
        // Java runs each iteration as one first match unless the atom is a group, quantified with
        // `?` (a Branch) or by a non-possessive quantifier around a body `study` does not find
        // deterministic (a Loop).
        let atomic = if !is_group || kind == Kind::Possessive {
            true
        } else if min == 0 && max == 1 {
            false
        } else {
            let Node::Group { alts, .. } = &node else { unreachable!() };
            study_alts(alts, Info::new(), &self.bits).det
        };
        // Loops inside this one are not at the top; this one is, until something quantifies an
        // enclosing group.
        self.tcn.truncate(save_tcn);
        let mut memo = 0;
        if !atomic && kind == Kind::Greedy && max == MAX_REPS && !(min == 0 && max == 1) {
            self.next_loop += 1;
            memo = self.next_loop;
            self.tcn.push(memo);
        }
        Ok(Some(Node::Repeat { node: Box::new(node), min, max, kind, atomic, memo }))
    }

    fn add_flag(&mut self) {
        let mut ch = self.peek();
        loop {
            let f = match char::from_u32(ch).unwrap_or('\0') {
                'i' => CASE_INSENSITIVE,
                'm' => MULTILINE,
                's' => DOTALL,
                'd' => UNIX_LINES,
                'u' => UNICODE_CASE,
                'c' => CANON_EQ,
                'x' => COMMENTS,
                'U' => UNICODE_CHARACTER_CLASS | UNICODE_CASE,
                '-' => {
                    self.next();
                    self.sub_flag();
                    return;
                }
                _ => return,
            };
            self.flags |= f;
            ch = self.next();
        }
    }

    fn sub_flag(&mut self) {
        let mut ch = self.peek();
        loop {
            let f = match char::from_u32(ch).unwrap_or('\0') {
                'i' => CASE_INSENSITIVE,
                'm' => MULTILINE,
                's' => DOTALL,
                'd' => UNIX_LINES,
                'u' => UNICODE_CASE,
                'c' => CANON_EQ,
                'x' => COMMENTS,
                'U' => UNICODE_CHARACTER_CLASS | UNICODE_CASE,
                _ => return,
            };
            self.flags &= !f;
            ch = self.next();
        }
    }

    fn qtype(&mut self) -> Kind {
        let ch = self.next();
        if ch == c('?') {
            self.next();
            Kind::Lazy
        } else if ch == c('+') {
            self.next();
            Kind::Possessive
        } else {
            Kind::Greedy
        }
    }

    /// A quantifier after an atom, if there is one: (min, max, kind).
    fn closure(&mut self) -> Result<Option<(u32, u32, Kind)>, String> {
        let ch = self.peek();
        Ok(Some(match char::from_u32(ch).unwrap_or('\0') {
            '?' => (0, 1, self.qtype()),
            '*' => (0, MAX_REPS, self.qtype()),
            '+' => (1, MAX_REPS, self.qtype()),
            '{' => {
                let mut ch = self.skip();
                if !is_ascii_digit(ch) {
                    return self.err("Illegal repetition");
                }
                let mut cmin: i32 = 0;
                let cmax: i32;
                let too_big = |p: &Parser| p.err::<Option<(u32, u32, Kind)>>("Illegal repetition range");
                loop {
                    cmin = match cmin.checked_mul(10).and_then(|v| v.checked_add((ch - c('0')) as i32)) {
                        Some(v) => v,
                        None => return too_big(self),
                    };
                    ch = self.read();
                    if !is_ascii_digit(ch) {
                        break;
                    }
                }
                if ch == c(',') {
                    ch = self.read();
                    if ch == c('}') {
                        self.unread();
                        return Ok(Some((cmin as u32, MAX_REPS, self.qtype())));
                    }
                    let mut m: i32 = 0;
                    while is_ascii_digit(ch) {
                        m = match m.checked_mul(10).and_then(|v| v.checked_add((ch - c('0')) as i32)) {
                            Some(v) => v,
                            None => return too_big(self),
                        };
                        ch = self.read();
                    }
                    cmax = m;
                } else {
                    cmax = cmin;
                }
                if ch != c('}') {
                    return self.err("Unclosed counted closure");
                }
                if cmax < cmin {
                    return self.err("Illegal repetition range");
                }
                self.unread();
                (cmin as u32, cmax as u32, self.qtype())
            }
            _ => return Ok(None),
        }))
    }
}

/// Java's `TreeInfo` over alternatives (a `Branch` when there are several).
fn study_alts(alts: &[Vec<Node>], mut info: Info, bits: &[[u64; 4]]) -> Info {
    if alts.len() == 1 {
        return study_seq(&alts[0], info, bits);
    }
    let (min_l, max_l, mut max_v) = (info.min, info.max, info.max_valid);
    let (mut min2, mut max2) = (i32::MAX, -1i32);
    for seq in alts {
        let i = study_seq(seq, Info::new(), bits);
        min2 = min2.min(i.min);
        max2 = max2.max(i.max);
        max_v &= i.max_valid;
    }
    info.min = min_l.wrapping_add(min2);
    info.max = max_l.wrapping_add(max2);
    info.max_valid = max_v;
    info.det = false;
    info
}

fn study_seq(seq: &[Node], mut info: Info, bits: &[[u64; 4]]) -> Info {
    for node in seq {
        info = study_node(node, info, bits);
    }
    info
}

fn study_node(node: &Node, mut info: Info, bits: &[[u64; 4]]) -> Info {
    match node {
        Node::Char(_) => {
            info.min = info.min.wrapping_add(1);
            info.max = info.max.wrapping_add(1);
        }
        Node::Slice(s) => {
            info.min = info.min.wrapping_add(s.len() as i32);
            info.max = info.max.wrapping_add(s.len() as i32);
        }
        Node::LineEnding => {
            info.min = info.min.wrapping_add(1);
            info.max = info.max.wrapping_add(2);
        }
        Node::Group { alts, .. } | Node::Atomic(alts) => info = study_alts(alts, info, bits),
        Node::BackRef { .. } => info.max_valid = false,
        Node::Repeat { node: atom, min, max, kind, atomic, .. } => {
            let is_group = matches!(**atom, Node::Group { .. });
            if *min == 0 && *max == 1 {
                // Ques, or a Branch with an empty alternative.
                let min_l = info.min;
                info = study_node(atom, info, bits);
                info.min = min_l;
                info.det = false;
            } else if is_group && !*atomic {
                // A Loop.
                info.max_valid = false;
                info.det = false;
            } else if *kind == Kind::Greedy && *max == MAX_REPS && matches!(**atom, Node::Char(_)) {
                // CharPropertyGreedy.
                info.min = info.min.wrapping_add(*min as i32);
                if info.max_valid {
                    info.max = info.max.wrapping_add(MAX_REPS as i32);
                }
                info.det = false;
            } else {
                // Curly, GroupCurly.
                let (min_l, max_l, max_v, detm) = (info.min, info.max, info.max_valid, info.det);
                let a = study_node(atom, Info::new(), bits);
                let mut temp = a.min.wrapping_mul(*min as i32).wrapping_add(min_l);
                if temp < min_l {
                    temp = 0xFFFFFFF;
                }
                info.min = temp;
                info.max_valid = a.max_valid;
                info.max = a.max;
                if max_v && a.max_valid {
                    let temp = a.max.wrapping_mul(*max as i32).wrapping_add(max_l);
                    info.max = temp;
                    if temp < max_l {
                        info.max_valid = false;
                    }
                } else {
                    info.max_valid = false;
                }
                info.det = if a.det && min == max { detm } else { false };
            }
        }
        // Assertions and lookaround: nothing (Java does not study a lookaround's body).
        _ => {}
    }
    info
}

// --- character properties, as java.lang.Character and java.util.regex.CharPredicates have them ---

/// Java's general categories (`Character.getType`).
mod gc {
    pub const UNASSIGNED: u32 = 0;
    pub const UPPERCASE_LETTER: u32 = 1;
    pub const LOWERCASE_LETTER: u32 = 2;
    pub const TITLECASE_LETTER: u32 = 3;
    pub const MODIFIER_LETTER: u32 = 4;
    pub const OTHER_LETTER: u32 = 5;
    pub const NON_SPACING_MARK: u32 = 6;
    pub const ENCLOSING_MARK: u32 = 7;
    pub const COMBINING_SPACING_MARK: u32 = 8;
    pub const DECIMAL_DIGIT_NUMBER: u32 = 9;
    pub const LETTER_NUMBER: u32 = 10;
    pub const OTHER_NUMBER: u32 = 11;
    pub const SPACE_SEPARATOR: u32 = 12;
    pub const LINE_SEPARATOR: u32 = 13;
    pub const PARAGRAPH_SEPARATOR: u32 = 14;
    pub const CONTROL: u32 = 15;
    pub const FORMAT: u32 = 16;
    pub const PRIVATE_USE: u32 = 18;
    pub const SURROGATE: u32 = 19;
    pub const DASH_PUNCTUATION: u32 = 20;
    pub const START_PUNCTUATION: u32 = 21;
    pub const END_PUNCTUATION: u32 = 22;
    pub const CONNECTOR_PUNCTUATION: u32 = 23;
    pub const OTHER_PUNCTUATION: u32 = 24;
    pub const MATH_SYMBOL: u32 = 25;
    pub const CURRENCY_SYMBOL: u32 = 26;
    pub const MODIFIER_SYMBOL: u32 = 27;
    pub const OTHER_SYMBOL: u32 = 28;
    pub const INITIAL_QUOTE_PUNCTUATION: u32 = 29;
    pub const FINAL_QUOTE_PUNCTUATION: u32 = 30;
}

const fn m(t: u32) -> u32 {
    1 << t
}

const LETTER_MASK: u32 = m(gc::UPPERCASE_LETTER) | m(gc::LOWERCASE_LETTER) | m(gc::TITLECASE_LETTER) | m(gc::MODIFIER_LETTER) | m(gc::OTHER_LETTER);
const CASED_MASK: u32 = m(gc::UPPERCASE_LETTER) | m(gc::LOWERCASE_LETTER) | m(gc::TITLECASE_LETTER);
const PUNCT_MASK: u32 = m(gc::DASH_PUNCTUATION)
    | m(gc::START_PUNCTUATION)
    | m(gc::END_PUNCTUATION)
    | m(gc::CONNECTOR_PUNCTUATION)
    | m(gc::OTHER_PUNCTUATION)
    | m(gc::INITIAL_QUOTE_PUNCTUATION)
    | m(gc::FINAL_QUOTE_PUNCTUATION);
const SEPARATOR_MASK: u32 = m(gc::SPACE_SEPARATOR) | m(gc::LINE_SEPARATOR) | m(gc::PARAGRAPH_SEPARATOR);

/// `Character.getType`.
fn char_type(ch: char) -> u32 {
    let x = ch as u32;
    let i = GC_RUNS.partition_point(|&r| (r >> 5) <= x);
    GC_RUNS[i - 1] & 31
}

fn is_type(ch: char, mask: u32) -> bool {
    mask & m(char_type(ch)) != 0
}

// java.util.regex.ASCII's types.
const A_UPPER: u32 = 0x100;
const A_LOWER: u32 = 0x200;
const A_DIGIT: u32 = 0x400;
const A_SPACE: u32 = 0x800;
const A_PUNCT: u32 = 0x1000;
const A_CNTRL: u32 = 0x2000;
const A_BLANK: u32 = 0x4000;
const A_HEX: u32 = 0x8000;
const A_UNDER: u32 = 0x10000;
const A_ALPHA: u32 = A_UPPER | A_LOWER;
const A_ALNUM: u32 = A_ALPHA | A_DIGIT;
const A_GRAPH: u32 = A_PUNCT | A_ALPHA | A_DIGIT;
const A_WORD: u32 = A_ALPHA | A_UNDER | A_DIGIT;

fn ascii_type(x: u32) -> u32 {
    if x >= 0x80 {
        return 0;
    }
    let b = x as u8;
    let mut t = 0;
    if b.is_ascii_uppercase() {
        t |= A_UPPER;
    }
    if b.is_ascii_lowercase() {
        t |= A_LOWER;
    }
    if b.is_ascii_digit() {
        t |= A_DIGIT;
    }
    if b.is_ascii_hexdigit() {
        t |= A_HEX;
    }
    if matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r') {
        t |= A_SPACE;
    }
    if b == b' ' || b == b'\t' {
        t |= A_BLANK;
    }
    if b < 0x20 || b == 0x7F {
        t |= A_CNTRL;
    }
    if b.is_ascii_punctuation() {
        t |= A_PUNCT;
    }
    if b == b'_' {
        t |= A_UNDER;
    }
    t
}

fn ascii_word(ch: char) -> bool {
    ch.is_ascii_alphanumeric() || ch == '_'
}

fn horiz_ws(ch: char) -> bool {
    matches!(ch as u32, 0x09 | 0x20 | 0xa0 | 0x1680 | 0x180e | 0x2000..=0x200a | 0x202f | 0x205f | 0x3000)
}

fn vert_ws(ch: char) -> bool {
    matches!(ch as u32, 0x0A..=0x0D | 0x85 | 0x2028 | 0x2029)
}

fn white_space(ch: char) -> bool {
    is_type(ch, SEPARATOR_MASK) || (0x9..=0xd).contains(&(ch as u32)) || ch == '\u{85}'
}

fn join_control(ch: char) -> bool {
    ch == '\u{200C}' || ch == '\u{200D}'
}

/// `CharPredicates.WORD`, what `\w` is under UNICODE_CHARACTER_CLASS.
fn unicode_word(ch: char) -> bool {
    crate::java::is_alphabetic(ch)
        || is_type(
            ch,
            m(gc::NON_SPACING_MARK) | m(gc::ENCLOSING_MARK) | m(gc::COMBINING_SPACING_MARK) | m(gc::DECIMAL_DIGIT_NUMBER) | m(gc::CONNECTOR_PUNCTUATION),
        )
        || join_control(ch)
}

fn hex_digit(ch: char) -> bool {
    crate::java::is_digit(ch) || ch.is_ascii_hexdigit() || matches!(ch as u32, 0xFF10..=0xFF19 | 0xFF21..=0xFF26 | 0xFF41..=0xFF46)
}

fn graph(ch: char) -> bool {
    !is_type(ch, SEPARATOR_MASK | m(gc::CONTROL) | m(gc::SURROGATE) | m(gc::UNASSIGNED))
}

fn blank(ch: char) -> bool {
    char_type(ch) == gc::SPACE_SEPARATOR || ch == '\t'
}

fn digit_pred(unicode: bool) -> Pred {
    if unicode {
        Pred::Fn(crate::java::is_digit)
    } else {
        Pred::Ctype(A_DIGIT)
    }
}

fn space_pred(unicode: bool) -> Pred {
    if unicode {
        Pred::Fn(white_space)
    } else {
        Pred::Ctype(A_SPACE)
    }
}

fn word_pred(unicode: bool) -> Pred {
    if unicode {
        Pred::Fn(unicode_word)
    } else {
        Pred::Ctype(A_WORD)
    }
}

enum Prop {
    Some(Pred),
    None,
    /// Java has it; greenlight does not.
    Unsupported,
}

/// `CharPredicates.getPosixPredicate`, by upper-case name.
fn posix(name: &str, ci: bool) -> Prop {
    let lower_or_cased = |ci: bool, f: fn(char) -> bool| if ci { Pred::Cat(CASED_MASK) } else { Pred::Fn(f) };
    Prop::Some(match name {
        "ALPHA" => Pred::Fn(crate::java::is_alphabetic),
        "LOWER" => {
            if ci {
                Pred::Fn(|x| crate::java::is_lower_case(x) || crate::java::is_upper_case(x) || crate::java::is_title_case(x))
            } else {
                lower_or_cased(false, crate::java::is_lower_case)
            }
        }
        "UPPER" => {
            if ci {
                Pred::Fn(|x| crate::java::is_lower_case(x) || crate::java::is_upper_case(x) || crate::java::is_title_case(x))
            } else {
                Pred::Fn(crate::java::is_upper_case)
            }
        }
        "SPACE" => Pred::Fn(white_space),
        "PUNCT" => Pred::Cat(PUNCT_MASK),
        "XDIGIT" => Pred::Fn(hex_digit),
        "ALNUM" => Pred::Fn(|x| crate::java::is_alphabetic(x) || crate::java::is_digit(x)),
        "CNTRL" => Pred::Cat(m(gc::CONTROL)),
        "DIGIT" => Pred::Fn(crate::java::is_digit),
        "BLANK" => Pred::Fn(blank),
        "GRAPH" => Pred::Fn(graph),
        "PRINT" => Pred::Fn(|x| (graph(x) || blank(x)) && char_type(x) != gc::CONTROL),
        _ => return Prop::None,
    })
}

/// `CharPredicates.forUnicodeScript`: `UnicodeScript.forName`.
fn script(name: &str) -> Prop {
    crate::java::UnicodeScript::for_name(name).map_or(Prop::None, |s| Prop::Some(Pred::Script(s)))
}

/// `CharPredicates.forUnicodeBlock`: `UnicodeBlock.forName`.
fn block(name: &str) -> Prop {
    crate::java::UnicodeBlock::for_name(name).map_or(Prop::None, |b| Prop::Some(Pred::Block(b)))
}

/// `CharPredicates.forUnicodeProperty` (the name after `Is`).
fn for_unicode_property(name: &str, ci: bool) -> Prop {
    let upper = name.to_uppercase();
    let cased = |f: fn(char) -> bool| {
        if ci {
            Pred::Fn(|x| crate::java::is_lower_case(x) || crate::java::is_upper_case(x) || crate::java::is_title_case(x))
        } else {
            Pred::Fn(f)
        }
    };
    Prop::Some(match upper.as_str() {
        "ALPHABETIC" => Pred::Fn(crate::java::is_alphabetic),
        "ASSIGNED" => Pred::Fn(|x| char_type(x) != gc::UNASSIGNED),
        "CONTROL" => Pred::Cat(m(gc::CONTROL)),
        "EMOJI" | "EMOJI_PRESENTATION" | "EMOJI_MODIFIER" | "EMOJI_MODIFIER_BASE" | "EMOJI_COMPONENT" | "EXTENDED_PICTOGRAPHIC" | "IDEOGRAPHIC" => {
            return Prop::Unsupported
        }
        "HEXDIGIT" | "HEX_DIGIT" => Pred::Fn(hex_digit),
        "JOINCONTROL" | "JOIN_CONTROL" => Pred::Fn(join_control),
        "LETTER" => Pred::Fn(crate::java::is_letter),
        "LOWERCASE" => cased(crate::java::is_lower_case),
        "NONCHARACTERCODEPOINT" | "NONCHARACTER_CODE_POINT" => Pred::Fn(|x| {
            let x = x as u32;
            (x & 0xfffe) == 0xfffe || (0xfdd0..=0xfdef).contains(&x)
        }),
        "TITLECASE" => cased(crate::java::is_title_case),
        "PUNCTUATION" => Pred::Cat(PUNCT_MASK),
        "UPPERCASE" => cased(crate::java::is_upper_case),
        "WHITESPACE" | "WHITE_SPACE" => Pred::Fn(white_space),
        "WORD" => Pred::Fn(unicode_word),
        _ => return posix(&upper, ci),
    })
}

/// `CharPredicates.forProperty`: categories, POSIX classes (ASCII), `java…` methods.
fn for_property(name: &str, ci: bool) -> Prop {
    use gc::*;
    let cased = if ci { Some(Pred::Cat(CASED_MASK)) } else { None };
    let java_cased = |f: fn(char) -> bool| {
        if ci {
            Pred::Fn(|x| crate::java::is_lower_case(x) || crate::java::is_upper_case(x) || crate::java::is_title_case(x))
        } else {
            Pred::Fn(f)
        }
    };
    Prop::Some(match name {
        "Cn" => Pred::Cat(m(UNASSIGNED)),
        "Lu" => cased.unwrap_or(Pred::Cat(m(UPPERCASE_LETTER))),
        "Ll" => cased.unwrap_or(Pred::Cat(m(LOWERCASE_LETTER))),
        "Lt" => cased.unwrap_or(Pred::Cat(m(TITLECASE_LETTER))),
        "Lm" => Pred::Cat(m(MODIFIER_LETTER)),
        "Lo" => Pred::Cat(m(OTHER_LETTER)),
        "Mn" => Pred::Cat(m(NON_SPACING_MARK)),
        "Me" => Pred::Cat(m(ENCLOSING_MARK)),
        "Mc" => Pred::Cat(m(COMBINING_SPACING_MARK)),
        "Nd" => Pred::Cat(m(DECIMAL_DIGIT_NUMBER)),
        "Nl" => Pred::Cat(m(LETTER_NUMBER)),
        "No" => Pred::Cat(m(OTHER_NUMBER)),
        "Zs" => Pred::Cat(m(SPACE_SEPARATOR)),
        "Zl" => Pred::Cat(m(LINE_SEPARATOR)),
        "Zp" => Pred::Cat(m(PARAGRAPH_SEPARATOR)),
        "Cc" => Pred::Cat(m(CONTROL)),
        "Cf" => Pred::Cat(m(FORMAT)),
        "Co" => Pred::Cat(m(PRIVATE_USE)),
        "Cs" => Pred::Cat(m(SURROGATE)),
        "Pd" => Pred::Cat(m(DASH_PUNCTUATION)),
        "Ps" => Pred::Cat(m(START_PUNCTUATION)),
        "Pe" => Pred::Cat(m(END_PUNCTUATION)),
        "Pc" => Pred::Cat(m(CONNECTOR_PUNCTUATION)),
        "Po" => Pred::Cat(m(OTHER_PUNCTUATION)),
        "Sm" => Pred::Cat(m(MATH_SYMBOL)),
        "Sc" => Pred::Cat(m(CURRENCY_SYMBOL)),
        "Sk" => Pred::Cat(m(MODIFIER_SYMBOL)),
        "So" => Pred::Cat(m(OTHER_SYMBOL)),
        "Pi" => Pred::Cat(m(INITIAL_QUOTE_PUNCTUATION)),
        "Pf" => Pred::Cat(m(FINAL_QUOTE_PUNCTUATION)),
        "L" => Pred::Cat(LETTER_MASK),
        "M" => Pred::Cat(m(NON_SPACING_MARK) | m(ENCLOSING_MARK) | m(COMBINING_SPACING_MARK)),
        "N" => Pred::Cat(m(DECIMAL_DIGIT_NUMBER) | m(LETTER_NUMBER) | m(OTHER_NUMBER)),
        "Z" => Pred::Cat(SEPARATOR_MASK),
        "C" => Pred::Cat(m(CONTROL) | m(FORMAT) | m(PRIVATE_USE) | m(SURROGATE) | m(UNASSIGNED)),
        "P" => Pred::Cat(PUNCT_MASK),
        "S" => Pred::Cat(m(MATH_SYMBOL) | m(CURRENCY_SYMBOL) | m(MODIFIER_SYMBOL) | m(OTHER_SYMBOL)),
        "LC" => Pred::Cat(CASED_MASK),
        "LD" => Pred::Cat(LETTER_MASK | m(DECIMAL_DIGIT_NUMBER)),
        "L1" => Pred::Range(0x00, 0xFF),
        "all" => Pred::Fn(|_| true),
        "ASCII" => Pred::Range(0x00, 0x7F),
        "Alnum" => Pred::Ctype(A_ALNUM),
        "Alpha" => Pred::Ctype(A_ALPHA),
        "Blank" => Pred::Ctype(A_BLANK),
        "Cntrl" => Pred::Ctype(A_CNTRL),
        "Digit" => Pred::Range(0x30, 0x39),
        "Graph" => Pred::Ctype(A_GRAPH),
        "Lower" => {
            if ci {
                Pred::Ctype(A_ALPHA)
            } else {
                Pred::Range(0x61, 0x7A)
            }
        }
        "Print" => Pred::Range(0x20, 0x7E),
        "Punct" => Pred::Ctype(A_PUNCT),
        "Space" => Pred::Ctype(A_SPACE),
        "Upper" => {
            if ci {
                Pred::Ctype(A_ALPHA)
            } else {
                Pred::Range(0x41, 0x5A)
            }
        }
        "XDigit" => Pred::Ctype(A_HEX),
        "javaLowerCase" => java_cased(crate::java::is_lower_case),
        "javaUpperCase" => java_cased(crate::java::is_upper_case),
        "javaAlphabetic" => Pred::Fn(crate::java::is_alphabetic),
        "javaTitleCase" => java_cased(crate::java::is_title_case),
        "javaDigit" => Pred::Fn(crate::java::is_digit),
        "javaDefined" => Pred::Fn(|x| char_type(x) != UNASSIGNED),
        "javaLetter" => Pred::Fn(crate::java::is_letter),
        "javaLetterOrDigit" => Pred::Fn(crate::java::is_letter_or_digit),
        "javaJavaIdentifierStart" => Pred::Fn(crate::java::is_java_identifier_start),
        "javaJavaIdentifierPart" => Pred::Fn(crate::java::is_java_identifier_part),
        "javaIdentifierIgnorable" => Pred::Fn(crate::java::is_identifier_ignorable),
        "javaSpaceChar" => Pred::Fn(crate::java::is_space_char),
        "javaWhitespace" => Pred::Fn(crate::java::is_whitespace),
        "javaISOControl" => Pred::Fn(crate::java::is_iso_control),
        "javaIdeographic" | "javaMirrored" | "javaUnicodeIdentifierStart" | "javaUnicodeIdentifierPart" => return Prop::Unsupported,
        _ => return Prop::None,
    })
}

/// `Character.toUpperCase` (the simple mapping): Rust's where it is one character, else the
/// character itself, but for the few where Java's tables differ from this Rust's.
fn upper(ch: char) -> char {
    if ch.is_ascii() {
        return ch.to_ascii_uppercase();
    }
    if let Ok(i) = UPPER_EXCEPTIONS.binary_search_by_key(&(ch as u32), |&(c, _)| c) {
        return char::from_u32(UPPER_EXCEPTIONS[i].1).unwrap_or(ch);
    }
    let mut it = ch.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => ch,
    }
}

/// `Character.toLowerCase` (the simple mapping).
fn lower(ch: char) -> char {
    if ch.is_ascii() {
        return ch.to_ascii_lowercase();
    }
    if let Ok(i) = LOWER_EXCEPTIONS.binary_search_by_key(&(ch as u32), |&(c, _)| c) {
        return char::from_u32(LOWER_EXCEPTIONS[i].1).unwrap_or(ch);
    }
    let mut it = ch.to_lowercase();
    match (it.next(), it.next()) {
        (Some(l), None) => l,
        _ => ch,
    }
}

fn upper_u32(x: u32) -> u32 {
    char::from_u32(x).map_or(x, |ch| upper(ch) as u32)
}

fn lower_u32(x: u32) -> u32 {
    char::from_u32(x).map_or(x, |ch| lower(ch) as u32)
}

/// `toLowerCase(toUpperCase(c))`: what Unicode case-insensitive matching compares.
fn fold(ch: char) -> u32 {
    lower(upper(ch)) as u32
}

impl Pred {
    #[inline]
    fn is(&self, ch: char, bits: &[[u64; 4]]) -> bool {
        let x = ch as u32;
        match self {
            Pred::Fast(map, rest) => {
                if x < 128 {
                    map[(x >> 6) as usize] & (1 << (x & 63)) != 0
                } else {
                    rest.is(ch, bits)
                }
            }
            Pred::Single(c) => x == *c,
            Pred::SingleI(l, u) => x == *l || x == *u,
            Pred::SingleU(l) => x == *l || fold(ch) == *l,
            Pred::Range(lo, hi) => *lo <= x && x <= *hi,
            Pred::CIRange(lo, hi) => (*lo <= x && x <= *hi) || (x < 0x80 && ((*lo..=*hi).contains(&ascii_upper(x)) || (*lo..=*hi).contains(&ascii_lower(x)))),
            Pred::CIRangeU(lo, hi) => {
                if *lo <= x && x <= *hi {
                    return true;
                }
                let up = upper(ch);
                (*lo..=*hi).contains(&(up as u32)) || (*lo..=*hi).contains(&(lower(up) as u32))
            }
            Pred::Bits(i) => x < 256 && bits[*i as usize][(x >> 6) as usize] & (1 << (x & 63)) != 0,
            Pred::Cat(mask) => is_type(ch, *mask),
            Pred::Ctype(mask) => ascii_type(x) & mask != 0,
            Pred::Fn(f) => f(ch),
            Pred::Script(s) => crate::java::UnicodeScript::of(ch) == *s,
            Pred::Block(b) => crate::java::UnicodeBlock::of(ch) == Some(*b),
            Pred::Not(p) => !p.is(ch, bits),
            Pred::Or(a, b) => a.is(ch, bits) || b.is(ch, bits),
            Pred::And(a, b) => a.is(ch, bits) && b.is(ch, bits),
        }
    }
}

// --- the matcher ----------------------------------------------------------------------------------

/// One match attempt: the text, the captures, where `\G` is. Continuations are closures on the
/// stack; nothing is allocated.
struct M<'a> {
    re: &'a Regex,
    t: &'a [u8],
    caps: &'a [Cell<usize>],
    /// Per top loop, `words` words of failed-position bits.
    memo: &'a [Cell<u64>],
    words: usize,
    last: usize,
}

/// A quantified group the matcher backtracks into.
struct Loop<'n> {
    node: &'n Node,
    min: u32,
    max: u32,
    kind: Kind,
    memo: u32,
}

/// A continuation: given where the match got to, does the rest match?
type K<'k> = dyn FnMut(usize) -> bool + 'k;

impl M<'_> {
    /// The character at a byte offset (a character boundary) and its length.
    #[inline(always)]
    fn at(&self, i: usize) -> Option<(char, usize)> {
        let b = *self.t.get(i)?;
        if b < 0x80 {
            return Some((b as char, 1));
        }
        let n = utf8_len(b);
        // SAFETY: the text is a `str` and `i` a character boundary, so `t[i..i + n]` is one
        // whole UTF-8 sequence.
        let s = unsafe { std::str::from_utf8_unchecked(&self.t[i..i + n]) };
        s.chars().next().map(|ch| (ch, n))
    }

    /// The character before a byte offset, and its length.
    #[inline(always)]
    fn before(&self, i: usize) -> Option<(char, usize)> {
        if i == 0 {
            return None;
        }
        let mut s = i - 1;
        while s > 0 && self.t[s] & 0xC0 == 0x80 {
            s -= 1;
        }
        self.at(s).map(|(ch, _)| (ch, i - s))
    }

    #[inline(always)]
    fn pred(&self, p: &Pred, pos: usize) -> Option<usize> {
        let (ch, n) = self.at(pos)?;
        p.is(ch, &self.re.bits).then_some(pos + n)
    }

    fn alts(&self, alts: &[Vec<Node>], pos: usize, k: &mut K) -> bool {
        alts.iter().any(|seq| self.seq(seq, 0, pos, k))
    }

    /// Match `seq[i..]` at `pos`, then the continuation.
    fn seq(&self, seq: &[Node], mut i: usize, mut pos: usize, k: &mut K) -> bool {
        loop {
            let Some(node) = seq.get(i) else { return k(pos) };
            match node {
                Node::Char(p) => match self.pred(p, pos) {
                    Some(next) => pos = next,
                    None => return false,
                },
                Node::Slice(ps) => {
                    for p in ps {
                        match self.pred(p, pos) {
                            Some(next) => pos = next,
                            None => return false,
                        }
                    }
                }
                Node::Begin => {
                    if pos != 0 {
                        return false;
                    }
                }
                Node::End => {
                    if pos != self.t.len() {
                        return false;
                    }
                }
                Node::LastMatch => {
                    if pos != self.last {
                        return false;
                    }
                }
                Node::Dollar { multiline, unix } => {
                    if !self.dollar(pos, *multiline, *unix) {
                        return false;
                    }
                }
                Node::Caret { unix } => {
                    if !self.caret(pos, *unix) {
                        return false;
                    }
                }
                Node::Bound { both, unicode } => {
                    if self.bound(pos, *unicode) != *both {
                        return false;
                    }
                }
                Node::LineEnding => match self.at(pos) {
                    Some(('\r', _)) => {
                        // `\r\n` first, then `\r` alone.
                        if self.t.get(pos + 1) == Some(&b'\n') && self.seq(seq, i + 1, pos + 2, k) {
                            return true;
                        }
                        pos += 1;
                    }
                    Some((ch, n)) if matches!(ch, '\n' | '\u{b}' | '\u{c}' | '\u{85}' | '\u{2028}' | '\u{2029}') => pos += n,
                    _ => return false,
                },
                Node::Group { alts, cap } => {
                    let cap = *cap as usize;
                    if cap == 0 || self.caps.is_empty() {
                        return self.alts(alts, pos, &mut |p| self.seq(seq, i + 1, p, k));
                    }
                    let start = pos;
                    return self.alts(alts, pos, &mut |p| {
                        let (s, e) = (&self.caps[2 * cap], &self.caps[2 * cap + 1]);
                        let saved = (s.get(), e.get());
                        s.set(start);
                        e.set(p);
                        if self.seq(seq, i + 1, p, k) {
                            return true;
                        }
                        s.set(saved.0);
                        e.set(saved.1);
                        false
                    });
                }
                Node::Atomic(alts) => match self.first_match_alts(alts, pos) {
                    Some(p) => pos = p,
                    None => return false,
                },
                Node::Look { behind, negative, alts, rmin, rmax } => {
                    let found = if *behind { self.behind(alts, pos, *rmin, *rmax) } else { self.alts(alts, pos, &mut |_| true) };
                    if found == *negative {
                        return false;
                    }
                }
                Node::Repeat { node, min, max, kind, atomic, memo } => {
                    return self.repeat(node, *min, *max, *kind, *atomic, *memo, pos, &mut |p| self.seq(seq, i + 1, p, k));
                }
                Node::BackRef { group, ci } => match self.backref(*group as usize, *ci, pos) {
                    Some(p) => pos = p,
                    None => return false,
                },
            }
            i += 1;
        }
    }

    fn first_match_alts(&self, alts: &[Vec<Node>], pos: usize) -> Option<usize> {
        let mut end = NONE;
        self.alts(alts, pos, &mut |p| {
            end = p;
            true
        })
        .then_some(end)
    }

    fn first_match(&self, node: &Node, pos: usize) -> Option<usize> {
        if let Node::Char(p) = node {
            return self.pred(p, pos);
        }
        let mut end = NONE;
        self.seq(std::slice::from_ref(node), 0, pos, &mut |p| {
            end = p;
            true
        })
        .then_some(end)
    }

    /// Java's `Dollar` / `UnixDollar`.
    fn dollar(&self, pos: usize, multiline: bool, unix: bool) -> bool {
        let t = self.t;
        let end = t.len();
        if unix {
            if pos < end {
                if t[pos] != b'\n' {
                    return false;
                }
                return multiline || pos == end - 1;
            }
            return true;
        }
        if !multiline {
            // Only at the end, or before a line terminator that ends the text.
            let rest = &t[pos..];
            let terminator_ends = match self.at(pos) {
                None => true,
                Some((ch, n)) => rest == b"\r\n" || (n == rest.len() && matches!(ch, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')),
            };
            if !terminator_ends {
                return false;
            }
        }
        match self.at(pos) {
            None => true,
            // Not between `\r` and `\n`.
            Some(('\n', _)) => !(pos > 0 && t[pos - 1] == b'\r'),
            Some((ch, _)) => matches!(ch, '\r' | '\u{85}' | '\u{2028}' | '\u{2029}'),
        }
    }

    /// Java's `Caret` / `UnixCaret` (MULTILINE `^`).
    fn caret(&self, pos: usize, unix: bool) -> bool {
        let t = self.t;
        // Never at the very end, even after a line terminator.
        if pos == t.len() {
            return false;
        }
        if pos > 0 {
            let Some((prev, _)) = self.before(pos) else { return false };
            if unix {
                return prev == '\n';
            }
            if !matches!(prev, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}') {
                return false;
            }
            if prev == '\r' && t[pos] == b'\n' {
                return false;
            }
        }
        true
    }

    /// Java's `Bound.check`: whether `pos` is a word boundary.
    fn bound(&self, pos: usize, unicode: bool) -> bool {
        let is_word = |ch: char| if unicode { unicode_word(ch) } else { ascii_word(ch) };
        let left = match self.before(pos) {
            Some((ch, n)) => is_word(ch) || (char_type(ch) == gc::NON_SPACING_MARK && self.has_base(pos - n)),
            None => false,
        };
        let right = match self.at(pos) {
            Some((ch, _)) => is_word(ch) || (char_type(ch) == gc::NON_SPACING_MARK && self.has_base(pos)),
            None => false,
        };
        left != right
    }

    /// Java's `hasBaseCharacter`: going back from the mark at `pos` over marks, a letter or digit.
    fn has_base(&self, mut pos: usize) -> bool {
        loop {
            let Some((ch, _)) = self.at(pos) else { return false };
            if crate::java::is_letter_or_digit(ch) {
                return true;
            }
            if char_type(ch) != gc::NON_SPACING_MARK {
                return false;
            }
            match self.before(pos) {
                Some((_, n)) => pos -= n,
                None => return false,
            }
        }
    }

    /// Lookbehind: the body must match from some start between `rmin` and `rmax` characters back
    /// to exactly `pos`, the nearest start first (Java's `Behind`, with its int arithmetic).
    fn behind(&self, alts: &[Vec<Node>], pos: usize, rmin: i32, rmax: i32) -> bool {
        let rmin = rmin.max(0) as usize;
        let back_max = if rmax >= 0 {
            rmax as usize
        } else {
            // Java's `rmax` overflowed: its `from = max(i - rmax, 0)` decides, in UTF-16 units.
            let units = std::str::from_utf8(&self.t[..pos]).map_or(0, crate::java::utf16_len) as i32;
            let from = units.wrapping_sub(rmax).max(0);
            if from > units - rmin as i32 {
                return false;
            }
            (units - from) as usize
        };
        let mut start = pos;
        for _ in 0..rmin {
            match self.before(start) {
                Some((_, n)) => start -= n,
                None => return false,
            }
        }
        let mut back = rmin;
        loop {
            if self.alts(alts, start, &mut |e| e == pos) {
                return true;
            }
            if back >= back_max {
                return false;
            }
            match self.before(start) {
                Some((_, n)) => start -= n,
                None => return false,
            }
            back += 1;
        }
    }

    fn backref(&self, group: usize, ci: u8, pos: usize) -> Option<usize> {
        if 2 * group + 1 >= self.caps.len() {
            return None;
        }
        let (s, e) = (self.caps[2 * group].get(), self.caps[2 * group + 1].get());
        if s == NONE || e == NONE {
            return None;
        }
        let want = &self.t[s..e];
        if ci == 0 {
            let end = pos + want.len();
            return (end <= self.t.len() && &self.t[pos..end] == want).then_some(end);
        }
        // SAFETY: a capture is a range of character boundaries of the text.
        let want = unsafe { std::str::from_utf8_unchecked(want) };
        let mut p = pos;
        for c1 in want.chars() {
            let (c2, n) = self.at(p)?;
            if c1 != c2 {
                let same = if ci == 2 {
                    let (u1, u2) = (upper(c1), upper(c2));
                    u1 == u2 || lower(u1) == lower(u2)
                } else {
                    ascii_lower(c1 as u32) == ascii_lower(c2 as u32)
                };
                if !same {
                    return None;
                }
            }
            p += n;
        }
        Some(p)
    }

    #[allow(clippy::too_many_arguments)]
    fn repeat(&self, node: &Node, min: u32, max: u32, kind: Kind, atomic: bool, memo: u32, pos: usize, k: &mut K) -> bool {
        if let Node::Char(p) = node {
            return self.repeat_char(p, min, max, kind, pos, k);
        }
        if !atomic {
            return self.repeat_loop(&Loop { node, min, max, kind, memo }, 0, pos, k);
        }
        // The minimum first (Java's `Curly.match` / `GroupCurly.match`); an iteration that
        // matches nothing repeats identically.
        let cap = self.own_capture(node);
        let mut p = pos;
        let mut count = 0;
        while count < min {
            match self.first_match(node, p) {
                Some(e) if e == p => {
                    count = min;
                    break;
                }
                Some(e) => p = e,
                None => return false,
            }
            count += 1;
        }
        match kind {
            Kind::Greedy => self.repeat_greedy(node, cap, max, count, p, k),
            Kind::Possessive => {
                while count < max {
                    match self.first_match(node, p) {
                        Some(e) if e != p => p = e,
                        _ => break,
                    }
                    count += 1;
                }
                k(p)
            }
            Kind::Lazy => loop {
                if k(p) {
                    return true;
                }
                if count >= max {
                    return false;
                }
                match self.first_match(node, p) {
                    Some(e) if e != p => p = e,
                    _ => return false,
                }
                count += 1;
            },
        }
    }

    /// The capture slot pair of a quantified capturing group, when captures are kept.
    fn own_capture(&self, node: &Node) -> Option<usize> {
        match node {
            Node::Group { cap, .. } if *cap != 0 && !self.caps.is_empty() => Some(2 * *cap as usize),
            _ => None,
        }
    }

    fn set_capture(&self, cap: Option<usize>, start: usize, end: usize) {
        if let Some(c) = cap {
            self.caps[c].set(start);
            self.caps[c + 1].set(end);
        }
    }

    /// Greedy, each iteration a first match: Java's `Curly.match0` / `GroupCurly.match0`, a loop
    /// that backs off one iteration at a time while the iterations have one length, and recurses
    /// only where that length changes. The group's own capture follows the last iteration.
    fn repeat_greedy(&self, node: &Node, cap: Option<usize>, max: u32, mut j: u32, mut i: usize, k: &mut K) -> bool {
        let min = j;
        let saved = cap.map(|c| (self.caps[c].get(), self.caps[c + 1].get()));
        'once: {
            if j >= max {
                break 'once;
            }
            let Some(e) = self.first_match(node, i) else { break 'once };
            let len = e - i;
            if len == 0 {
                // An iteration that matches nothing ends the loop.
                break 'once;
            }
            loop {
                self.set_capture(cap, i, i + len);
                i += len;
                j += 1;
                if j >= max {
                    break;
                }
                match self.first_match(node, i) {
                    None => break,
                    Some(e) if e != i + len => {
                        if self.repeat_greedy(node, cap, max, j, i, k) {
                            return true;
                        }
                        break;
                    }
                    Some(_) => {}
                }
            }
            while j > min {
                if k(i) {
                    return true;
                }
                i -= len;
                self.set_capture(cap, i.wrapping_sub(len), i);
                j -= 1;
            }
        }
        if let (Some(c), Some((s, e))) = (cap, saved) {
            self.caps[c].set(s);
            self.caps[c + 1].set(e);
        }
        k(i)
    }

    /// After an iteration of a loop: an empty one ends it, else the next.
    fn loop_next(&self, l: &Loop, count: u32, start: usize, p: usize, k: &mut K) -> bool {
        if p == start {
            k(p)
        } else {
            self.repeat_loop(l, count + 1, p, k)
        }
    }

    /// A group the matcher may backtrack into (Java's `Loop`, `LazyLoop`, and `Branch` for `?`).
    fn repeat_loop(&self, l: &Loop, count: u32, pos: usize, k: &mut K) -> bool {
        let body = std::slice::from_ref(l.node);
        if count < l.min {
            return self.seq(body, 0, pos, &mut |p| self.loop_next(l, count, pos, p, k));
        }
        if l.kind == Kind::Lazy {
            if k(pos) {
                return true;
            }
            return count < l.max && self.seq(body, 0, pos, &mut |p| self.loop_next(l, count, pos, p, k));
        }
        if count < l.max {
            // Java's memo of positions from which another iteration failed: from there it goes on
            // with the rest at once (count >= 1 only: the first iteration is not remembered).
            let bit = (l.memo != 0 && count >= 1).then(|| {
                let w = (l.memo as usize - 1) * self.words + pos / 64;
                (&self.memo[w], 1u64 << (pos % 64))
            });
            if let Some((word, b)) = bit {
                if word.get() & b != 0 {
                    return k(pos);
                }
            }
            if self.seq(body, 0, pos, &mut |p| self.loop_next(l, count, pos, p, k)) {
                return true;
            }
            if let Some((word, b)) = bit {
                word.set(word.get() | b);
            }
        }
        k(pos)
    }

    /// A quantified single character: a loop, no recursion.
    fn repeat_char(&self, p: &Pred, min: u32, max: u32, kind: Kind, pos: usize, k: &mut K) -> bool {
        let mut at = pos;
        let mut n = 0u32;
        while n < min {
            match self.pred(p, at) {
                Some(e) => at = e,
                None => return false,
            }
            n += 1;
        }
        match kind {
            Kind::Lazy => loop {
                if k(at) {
                    return true;
                }
                if n >= max {
                    return false;
                }
                match self.pred(p, at) {
                    Some(e) => at = e,
                    None => return false,
                }
                n += 1;
            },
            Kind::Greedy | Kind::Possessive => {
                while n < max {
                    match self.pred(p, at) {
                        Some(e) => at = e,
                        None => break,
                    }
                    n += 1;
                }
                if kind == Kind::Possessive {
                    return k(at);
                }
                loop {
                    if k(at) {
                        return true;
                    }
                    if n == min {
                        return false;
                    }
                    let (_, len) = self.before(at).expect("a matched character");
                    at -= len;
                    n -= 1;
                }
            }
        }
    }
}

// --- tables, generated from JDK 21.0.6 (scratch generator: GenTables.java, see the hand-back) ------

/// Java's `Character.getType` for every code point: runs, each `start << 5 | type`.
static GC_RUNS: [u32; 4007] = [
    15, 1036, 1080, 1178, 1208, 1301, 1334, 1368, 1401, 1432, 1460, 1496, 1545, 1880, 1945, 2040, 2081, 2933, 2968, 2998, 3035, 3063, 3099, 3106, 3957, 3993,
    4022, 4057, 4079, 5132, 5176, 5210, 5340, 5368, 5403, 5436, 5445, 5501, 5529, 5552, 5596, 5627, 5660, 5689, 5707, 5787, 5794, 5848, 5915, 5931, 5957, 6014,
    6027, 6136, 6145, 6905, 6913, 7138, 7929, 7938, 8193, 8226, 8257, 8290, 8321, 8354, 8385, 8418, 8449, 8482, 8513, 8546, 8577, 8610, 8641, 8674, 8705, 8738,
    8769, 8802, 8833, 8866, 8897, 8930, 8961, 8994, 9025, 9058, 9089, 9122, 9153, 9186, 9217, 9250, 9281, 9314, 9345, 9378, 9409, 9442, 9473, 9506, 9537, 9570,
    9601, 9634, 9665, 9698, 9729, 9762, 9793, 9826, 9857, 9890, 9921, 9954, 10017, 10050, 10081, 10114, 10145, 10178, 10209, 10242, 10273, 10306, 10337, 10370,
    10401, 10434, 10465, 10498, 10561, 10594, 10625, 10658, 10689, 10722, 10753, 10786, 10817, 10850, 10881, 10914, 10945, 10978, 11009, 11042, 11073, 11106,
    11137, 11170, 11201, 11234, 11265, 11298, 11329, 11362, 11393, 11426, 11457, 11490, 11521, 11554, 11585, 11618, 11649, 11682, 11713, 11746, 11777, 11810,
    11841, 11874, 11905, 11938, 11969, 12002, 12033, 12098, 12129, 12162, 12193, 12226, 12321, 12386, 12417, 12450, 12481, 12546, 12577, 12674, 12737, 12866,
    12897, 12962, 12993, 13090, 13185, 13250, 13281, 13346, 13377, 13410, 13441, 13474, 13505, 13570, 13601, 13634, 13697, 13730, 13761, 13826, 13857, 13954,
    13985, 14018, 14049, 14114, 14181, 14209, 14242, 14341, 14465, 14499, 14530, 14561, 14595, 14626, 14657, 14691, 14722, 14753, 14786, 14817, 14850, 14881,
    14914, 14945, 14978, 15009, 15042, 15073, 15106, 15137, 15170, 15201, 15234, 15297, 15330, 15361, 15394, 15425, 15458, 15489, 15522, 15553, 15586, 15617,
    15650, 15681, 15714, 15745, 15778, 15809, 15842, 15905, 15939, 15970, 16001, 16034, 16065, 16162, 16193, 16226, 16257, 16290, 16321, 16354, 16385, 16418,
    16449, 16482, 16513, 16546, 16577, 16610, 16641, 16674, 16705, 16738, 16769, 16802, 16833, 16866, 16897, 16930, 16961, 16994, 17025, 17058, 17089, 17122,
    17153, 17186, 17217, 17250, 17281, 17314, 17345, 17378, 17409, 17442, 17473, 17506, 17537, 17570, 17601, 17634, 17665, 17698, 17729, 17762, 17793, 17826,
    17857, 17890, 17921, 17954, 17985, 18018, 18241, 18306, 18337, 18402, 18465, 18498, 18529, 18658, 18689, 18722, 18753, 18786, 18817, 18850, 18881, 18914,
    21125, 21154, 22020, 22619, 22724, 23131, 23556, 23739, 23940, 23995, 24004, 24059, 24582, 28161, 28194, 28225, 28258, 28292, 28347, 28353, 28386, 28416,
    28484, 28514, 28632, 28641, 28672, 28827, 28865, 28920, 28929, 29024, 29057, 29088, 29121, 29186, 29217, 29760, 29793, 30082, 31201, 31234, 31297, 31394,
    31489, 31522, 31553, 31586, 31617, 31650, 31681, 31714, 31745, 31778, 31809, 31842, 31873, 31906, 31937, 31970, 32001, 32034, 32065, 32098, 32129, 32162,
    32193, 32226, 32385, 32418, 32473, 32481, 32514, 32545, 32610, 32673, 34306, 35841, 35874, 35905, 35938, 35969, 36002, 36033, 36066, 36097, 36130, 36161,
    36194, 36225, 36258, 36289, 36322, 36353, 36386, 36417, 36450, 36481, 36514, 36545, 36578, 36609, 36642, 36673, 36706, 36737, 36770, 36801, 36834, 36865,
    36898, 36956, 36966, 37127, 37185, 37218, 37249, 37282, 37313, 37346, 37377, 37410, 37441, 37474, 37505, 37538, 37569, 37602, 37633, 37666, 37697, 37730,
    37761, 37794, 37825, 37858, 37889, 37922, 37953, 37986, 38017, 38050, 38081, 38114, 38145, 38178, 38209, 38242, 38273, 38306, 38337, 38370, 38401, 38434,
    38465, 38498, 38529, 38562, 38593, 38626, 38657, 38690, 38721, 38754, 38785, 38818, 38849, 38882, 38913, 38978, 39009, 39042, 39073, 39106, 39137, 39170,
    39201, 39234, 39265, 39298, 39329, 39362, 39425, 39458, 39489, 39522, 39553, 39586, 39617, 39650, 39681, 39714, 39745, 39778, 39809, 39842, 39873, 39906,
    39937, 39970, 40001, 40034, 40065, 40098, 40129, 40162, 40193, 40226, 40257, 40290, 40321, 40354, 40385, 40418, 40449, 40482, 40513, 40546, 40577, 40610,
    40641, 40674, 40705, 40738, 40769, 40802, 40833, 40866, 40897, 40930, 40961, 40994, 41025, 41058, 41089, 41122, 41153, 41186, 41217, 41250, 41281, 41314,
    41345, 41378, 41409, 41442, 41473, 41506, 41537, 41570, 41601, 41634, 41665, 41698, 41729, 41762, 41793, 41826, 41857, 41890, 41921, 41954, 41985, 42018,
    42049, 42082, 42113, 42146, 42177, 42210, 42241, 42274, 42305, 42338, 42369, 42402, 42433, 42466, 42496, 42529, 43744, 43812, 43864, 44034, 45368, 45396,
    45408, 45500, 45562, 45568, 45606, 47060, 47078, 47128, 47142, 47224, 47238, 47320, 47334, 47360, 47621, 48480, 48613, 48760, 48800, 49168, 49369, 49464,
    49530, 49560, 49628, 49670, 50040, 50064, 50104, 50181, 51204, 51237, 51558, 52233, 52568, 52677, 52742, 52773, 55960, 55973, 56006, 56240, 56284, 56294,
    56484, 56550, 56636, 56646, 56773, 56841, 57157, 57276, 57317, 57368, 57792, 57840, 57861, 57894, 57925, 58886, 59744, 59813, 62662, 63013, 63040, 63497,
    63813, 64870, 65156, 65244, 65272, 65348, 65376, 65446, 65498, 65541, 66246, 66372, 66406, 66692, 66726, 66820, 66854, 67008, 67096, 67552, 67589, 68390,
    68480, 68568, 68576, 68613, 68960, 69125, 69915, 69925, 70112, 70160, 70208, 70406, 70661, 71972, 72006, 72784, 72806, 73832, 73861, 75590, 75624, 75654,
    75685, 75720, 75814, 76072, 76198, 76232, 76293, 76326, 76549, 76870, 76952, 77001, 77336, 77348, 77381, 77862, 77896, 77952, 77989, 78240, 78309, 78368,
    78437, 79136, 79173, 79392, 79429, 79456, 79557, 79680, 79750, 79781, 79816, 79910, 80032, 80104, 80160, 80232, 80294, 80325, 80352, 80616, 80640, 80773,
    80832, 80869, 80966, 81024, 81097, 81413, 81498, 81547, 81756, 81786, 81797, 81848, 81862, 81888, 81958, 82024, 82048, 82085, 82272, 82405, 82464, 82533,
    83232, 83269, 83488, 83525, 83584, 83621, 83680, 83717, 83776, 83846, 83872, 83912, 84006, 84064, 84198, 84256, 84326, 84416, 84518, 84544, 84773, 84896,
    84933, 84960, 85193, 85510, 85573, 85670, 85720, 85728, 86054, 86120, 86144, 86181, 86464, 86501, 86592, 86629, 87328, 87365, 87584, 87621, 87680, 87717,
    87872, 87942, 87973, 88008, 88102, 88256, 88294, 88360, 88384, 88424, 88486, 88512, 88581, 88608, 89093, 89158, 89216, 89289, 89624, 89658, 89664, 89893,
    89926, 90112, 90150, 90184, 90240, 90277, 90528, 90597, 90656, 90725, 91424, 91461, 91680, 91717, 91776, 91813, 91968, 92038, 92069, 92104, 92134, 92168,
    92198, 92320, 92392, 92448, 92520, 92582, 92608, 92838, 92904, 92928, 93061, 93120, 93157, 93254, 93312, 93385, 93724, 93733, 93771, 93952, 94278, 94309,
    94336, 94373, 94560, 94661, 94752, 94789, 94912, 95013, 95072, 95109, 95136, 95173, 95232, 95333, 95392, 95493, 95584, 95685, 96064, 96200, 96262, 96296,
    96352, 96456, 96544, 96584, 96678, 96704, 96773, 96800, 97000, 97024, 97481, 97803, 97916, 98106, 98140, 98144, 98310, 98344, 98438, 98469, 98720, 98757,
    98848, 98885, 99616, 99653, 100160, 100230, 100261, 100294, 100392, 100512, 100550, 100640, 100678, 100800, 101030, 101088, 101125, 101216, 101285, 101312,
    101381, 101446, 101504, 101577, 101888, 102136, 102155, 102396, 102405, 102438, 102472, 102552, 102565, 102816, 102853, 102944, 102981, 103712, 103749,
    104064, 104101, 104256, 104326, 104357, 104392, 104422, 104456, 104608, 104646, 104680, 104736, 104776, 104838, 104896, 105128, 105184, 105381, 105440,
    105477, 105542, 105600, 105673, 105984, 106021, 106088, 106112, 106502, 106568, 106629, 106912, 106949, 107040, 107077, 108390, 108453, 108488, 108582,
    108704, 108744, 108832, 108872, 108966, 108997, 109052, 109056, 109189, 109288, 109323, 109541, 109638, 109696, 109769, 110091, 110396, 110405, 110592,
    110630, 110664, 110720, 110757, 111328, 111429, 112192, 112229, 112512, 112549, 112576, 112645, 112864, 112966, 112992, 113128, 113222, 113312, 113350,
    113376, 113416, 113664, 113865, 114176, 114248, 114328, 114336, 114725, 116262, 116293, 116358, 116576, 116730, 116741, 116932, 116966, 117240, 117257,
    117592, 117632, 118821, 118880, 118917, 118944, 118981, 119136, 119173, 119936, 119973, 120000, 120037, 120358, 120389, 120454, 120741, 120768, 120837,
    120992, 121028, 121056, 121094, 121312, 121353, 121664, 121733, 121856, 122885, 122940, 123032, 123516, 123544, 123580, 123654, 123740, 123913, 124235,
    124572, 124582, 124636, 124646, 124700, 124710, 124757, 124790, 124821, 124854, 124872, 124933, 125184, 125221, 126368, 126502, 126952, 126982, 127160,
    127174, 127237, 127398, 127744, 127782, 128928, 128988, 129222, 129276, 129440, 129500, 129560, 129724, 129848, 129888, 131077, 132456, 132518, 132648,
    132678, 132872, 132902, 132968, 133030, 133093, 133129, 133464, 133637, 133832, 133894, 133957, 134086, 134181, 134216, 134309, 134376, 134597, 134694,
    134821, 135238, 135272, 135334, 135400, 135590, 135621, 135656, 135689, 136008, 136102, 136156, 136193, 137408, 137441, 137472, 137633, 137664, 137730,
    139128, 139140, 139170, 139269, 149792, 149829, 149952, 150021, 150240, 150277, 150304, 150341, 150464, 150533, 151840, 151877, 152000, 152069, 153120,
    153157, 153280, 153349, 153568, 153605, 153632, 153669, 153792, 153861, 154336, 154373, 156192, 156229, 156352, 156421, 158560, 158630, 158744, 159019,
    159648, 159749, 160284, 160576, 160769, 163520, 163586, 163776, 163860, 163877, 183740, 183768, 183781, 184332, 184357, 185205, 185238, 185248, 185349,
    187768, 187850, 187941, 188192, 188421, 188998, 189096, 189120, 189413, 190022, 190088, 190136, 190176, 190469, 191046, 191104, 191493, 191904, 191941,
    192032, 192070, 192128, 192517, 194182, 194248, 194278, 194504, 194758, 194792, 194854, 195224, 195300, 195352, 195450, 195461, 195494, 195520, 195593,
    195904, 196107, 196416, 196632, 196820, 196856, 196966, 197072, 197094, 197129, 197440, 197637, 198756, 198789, 200480, 200709, 200870, 200933, 202022,
    202053, 202080, 202245, 204480, 204805, 205792, 205830, 205928, 206054, 206120, 206208, 206344, 206406, 206440, 206630, 206720, 206876, 206880, 207000,
    207049, 207365, 208320, 208389, 208544, 208901, 210304, 210437, 211264, 211465, 211787, 211808, 211932, 212997, 213734, 213800, 213862, 213888, 213976,
    214021, 215720, 215750, 215784, 215814, 216032, 216070, 216104, 216134, 216168, 216230, 216488, 216678, 216992, 217062, 217097, 217408, 217609, 217920,
    218136, 218340, 218392, 218560, 218630, 219079, 219110, 219616, 221190, 221320, 221349, 222854, 222888, 222918, 223080, 223110, 223144, 223302, 223336,
    223397, 223648, 223753, 224088, 224316, 224614, 224924, 225208, 225248, 225286, 225352, 225381, 226344, 226374, 226504, 226566, 226632, 226662, 226757,
    226825, 227141, 228550, 228584, 228614, 228680, 228774, 228808, 228838, 228936, 228992, 229272, 229381, 230536, 230790, 231048, 231110, 231168, 231288,
    231433, 231744, 231845, 231945, 232261, 233220, 233432, 233474, 233760, 233985, 235360, 235425, 235544, 235776, 236038, 236152, 236166, 236584, 236614,
    236837, 236966, 236997, 237190, 237221, 237288, 237318, 237381, 237408, 237570, 238980, 240994, 241412, 241442, 242532, 243718, 245761, 245794, 245825,
    245858, 245889, 245922, 245953, 245986, 246017, 246050, 246081, 246114, 246145, 246178, 246209, 246242, 246273, 246306, 246337, 246370, 246401, 246434,
    246465, 246498, 246529, 246562, 246593, 246626, 246657, 246690, 246721, 246754, 246785, 246818, 246849, 246882, 246913, 246946, 246977, 247010, 247041,
    247074, 247105, 247138, 247169, 247202, 247233, 247266, 247297, 247330, 247361, 247394, 247425, 247458, 247489, 247522, 247553, 247586, 247617, 247650,
    247681, 247714, 247745, 247778, 247809, 247842, 247873, 247906, 247937, 247970, 248001, 248034, 248065, 248098, 248129, 248162, 248193, 248226, 248257,
    248290, 248321, 248354, 248385, 248418, 248449, 248482, 248513, 248546, 248577, 248610, 248641, 248674, 248705, 248738, 248769, 248802, 248833, 248866,
    248897, 248930, 248961, 248994, 249025, 249058, 249089, 249122, 249153, 249186, 249217, 249250, 249281, 249314, 249345, 249378, 249409, 249442, 249473,
    249506, 249537, 249570, 249601, 249634, 249665, 249698, 249729, 249762, 249793, 249826, 249857, 249890, 249921, 249954, 249985, 250018, 250049, 250082,
    250113, 250146, 250177, 250210, 250241, 250274, 250305, 250338, 250369, 250402, 250433, 250466, 250497, 250530, 250817, 250850, 250881, 250914, 250945,
    250978, 251009, 251042, 251073, 251106, 251137, 251170, 251201, 251234, 251265, 251298, 251329, 251362, 251393, 251426, 251457, 251490, 251521, 251554,
    251585, 251618, 251649, 251682, 251713, 251746, 251777, 251810, 251841, 251874, 251905, 251938, 251969, 252002, 252033, 252066, 252097, 252130, 252161,
    252194, 252225, 252258, 252289, 252322, 252353, 252386, 252417, 252450, 252481, 252514, 252545, 252578, 252609, 252642, 252673, 252706, 252737, 252770,
    252801, 252834, 252865, 252898, 252929, 252962, 252993, 253026, 253057, 253090, 253121, 253154, 253185, 253218, 253249, 253282, 253313, 253346, 253377,
    253410, 253441, 253474, 253505, 253538, 253569, 253602, 253633, 253666, 253697, 253730, 253761, 253794, 253825, 253858, 253889, 253922, 254209, 254466,
    254656, 254721, 254912, 254978, 255233, 255490, 255745, 256002, 256192, 256257, 256448, 256514, 256768, 256801, 256832, 256865, 256896, 256929, 256960,
    256993, 257026, 257281, 257538, 257984, 258050, 258307, 258562, 258819, 259074, 259331, 259586, 259744, 259778, 259841, 259971, 260027, 260034, 260091,
    260162, 260256, 260290, 260353, 260483, 260539, 260610, 260736, 260802, 260865, 260992, 261051, 261122, 261377, 261563, 261632, 261698, 261792, 261826,
    261889, 262019, 262075, 262112, 262156, 262512, 262676, 262872, 262941, 262974, 262997, 263037, 263102, 263125, 263165, 263192, 263437, 263470, 263504,
    263660, 263704, 263997, 264030, 264056, 264183, 264248, 264345, 264373, 264406, 264440, 264793, 264824, 264855, 264888, 265196, 265232, 265376, 265424,
    265739, 265764, 265792, 265867, 266073, 266165, 266198, 266212, 266251, 266585, 266677, 266710, 266720, 266756, 267168, 267290, 268320, 268806, 269223,
    269350, 269383, 269478, 269856, 270364, 270401, 270460, 270561, 270620, 270658, 270689, 270786, 270849, 270946, 271004, 271009, 271068, 271129, 271137,
    271324, 271489, 271548, 271553, 271612, 271617, 271676, 271681, 271836, 271842, 271873, 272002, 272037, 272162, 272220, 272258, 272321, 272409, 272545,
    272578, 272732, 272761, 272796, 272834, 272892, 272907, 273418, 274529, 274562, 274602, 274731, 274780, 274816, 274969, 275132, 275289, 275356, 275481,
    275516, 275577, 275612, 275673, 275708, 275929, 275964, 276953, 277020, 277081, 277116, 277145, 277180, 278169, 286748, 286997, 287030, 287061, 287094,
    287132, 287769, 287836, 288053, 288086, 288124, 290713, 290748, 291705, 292508, 293785, 293980, 296160, 296988, 297312, 297995, 299932, 302411, 303132,
    308985, 309020, 309305, 309340, 311065, 311324, 314873, 314908, 322837, 322870, 322901, 322934, 322965, 322998, 323029, 323062, 323093, 323126, 323157,
    323190, 323221, 323254, 323275, 324252, 325657, 325813, 325846, 325881, 326869, 326902, 326933, 326966, 326997, 327030, 327061, 327094, 327125, 327158,
    327193, 327708, 335897, 340085, 340118, 340149, 340182, 340213, 340246, 340277, 340310, 340341, 340374, 340405, 340438, 340469, 340502, 340533, 340566,
    340597, 340630, 340661, 340694, 340725, 340758, 340793, 342805, 342838, 342869, 342902, 342937, 343957, 343990, 344025, 352284, 353817, 354492, 354553,
    354748, 355968, 356060, 357056, 357116, 360449, 361986, 363521, 363554, 363585, 363682, 363745, 363778, 363809, 363842, 363873, 363906, 363937, 364066,
    364097, 364130, 364193, 364226, 364420, 364481, 364578, 364609, 364642, 364673, 364706, 364737, 364770, 364801, 364834, 364865, 364898, 364929, 364962,
    364993, 365026, 365057, 365090, 365121, 365154, 365185, 365218, 365249, 365282, 365313, 365346, 365377, 365410, 365441, 365474, 365505, 365538, 365569,
    365602, 365633, 365666, 365697, 365730, 365761, 365794, 365825, 365858, 365889, 365922, 365953, 365986, 366017, 366050, 366081, 366114, 366145, 366178,
    366209, 366242, 366273, 366306, 366337, 366370, 366401, 366434, 366465, 366498, 366529, 366562, 366593, 366626, 366657, 366690, 366721, 366754, 366785,
    366818, 366849, 366882, 366913, 366946, 366977, 367010, 367041, 367074, 367105, 367138, 367169, 367202, 367233, 367266, 367297, 367330, 367361, 367394,
    367425, 367458, 367489, 367522, 367553, 367586, 367617, 367650, 367681, 367714, 367804, 367969, 368002, 368033, 368066, 368102, 368193, 368226, 368256,
    368440, 368555, 368600, 368642, 369856, 369890, 369920, 370082, 370112, 370181, 371968, 372196, 372248, 372256, 372710, 372741, 373472, 373765, 373984,
    374021, 374240, 374277, 374496, 374533, 374752, 374789, 375008, 375045, 375264, 375301, 375520, 375557, 375776, 375814, 376856, 376925, 376958, 376989,
    377022, 377048, 377149, 377182, 377208, 377245, 377278, 377304, 377588, 377624, 377684, 377720, 377757, 377790, 377816, 377885, 377918, 377941, 377974,
    378005, 378038, 378069, 378102, 378133, 378166, 378200, 378340, 378392, 378708, 378776, 378900, 378936, 378965, 379000, 379420, 379480, 379573, 379606,
    379637, 379670, 379701, 379734, 379765, 379798, 379828, 379840, 380956, 381760, 381820, 384640, 385052, 391872, 392732, 393088, 393228, 393272, 393372,
    393380, 393413, 393450, 393493, 393526, 393557, 393590, 393621, 393654, 393685, 393718, 393749, 393782, 393820, 393877, 393910, 393941, 393974, 394005,
    394038, 394069, 394102, 394132, 394165, 394198, 394268, 394282, 394566, 394696, 394772, 394788, 394972, 395018, 395108, 395141, 395192, 395228, 395264,
    395301, 398048, 398118, 398203, 398244, 398309, 398356, 398373, 401272, 401284, 401381, 401408, 401573, 402944, 402981, 405984, 406044, 406091, 406236,
    406533, 407580, 408704, 409093, 409628, 410592, 410635, 410972, 411915, 412188, 412203, 412700, 413707, 414044, 415275, 415772, 425989, 636956, 638981,
    1311396, 1311429, 1348000, 1348124, 1349856, 1350149, 1351428, 1351640, 1351685, 1360260, 1360312, 1360389, 1360905, 1361221, 1361280, 1361921, 1361954,
    1361985, 1362018, 1362049, 1362082, 1362113, 1362146, 1362177, 1362210, 1362241, 1362274, 1362305, 1362338, 1362369, 1362402, 1362433, 1362466, 1362497,
    1362530, 1362561, 1362594, 1362625, 1362658, 1362689, 1362722, 1362753, 1362786, 1362817, 1362850, 1362881, 1362914, 1362945, 1362978, 1363009, 1363042,
    1363073, 1363106, 1363137, 1363170, 1363201, 1363234, 1363265, 1363298, 1363329, 1363362, 1363397, 1363430, 1363463, 1363576, 1363590, 1363928, 1363940,
    1363969, 1364002, 1364033, 1364066, 1364097, 1364130, 1364161, 1364194, 1364225, 1364258, 1364289, 1364322, 1364353, 1364386, 1364417, 1364450, 1364481,
    1364514, 1364545, 1364578, 1364609, 1364642, 1364673, 1364706, 1364737, 1364770, 1364801, 1364834, 1364868, 1364934, 1364997, 1367242, 1367558, 1367640,
    1367808, 1368091, 1368804, 1369115, 1369153, 1369186, 1369217, 1369250, 1369281, 1369314, 1369345, 1369378, 1369409, 1369442, 1369473, 1369506, 1369537,
    1369570, 1369665, 1369698, 1369729, 1369762, 1369793, 1369826, 1369857, 1369890, 1369921, 1369954, 1369985, 1370018, 1370049, 1370082, 1370113, 1370146,
    1370177, 1370210, 1370241, 1370274, 1370305, 1370338, 1370369, 1370402, 1370433, 1370466, 1370497, 1370530, 1370561, 1370594, 1370625, 1370658, 1370689,
    1370722, 1370753, 1370786, 1370817, 1370850, 1370881, 1370914, 1370945, 1370978, 1371009, 1371042, 1371073, 1371106, 1371137, 1371170, 1371201, 1371234,
    1371265, 1371298, 1371329, 1371362, 1371393, 1371426, 1371457, 1371490, 1371521, 1371554, 1371585, 1371618, 1371652, 1371682, 1371937, 1371970, 1372001,
    1372034, 1372065, 1372130, 1372161, 1372194, 1372225, 1372258, 1372289, 1372322, 1372353, 1372386, 1372420, 1372475, 1372513, 1372546, 1372577, 1372610,
    1372645, 1372673, 1372706, 1372737, 1372770, 1372865, 1372898, 1372929, 1372962, 1372993, 1373026, 1373057, 1373090, 1373121, 1373154, 1373185, 1373218,
    1373249, 1373282, 1373313, 1373346, 1373377, 1373410, 1373441, 1373474, 1373505, 1373666, 1373697, 1373858, 1373889, 1373922, 1373953, 1373986, 1374017,
    1374050, 1374081, 1374114, 1374145, 1374178, 1374209, 1374242, 1374273, 1374306, 1374337, 1374466, 1374497, 1374530, 1374560, 1374721, 1374754, 1374784,
    1374818, 1374848, 1374882, 1374913, 1374946, 1374977, 1375010, 1375040, 1375812, 1375905, 1375938, 1375973, 1376004, 1376066, 1376101, 1376326, 1376357,
    1376454, 1376485, 1376614, 1376645, 1377384, 1377446, 1377512, 1377564, 1377670, 1377696, 1377803, 1378012, 1378074, 1378108, 1378112, 1378309, 1379992,
    1380096, 1380360, 1380421, 1382024, 1382534, 1382592, 1382872, 1382921, 1383232, 1383430, 1384005, 1384216, 1384293, 1384344, 1384357, 1384422, 1384457,
    1384773, 1385670, 1385944, 1385989, 1386726, 1387080, 1387136, 1387512, 1387525, 1388448, 1388550, 1388648, 1388677, 1390182, 1390216, 1390278, 1390408,
    1390470, 1390536, 1390648, 1391040, 1391076, 1391113, 1391424, 1391576, 1391621, 1391782, 1391812, 1391845, 1392137, 1392453, 1392608, 1392645, 1393958,
    1394152, 1394214, 1394280, 1394342, 1394400, 1394693, 1394790, 1394821, 1395078, 1395112, 1395136, 1395209, 1395520, 1395608, 1395717, 1396228, 1396261,
    1396476, 1396549, 1396584, 1396614, 1396648, 1396677, 1398278, 1398309, 1398342, 1398437, 1398502, 1398565, 1398726, 1398789, 1398822, 1398853, 1398880,
    1399653, 1399716, 1399768, 1399813, 1400168, 1400198, 1400264, 1400344, 1400389, 1400420, 1400488, 1400518, 1400544, 1400869, 1401056, 1401125, 1401312,
    1401381, 1401568, 1401861, 1402080, 1402117, 1402336, 1402370, 1403771, 1403780, 1403906, 1404196, 1404251, 1404288, 1404418, 1406981, 1408104, 1408166,
    1408200, 1408262, 1408296, 1408376, 1408392, 1408422, 1408448, 1408521, 1408832, 1409029, 1766528, 1766917, 1767648, 1767781, 1769344, 1769491, 1835026,
    2039813, 2051520, 2051589, 2054976, 2056194, 2056416, 2056802, 2056960, 2057125, 2057158, 2057189, 2057529, 2057541, 2057952, 2057989, 2058144, 2058181,
    2058208, 2058245, 2058304, 2058341, 2058400, 2058437, 2061915, 2062432, 2062949, 2074582, 2074613, 2074652, 2075141, 2077184, 2077253, 2078976, 2079228,
    2079232, 2080261, 2080666, 2080700, 2080774, 2081304, 2081525, 2081558, 2081592, 2081600, 2081798, 2082328, 2082356, 2082423, 2082485, 2082518, 2082549,
    2082582, 2082613, 2082646, 2082677, 2082710, 2082741, 2082774, 2082805, 2082838, 2082869, 2082902, 2082933, 2082966, 2083000, 2083061, 2083094, 2083128,
    2083255, 2083352, 2083424, 2083480, 2083604, 2083637, 2083670, 2083701, 2083734, 2083765, 2083798, 2083832, 2083929, 2083956, 2083993, 2084064, 2084120,
    2084154, 2084184, 2084224, 2084357, 2084512, 2084549, 2088864, 2088944, 2088960, 2089016, 2089114, 2089144, 2089237, 2089270, 2089304, 2089337, 2089368,
    2089396, 2089432, 2089481, 2089816, 2089881, 2089976, 2090017, 2090869, 2090904, 2090934, 2090971, 2090999, 2091035, 2091042, 2091893, 2091929, 2091958,
    2091993, 2092021, 2092054, 2092088, 2092117, 2092150, 2092184, 2092229, 2092548, 2092581, 2094020, 2094085, 2095072, 2095173, 2095360, 2095429, 2095616,
    2095685, 2095872, 2095941, 2096032, 2096154, 2096217, 2096251, 2096284, 2096314, 2096352, 2096412, 2096441, 2096572, 2096608, 2096944, 2097052, 2097088,
    2097157, 2097536, 2097573, 2098400, 2098437, 2099040, 2099077, 2099136, 2099173, 2099648, 2099717, 2100160, 2101253, 2105184, 2105368, 2105440, 2105579,
    2107008, 2107132, 2107402, 2109099, 2109244, 2109771, 2109852, 2109920, 2109980, 2110368, 2110492, 2110496, 2112028, 2113446, 2113472, 2117637, 2118560,
    2118661, 2120224, 2120710, 2120747, 2121600, 2121733, 2122763, 2122880, 2123173, 2123818, 2123845, 2124106, 2124128, 2124293, 2125510, 2125664, 2125829,
    2126784, 2126840, 2126853, 2128000, 2128133, 2128408, 2128426, 2128576, 2129921, 2131202, 2132485, 2134976, 2135049, 2135360, 2135553, 2136704, 2136834,
    2137984, 2138117, 2139392, 2139653, 2141312, 2141688, 2141697, 2142048, 2142081, 2142560, 2142593, 2142816, 2142849, 2142912, 2142946, 2143296, 2143330,
    2143808, 2143842, 2144064, 2144098, 2144160, 2146309, 2156256, 2156549, 2157248, 2157573, 2157824, 2158596, 2158784, 2158820, 2160160, 2160196, 2160480,
    2162693, 2162880, 2162949, 2162976, 2163013, 2164416, 2164453, 2164512, 2164613, 2164640, 2164709, 2165440, 2165496, 2165515, 2165765, 2166524, 2166571,
    2166789, 2167776, 2168043, 2168320, 2169861, 2170464, 2170501, 2170560, 2170731, 2170885, 2171595, 2171776, 2171896, 2171909, 2172736, 2172920, 2172928,
    2174981, 2176768, 2176907, 2176965, 2177035, 2177536, 2177611, 2179077, 2179110, 2179200, 2179238, 2179296, 2179462, 2179589, 2179712, 2179749, 2179840,
    2179877, 2180800, 2180870, 2180960, 2181094, 2181131, 2181408, 2181656, 2181920, 2182149, 2183083, 2183160, 2183173, 2184107, 2184192, 2185221, 2185500,
    2185509, 2186406, 2186464, 2186603, 2186776, 2186976, 2187269, 2188992, 2189112, 2189317, 2190016, 2190091, 2190341, 2190944, 2191115, 2191365, 2191936,
    2192184, 2192288, 2192683, 2192896, 2195461, 2197792, 2199553, 2201184, 2201602, 2203232, 2203467, 2203653, 2204806, 2204928, 2205193, 2205504, 2214923,
    2215904, 2215941, 2217280, 2217318, 2217396, 2217408, 2217477, 2217536, 2219942, 2220037, 2220971, 2221285, 2221312, 2221573, 2222278, 2222635, 2222776,
    2222912, 2223621, 2224198, 2224344, 2224448, 2225669, 2226347, 2226560, 2227205, 2227936, 2228232, 2228262, 2228296, 2228325, 2230022, 2230520, 2230720,
    2230859, 2231497, 2231814, 2231845, 2231910, 2231973, 2232000, 2232294, 2232392, 2232421, 2233864, 2233958, 2234088, 2234150, 2234232, 2234288, 2234328,
    2234438, 2234464, 2234800, 2234816, 2234885, 2235680, 2235913, 2236224, 2236422, 2236517, 2237670, 2237832, 2237862, 2238112, 2238153, 2238488, 2238597,
    2238632, 2238693, 2238720, 2238981, 2240102, 2240152, 2240197, 2240224, 2240518, 2240584, 2240613, 2242152, 2242246, 2242536, 2242597, 2242744, 2242854,
    2243000, 2243016, 2243046, 2243081, 2243397, 2243448, 2243461, 2243512, 2243584, 2243627, 2244256, 2244613, 2245184, 2245221, 2246024, 2246118, 2246216,
    2246278, 2246312, 2246342, 2246424, 2246598, 2246629, 2246694, 2246720, 2248709, 2248928, 2248965, 2248992, 2249029, 2249152, 2249189, 2249664, 2249701,
    2250040, 2250048, 2250245, 2251750, 2251784, 2251878, 2252128, 2252297, 2252608, 2252806, 2252872, 2252928, 2252965, 2253216, 2253285, 2253344, 2253413,
    2254112, 2254149, 2254368, 2254405, 2254464, 2254501, 2254656, 2254694, 2254757, 2254792, 2254854, 2254888, 2255008, 2255080, 2255136, 2255208, 2255296,
    2255365, 2255392, 2255592, 2255616, 2255781, 2255944, 2256000, 2256070, 2256288, 2256390, 2256544, 2260997, 2262696, 2262790, 2263048, 2263110, 2263208,
    2263238, 2263269, 2263416, 2263561, 2263896, 2263936, 2263992, 2264006, 2264037, 2264128, 2265093, 2266632, 2266726, 2266920, 2266950, 2266984, 2267110,
    2267176, 2267206, 2267269, 2267352, 2267365, 2267392, 2267657, 2267968, 2273285, 2274792, 2274886, 2275008, 2275080, 2275206, 2275272, 2275302, 2275384,
    2276101, 2276230, 2276288, 2277381, 2278920, 2279014, 2279272, 2279334, 2279368, 2279398, 2279480, 2279557, 2279584, 2279945, 2280256, 2280472, 2280864,
    2281477, 2282854, 2282888, 2282918, 2282952, 2283014, 2283208, 2283238, 2283269, 2283320, 2283328, 2283529, 2283840, 2285573, 2286432, 2286502, 2286600,
    2286662, 2286792, 2286822, 2286976, 2287113, 2287435, 2287512, 2287612, 2287621, 2287840, 2293765, 2295176, 2295270, 2295560, 2295590, 2295672, 2295680,
    2298881, 2299906, 2300937, 2301259, 2301536, 2301925, 2302176, 2302245, 2302272, 2302341, 2302592, 2302629, 2302688, 2302725, 2303496, 2303680, 2303720,
    2303776, 2303846, 2303912, 2303942, 2303973, 2304008, 2304037, 2304072, 2304102, 2304152, 2304224, 2304521, 2304832, 2307077, 2307328, 2307397, 2308648,
    2308742, 2308864, 2308934, 2309000, 2309126, 2309157, 2309208, 2309221, 2309256, 2309280, 2310149, 2310182, 2310501, 2311782, 2311976, 2312005, 2312038,
    2312184, 2312422, 2312448, 2312709, 2312742, 2312936, 2312998, 2313093, 2314566, 2314984, 2315014, 2315096, 2315173, 2315224, 2315360, 2315781, 2318112,
    2318360, 2318656, 2326533, 2326816, 2326853, 2328040, 2328070, 2328288, 2328326, 2328520, 2328550, 2328581, 2328632, 2328768, 2329097, 2329419, 2330016,
    2330136, 2330181, 2331136, 2331206, 2331904, 2331944, 2331974, 2332200, 2332230, 2332296, 2332326, 2332384, 2334725, 2334944, 2334981, 2335040, 2335077,
    2336294, 2336480, 2336582, 2336608, 2336646, 2336704, 2336742, 2336965, 2336998, 2337024, 2337289, 2337600, 2337797, 2337984, 2338021, 2338080, 2338117,
    2339144, 2339296, 2339334, 2339392, 2339432, 2339494, 2339528, 2339558, 2339589, 2339616, 2339849, 2340160, 2350085, 2350694, 2350760, 2350840, 2350880,
    2351110, 2351173, 2351208, 2351237, 2351648, 2351685, 2352776, 2352838, 2352992, 2353096, 2353158, 2353192, 2353222, 2353272, 2353673, 2353984, 2356741,
    2356768, 2357259, 2357948, 2358202, 2358332, 2358848, 2359288, 2359301, 2388800, 2392074, 2395616, 2395672, 2395808, 2396165, 2402432, 2486789, 2489912,
    2489952, 2490373, 2524688, 2525190, 2525221, 2525414, 2525888, 2654213, 2672864, 2949125, 2967328, 2967557, 2968544, 2968585, 2968896, 2969048, 2969093,
    2971616, 2971657, 2971968, 2972165, 2973120, 2973190, 2973368, 2973376, 2973701, 2975238, 2975480, 2975644, 2975748, 2975896, 2975932, 2975936, 2976265,
    2976576, 2976619, 2976832, 2976869, 2977536, 2977701, 2978304, 3000321, 3001346, 3002379, 3003128, 3003232, 3006469, 3008864, 3008998, 3009029, 3009064,
    3010816, 3011046, 3011172, 3011584, 3013636, 3013720, 3013732, 3013766, 3013792, 3014152, 3014208, 3014661, 3211008, 3211269, 3250880, 3252229, 3252512,
    3538436, 3538560, 3538596, 3538816, 3538852, 3538912, 3538949, 3548256, 3548741, 3548768, 3549701, 3549792, 3549861, 3549888, 3550341, 3550464, 3550725,
    3563392, 3637253, 3640672, 3640837, 3641248, 3641349, 3641632, 3641861, 3642176, 3642268, 3642278, 3642360, 3642384, 3642496, 3792902, 3794368, 3794438,
    3795168, 3795484, 3799168, 3801116, 3808960, 3809308, 3810528, 3810620, 3812520, 3812582, 3812700, 3812776, 3812976, 3813222, 3813500, 3813542, 3813788,
    3814726, 3814876, 3816800, 3817500, 3819590, 3819708, 3819712, 3823627, 3824256, 3824651, 3825280, 3825692, 3828448, 3828747, 3829536, 3833857, 3834690,
    3835521, 3836354, 3836576, 3836610, 3837185, 3838018, 3838849, 3838880, 3838913, 3838976, 3839041, 3839072, 3839137, 3839200, 3839265, 3839392, 3839425,
    3839682, 3839808, 3839842, 3839872, 3839906, 3840128, 3840162, 3840513, 3841346, 3842177, 3842240, 3842273, 3842400, 3842465, 3842720, 3842753, 3842976,
    3843010, 3843841, 3843904, 3843937, 3844064, 3844097, 3844256, 3844289, 3844320, 3844417, 3844640, 3844674, 3845505, 3846338, 3847169, 3848002, 3848833,
    3849666, 3850497, 3851330, 3852161, 3852994, 3853825, 3854658, 3855552, 3855617, 3856441, 3856450, 3857273, 3857282, 3857473, 3858297, 3858306, 3859129,
    3859138, 3859329, 3860153, 3860162, 3860985, 3860994, 3861185, 3862009, 3862018, 3862841, 3862850, 3863041, 3863865, 3863874, 3864697, 3864706, 3864897,
    3864930, 3864960, 3865033, 3866652, 3883014, 3884796, 3884902, 3886524, 3886758, 3886812, 3887238, 3887292, 3887352, 3887488, 3887974, 3888128, 3888166,
    3888640, 3923970, 3924293, 3924322, 3924960, 3925154, 3925344, 3932166, 3932384, 3932422, 3932960, 3933030, 3933248, 3933286, 3933344, 3933382, 3933536,
    3933700, 3935680, 3936742, 3936768, 3940357, 3941792, 3941894, 3942116, 3942336, 3942409, 3942720, 3942853, 3942908, 3942912, 3953157, 3954118, 3954144,
    3954693, 3956102, 3956233, 3956544, 3956730, 3956736, 3971589, 3972452, 3972486, 3972617, 3972928, 3996677, 3996896, 3996933, 3997056, 3997093, 3997152,
    3997189, 3997664, 3997701, 4004000, 4004075, 4004358, 4004576, 4005889, 4006978, 4008070, 4008292, 4008320, 4008457, 4008768, 4008920, 4008960, 4034091,
    4035996, 4036011, 4036122, 4036139, 4036256, 4038699, 4040156, 4040171, 4040640, 4046853, 4046976, 4047013, 4047872, 4047909, 4047968, 4048005, 4048032,
    4048101, 4048128, 4048165, 4048480, 4048517, 4048640, 4048677, 4048704, 4048741, 4048768, 4048965, 4048992, 4049125, 4049152, 4049189, 4049216, 4049253,
    4049280, 4049317, 4049408, 4049445, 4049504, 4049541, 4049568, 4049637, 4049664, 4049701, 4049728, 4049765, 4049792, 4049829, 4049856, 4049893, 4049920,
    4049957, 4050016, 4050053, 4050080, 4050149, 4050272, 4050309, 4050528, 4050565, 4050688, 4050725, 4050848, 4050885, 4050912, 4050949, 4051264, 4051301,
    4051840, 4052005, 4052096, 4052133, 4052288, 4052325, 4052864, 4054553, 4054592, 4063260, 4064640, 4064796, 4067968, 4068380, 4068832, 4068924, 4069376,
    4069436, 4069888, 4069948, 4071104, 4071435, 4071868, 4076992, 4078812, 4079712, 4080156, 4081536, 4081692, 4081952, 4082204, 4082240, 4082716, 4082880,
    4087836, 4095867, 4096028, 4119296, 4119452, 4119968, 4120092, 4120480, 4120604, 4124384, 4124540, 4127552, 4127772, 4128128, 4128284, 4128288, 4128796,
    4129152, 4129308, 4131072, 4131356, 4131648, 4131868, 4133120, 4133404, 4134336, 4134428, 4134464, 4136988, 4147840, 4148252, 4148672, 4148764, 4149152,
    4149276, 4149536, 4149788, 4151232, 4151292, 4151488, 4151772, 4152192, 4152348, 4152608, 4152860, 4153120, 4153372, 4158048, 4158108, 4159840, 4161033,
    4161344, 4194309, 5561344, 5562373, 5695296, 5695493, 5702592, 5702661, 5887040, 5887493, 6126624, 6225925, 6243264, 6291461, 6449504, 6449669, 6583808,
    29360176, 29360192, 29361168, 29364224, 29368326, 29376000, 31457298, 33554368, 33554450, 35651520,
];

/// Code points whose `Character.toUpperCase` differs from Rust's single-character mapping.
static UPPER_EXCEPTIONS: [(u32, u32); 82] = [
    (0x19b, 0x19b),
    (0x264, 0x264),
    (0x1c8a, 0x1c8a),
    (0x1f80, 0x1f88),
    (0x1f81, 0x1f89),
    (0x1f82, 0x1f8a),
    (0x1f83, 0x1f8b),
    (0x1f84, 0x1f8c),
    (0x1f85, 0x1f8d),
    (0x1f86, 0x1f8e),
    (0x1f87, 0x1f8f),
    (0x1f90, 0x1f98),
    (0x1f91, 0x1f99),
    (0x1f92, 0x1f9a),
    (0x1f93, 0x1f9b),
    (0x1f94, 0x1f9c),
    (0x1f95, 0x1f9d),
    (0x1f96, 0x1f9e),
    (0x1f97, 0x1f9f),
    (0x1fa0, 0x1fa8),
    (0x1fa1, 0x1fa9),
    (0x1fa2, 0x1faa),
    (0x1fa3, 0x1fab),
    (0x1fa4, 0x1fac),
    (0x1fa5, 0x1fad),
    (0x1fa6, 0x1fae),
    (0x1fa7, 0x1faf),
    (0x1fb3, 0x1fbc),
    (0x1fc3, 0x1fcc),
    (0x1ff3, 0x1ffc),
    (0xa7cd, 0xa7cd),
    (0xa7cf, 0xa7cf),
    (0xa7d3, 0xa7d3),
    (0xa7d5, 0xa7d5),
    (0xa7db, 0xa7db),
    (0x10d70, 0x10d70),
    (0x10d71, 0x10d71),
    (0x10d72, 0x10d72),
    (0x10d73, 0x10d73),
    (0x10d74, 0x10d74),
    (0x10d75, 0x10d75),
    (0x10d76, 0x10d76),
    (0x10d77, 0x10d77),
    (0x10d78, 0x10d78),
    (0x10d79, 0x10d79),
    (0x10d7a, 0x10d7a),
    (0x10d7b, 0x10d7b),
    (0x10d7c, 0x10d7c),
    (0x10d7d, 0x10d7d),
    (0x10d7e, 0x10d7e),
    (0x10d7f, 0x10d7f),
    (0x10d80, 0x10d80),
    (0x10d81, 0x10d81),
    (0x10d82, 0x10d82),
    (0x10d83, 0x10d83),
    (0x10d84, 0x10d84),
    (0x10d85, 0x10d85),
    (0x16ebb, 0x16ebb),
    (0x16ebc, 0x16ebc),
    (0x16ebd, 0x16ebd),
    (0x16ebe, 0x16ebe),
    (0x16ebf, 0x16ebf),
    (0x16ec0, 0x16ec0),
    (0x16ec1, 0x16ec1),
    (0x16ec2, 0x16ec2),
    (0x16ec3, 0x16ec3),
    (0x16ec4, 0x16ec4),
    (0x16ec5, 0x16ec5),
    (0x16ec6, 0x16ec6),
    (0x16ec7, 0x16ec7),
    (0x16ec8, 0x16ec8),
    (0x16ec9, 0x16ec9),
    (0x16eca, 0x16eca),
    (0x16ecb, 0x16ecb),
    (0x16ecc, 0x16ecc),
    (0x16ecd, 0x16ecd),
    (0x16ece, 0x16ece),
    (0x16ecf, 0x16ecf),
    (0x16ed0, 0x16ed0),
    (0x16ed1, 0x16ed1),
    (0x16ed2, 0x16ed2),
    (0x16ed3, 0x16ed3),
];
/// Code points whose `Character.toLowerCase` differs from Rust's single-character mapping.
static LOWER_EXCEPTIONS: [(u32, u32); 56] = [
    (0x130, 0x69),
    (0x1c89, 0x1c89),
    (0xa7cb, 0xa7cb),
    (0xa7cc, 0xa7cc),
    (0xa7ce, 0xa7ce),
    (0xa7d2, 0xa7d2),
    (0xa7d4, 0xa7d4),
    (0xa7da, 0xa7da),
    (0xa7dc, 0xa7dc),
    (0x10d50, 0x10d50),
    (0x10d51, 0x10d51),
    (0x10d52, 0x10d52),
    (0x10d53, 0x10d53),
    (0x10d54, 0x10d54),
    (0x10d55, 0x10d55),
    (0x10d56, 0x10d56),
    (0x10d57, 0x10d57),
    (0x10d58, 0x10d58),
    (0x10d59, 0x10d59),
    (0x10d5a, 0x10d5a),
    (0x10d5b, 0x10d5b),
    (0x10d5c, 0x10d5c),
    (0x10d5d, 0x10d5d),
    (0x10d5e, 0x10d5e),
    (0x10d5f, 0x10d5f),
    (0x10d60, 0x10d60),
    (0x10d61, 0x10d61),
    (0x10d62, 0x10d62),
    (0x10d63, 0x10d63),
    (0x10d64, 0x10d64),
    (0x10d65, 0x10d65),
    (0x16ea0, 0x16ea0),
    (0x16ea1, 0x16ea1),
    (0x16ea2, 0x16ea2),
    (0x16ea3, 0x16ea3),
    (0x16ea4, 0x16ea4),
    (0x16ea5, 0x16ea5),
    (0x16ea6, 0x16ea6),
    (0x16ea7, 0x16ea7),
    (0x16ea8, 0x16ea8),
    (0x16ea9, 0x16ea9),
    (0x16eaa, 0x16eaa),
    (0x16eab, 0x16eab),
    (0x16eac, 0x16eac),
    (0x16ead, 0x16ead),
    (0x16eae, 0x16eae),
    (0x16eaf, 0x16eaf),
    (0x16eb0, 0x16eb0),
    (0x16eb1, 0x16eb1),
    (0x16eb2, 0x16eb2),
    (0x16eb3, 0x16eb3),
    (0x16eb4, 0x16eb4),
    (0x16eb5, 0x16eb5),
    (0x16eb6, 0x16eb6),
    (0x16eb7, 0x16eb7),
    (0x16eb8, 0x16eb8),
];

#[cfg(test)]
mod tests {
    use super::Regex;

    /// What `java.util.regex` answered (JDK 21.0.6): a syntax error, or `matches()` and the first
    /// `find()` as byte offsets.
    enum J {
        Ok(bool, Option<(usize, usize)>),
        Err,
    }

    /// Patterns Java accepts that greenlight deliberately refuses (`Regex::new` errs, so a rule knows).
    const UNSUPPORTED: &[&str] = &["(?c)a", "\\X", "\\N{LATIN SMALL LETTER A}", "\\b{g}", "\\p{IsEmoji}", "\\p{IsIdeographic}", "\\p{javaMirrored}"];

    /// Generated by Cases.java (in the hand-back) from the real `Pattern`.
    #[rustfmt::skip]
    const JAVA: &[(&str, &str, J)] = &[
        ("[a-z][A-Za-z0-9]*", "fooBar1", J::Ok(true, Some((0, 7)))),
        ("[a-z][A-Za-z0-9]*", "FooBar", J::Ok(false, Some((1, 6)))),
        ("[a-z][A-Za-z0-9]*", "foo_bar", J::Ok(false, Some((0, 3)))),
        ("[A-Z][_A-Z0-9]*", "MAX_SIZE", J::Ok(true, Some((0, 8)))),
        ("(_)?[a-z][A-Za-z0-9]*", "_state", J::Ok(true, Some((0, 6)))),
        ("_?[A-Za-z][_A-Za-z0-9]*", "_X", J::Ok(true, Some((0, 2)))),
        ("[a-z]+(\\.[a-z][A-Za-z0-9]*)*", "com.example.app2", J::Ok(true, Some((0, 16)))),
        ("[a-z]+(\\.[a-z][A-Za-z0-9]*)*", "com.Example", J::Ok(false, Some((0, 3)))),
        ("[a-z][A-Za-z0-9]*|_", "_", J::Ok(true, Some((0, 1)))),
        ("_|(ignore|expected).*", "ignored", J::Ok(true, Some((0, 7)))),
        ("_|(ignore|expected).*", "e", J::Ok(false, None)),
        ("$^", "", J::Ok(true, Some((0, 0)))),
        ("$^", "a", J::Ok(false, None)),
        ("$^", "\u{a}", J::Ok(false, Some((0, 0)))),
        ("[A-Z][a-zA-Z0-9]*", "\u{dc}nicode", J::Ok(false, None)),
        ("FIXME:", "// FIXME: x", J::Ok(false, Some((3, 9)))),
        ("TODO:", "todo: x", J::Ok(false, None)),
        ("^\\s*(?i)REVIEW\\b", "  review this", J::Ok(false, Some((0, 8)))),
        ("^\\s*(?i)REVIEW\\b", "  reviewer", J::Ok(false, None)),
        ("(?i)todo", "// ToDo", J::Ok(false, Some((3, 7)))),
        ("^b", "a\u{a}b", J::Ok(false, None)),
        ("(?m)^b", "a\u{a}b", J::Ok(false, Some((2, 3)))),
        ("(?m)^", "", J::Ok(false, None)),
        ("^", "", J::Ok(true, Some((0, 0)))),
        ("(?m)^$", "a\u{a}", J::Ok(false, None)),
        ("^$", "a\u{a}", J::Ok(false, None)),
        ("(?m)^$", "a\u{a}\u{a}b", J::Ok(false, Some((2, 2)))),
        ("a$", "a\u{a}", J::Ok(false, Some((0, 1)))),
        ("a$", "a\u{d}\u{a}", J::Ok(false, Some((0, 1)))),
        ("a$", "a\u{d}", J::Ok(false, Some((0, 1)))),
        ("a$", "a\u{2028}", J::Ok(false, Some((0, 1)))),
        ("a$", "a\u{a}\u{a}", J::Ok(false, None)),
        ("(?m)a$", "a\u{d}b", J::Ok(false, Some((0, 1)))),
        ("(?m)a$b", "a\u{a}b", J::Ok(false, None)),
        ("a\\Z", "a\u{a}", J::Ok(false, Some((0, 1)))),
        ("a\\z", "a\u{a}", J::Ok(false, None)),
        ("a\\z", "a", J::Ok(true, Some((0, 1)))),
        ("\\Aa", "ba", J::Ok(false, None)),
        ("\\Ab", "ab", J::Ok(false, None)),
        ("(?m)^b", "a\u{d}\u{a}b", J::Ok(false, Some((3, 4)))),
        ("(?m)^\\nb", "a\u{d}\u{a}b", J::Ok(false, None)),
        ("(?m)$\\n", "a\u{d}\u{a}b", J::Ok(false, None)),
        ("(?d)a$", "a\u{d}", J::Ok(false, None)),
        ("(?d)(?m)^b", "a\u{d}b", J::Ok(false, None)),
        ("(?m)(?d)^b", "a\u{a}b", J::Ok(false, Some((2, 3)))),
        ("(?md)a$", "a\u{a}", J::Ok(false, Some((0, 1)))),
        ("\\Ga", "aa", J::Ok(false, Some((0, 1)))),
        ("(?m)x$", "x\u{85}", J::Ok(false, Some((0, 1)))),
        ("(?m)^y", "x\u{85}y", J::Ok(false, Some((3, 4)))),
        ("a.c", "abc", J::Ok(true, Some((0, 3)))),
        ("a.c", "a\u{a}c", J::Ok(false, None)),
        ("(?s)a.c", "a\u{a}c", J::Ok(true, Some((0, 3)))),
        ("a.c", "a\u{2029}c", J::Ok(false, None)),
        ("(?d)a.c", "a\u{d}c", J::Ok(true, Some((0, 3)))),
        ("a.c", "a\u{e9}c", J::Ok(true, Some((0, 4)))),
        ("a.c", "a\u{1f600}c", J::Ok(true, Some((0, 6)))),
        ("a(?i)b", "aB", J::Ok(true, Some((0, 2)))),
        ("a(?i)b", "AB", J::Ok(false, None)),
        ("(?i)a(?-i)b", "Ab", J::Ok(true, Some((0, 2)))),
        ("(?i)a(?-i)b", "AB", J::Ok(false, None)),
        ("((?i)a)b", "AB", J::Ok(false, None)),
        ("((?i)a)b", "Ab", J::Ok(true, Some((0, 2)))),
        ("(?i:a)b", "Ab", J::Ok(true, Some((0, 2)))),
        ("(?i:a)b", "AB", J::Ok(false, None)),
        ("a(?i)b|c", "C", J::Ok(true, Some((0, 1)))),
        ("(?im-s)^A.", "x\u{a}a\u{a}", J::Ok(false, None)),
        ("(?i)\u{e9}", "\u{c9}", J::Ok(false, None)),
        ("(?iu)\u{e9}", "\u{c9}", J::Ok(true, Some((0, 2)))),
        ("(?i)[\u{e9}]", "\u{c9}", J::Ok(false, None)),
        ("(?iu)[\u{e9}]", "\u{c9}", J::Ok(true, Some((0, 2)))),
        ("(?i)[a-c]+", "AbC", J::Ok(true, Some((0, 3)))),
        ("(?iu)[\u{e0}-\u{e9}]", "\u{c8}", J::Ok(true, Some((0, 2)))),
        ("(?i)[\u{e0}-\u{e9}]", "\u{c8}", J::Ok(false, None)),
        ("(?i)\\p{Lu}", "a", J::Ok(true, Some((0, 1)))),
        ("(?i)\\p{Lower}", "A", J::Ok(true, Some((0, 1)))),
        ("\\p{Lower}", "A", J::Ok(false, None)),
        ("(?iu)\u{131}", "I", J::Ok(true, Some((0, 1)))),
        ("(?iu)k", "\u{212a}", J::Ok(true, Some((0, 3)))),
        ("(?i)k", "\u{212a}", J::Ok(false, None)),
        ("(?iu)\u{df}", "SS", J::Ok(false, None)),
        ("(?x) a b # c\u{a} c", "abc", J::Ok(true, Some((0, 3)))),
        ("(?x)[ a]", " ", J::Ok(false, None)),
        ("(?x)a\\ b", "a b", J::Ok(true, Some((0, 3)))),
        ("(?x)a#b", "a", J::Ok(true, Some((0, 1)))),
        ("(?c)a", "a", J::Ok(true, Some((0, 1)))),
        ("(?U)\\w", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\w", "\u{e9}", J::Ok(false, None)),
        ("(?U)\\d", "\u{663}", J::Ok(true, Some((0, 2)))),
        ("\\d", "\u{663}", J::Ok(false, None)),
        ("(?Q)a", "a", J::Err),
        ("(?#c)a", "a", J::Err),
        ("(?<=a)b", "ab", J::Ok(false, Some((1, 2)))),
        ("(?<=a)b", "cb", J::Ok(false, None)),
        ("(?<!a)b", "ab", J::Ok(false, None)),
        ("(?<!a)b", "cb", J::Ok(false, Some((1, 2)))),
        ("(?<=ab|c)d", "abd", J::Ok(false, Some((2, 3)))),
        ("(?<=a{1,3})b", "aab", J::Ok(false, Some((2, 3)))),
        ("(?<=a*)b", "aab", J::Ok(false, Some((2, 3)))),
        ("(?<=a+)b", "aab", J::Ok(false, Some((2, 3)))),
        ("(?<=\\1)b", "b", J::Err),
        ("(?!test)[a-z]+", "prod", J::Ok(true, Some((0, 4)))),
        ("(?!test)[a-z]+", "testing", J::Ok(false, Some((1, 7)))),
        ("foo(?=bar)bar", "foobar", J::Ok(true, Some((0, 6)))),
        ("x(?=y)", "xz xy", J::Ok(false, Some((3, 4)))),
        ("(?<=^|,)a", "b,a", J::Ok(false, Some((2, 3)))),
        ("(a)\\1", "aa", J::Ok(true, Some((0, 2)))),
        ("(a)\\1", "ab", J::Ok(false, None)),
        ("(a)\\2", "aa", J::Ok(false, None)),
        ("(?i)(a)\\1", "aA", J::Ok(true, Some((0, 2)))),
        ("(?<n>a)\\k<n>", "aa", J::Ok(true, Some((0, 2)))),
        ("(?<n>a)\\k<m>", "aa", J::Err),
        ("(?<1n>a)", "a", J::Err),
        ("(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)\\11", "abcdefghijkk", J::Ok(true, Some((0, 12)))),
        ("(a)\\11", "aa1", J::Ok(true, Some((0, 3)))),
        ("(a*)b\\1", "aabaa", J::Ok(true, Some((0, 5)))),
        ("(a|b)*\\1", "abb", J::Ok(true, Some((0, 3)))),
        ("(?>a+)a", "aaa", J::Ok(false, None)),
        ("a++a", "aaa", J::Ok(false, None)),
        ("a*+b", "aab", J::Ok(true, Some((0, 3)))),
        ("(?>ab|a)b", "ab", J::Ok(false, None)),
        ("(ab|a)b", "ab", J::Ok(true, Some((0, 2)))),
        ("a?+a", "a", J::Ok(false, None)),
        ("(?:ab)*+ab", "abab", J::Ok(false, None)),
        ("a{1,2}+a", "aa", J::Ok(false, None)),
        ("a{2,3}", "aaa", J::Ok(true, Some((0, 3)))),
        ("a{2,3}", "aaaa", J::Ok(false, Some((0, 3)))),
        ("a{2}", "aa", J::Ok(true, Some((0, 2)))),
        ("a{2,}", "aaaaa", J::Ok(true, Some((0, 5)))),
        ("x{y", "x{y", J::Err),
        ("x{,2}", "x", J::Err),
        ("a{3,2}", "a", J::Err),
        ("{2}", "", J::Ok(true, Some((0, 0)))),
        ("a{2}{3}", "aa", J::Ok(true, Some((0, 2)))),
        ("*a", "a", J::Err),
        ("a**", "a", J::Err),
        ("a.*?b", "axxbxxb", J::Ok(true, Some((0, 4)))),
        ("(a|ab)(c|bcd)(d*)", "abcd", J::Ok(true, Some((0, 4)))),
        ("(a*)*b", "aaab", J::Ok(true, Some((0, 4)))),
        ("(a*)*b", "aaac", J::Ok(false, None)),
        ("(a?){3}", "", J::Ok(true, Some((0, 0)))),
        ("(a?){3}b", "ab", J::Ok(true, Some((0, 2)))),
        ("(?:a|)*b", "aab", J::Ok(true, Some((0, 3)))),
        ("(?:|a)*?b", "aab", J::Ok(true, Some((0, 3)))),
        ("[]a]+", "]a]", J::Ok(true, Some((0, 3)))),
        ("[a-]+", "a-a", J::Ok(true, Some((0, 3)))),
        ("[]", "]", J::Err),
        ("[^]]", "a", J::Ok(true, Some((0, 1)))),
        ("[a[bc]]+", "abc", J::Ok(true, Some((0, 3)))),
        ("[a-z&&[^b]]+", "acd", J::Ok(true, Some((0, 3)))),
        ("[a-z&&[^b]]+", "abc", J::Ok(false, Some((0, 1)))),
        ("[a-z&&def]", "e", J::Ok(true, Some((0, 1)))),
        ("[a-z&&def]", "a", J::Ok(false, None)),
        ("[&&a]", "a", J::Ok(true, Some((0, 1)))),
        ("[a&&]", "a", J::Ok(true, Some((0, 1)))),
        ("[a&b]", "&", J::Ok(true, Some((0, 1)))),
        ("[^a-c]+", "xyz", J::Ok(true, Some((0, 3)))),
        ("[\\w.-]+@[\\w-]+", "a.b-c@d_e", J::Ok(true, Some((0, 9)))),
        ("[\\d-z]+", "1-z", J::Ok(true, Some((0, 3)))),
        ("[a\\-z]", "-", J::Ok(true, Some((0, 1)))),
        ("[z-a]", "a", J::Err),
        ("[\\Q]\\E]", "]", J::Ok(true, Some((0, 1)))),
        ("[\\p{L}&&[^a]]", "b", J::Ok(true, Some((0, 1)))),
        ("[^\\p{L}]", "1", J::Ok(true, Some((0, 1)))),
        ("\\p{Lu}\\p{Ll}+", "\u{dc}ber", J::Ok(true, Some((0, 5)))),
        ("\\p{L}", "\u{345}", J::Ok(false, None)),
        ("\\p{IsAlphabetic}", "\u{345}", J::Ok(true, Some((0, 2)))),
        ("\\p{javaLetter}", "\u{345}", J::Ok(false, None)),
        ("\\p{Alpha}", "\u{e9}", J::Ok(false, None)),
        ("\\p{IsLatin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{InGreek}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{N}", "\u{bd}", J::Ok(true, Some((0, 2)))),
        ("\\p{Nd}", "\u{bd}", J::Ok(false, None)),
        ("\\p{Punct}", "\u{a1}", J::Ok(false, None)),
        ("\\p{P}", "\u{a1}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsPunctuation}", "_", J::Ok(true, Some((0, 1)))),
        ("\\p{Sc}", "$", J::Ok(true, Some((0, 1)))),
        ("\\pL", "x", J::Ok(true, Some((0, 1)))),
        ("\\PL", "1", J::Ok(true, Some((0, 1)))),
        ("\\p{Xx}", "a", J::Err),
        ("\\p{javaLowerCase}", "\u{aa}", J::Ok(true, Some((0, 2)))),
        ("\\p{Ll}", "\u{aa}", J::Ok(false, None)),
        ("\\p{gc=Lu}", "A", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLu}", "A", J::Ok(true, Some((0, 1)))),
        ("\\p{all}", "\u{a}", J::Ok(true, Some((0, 1)))),
        ("\\p{ASCII}", "\u{e9}", J::Ok(false, None)),
        ("\\p{Space}", "\u{a0}", J::Ok(false, None)),
        ("\\p{IsWhite_Space}", "\u{a0}", J::Ok(true, Some((0, 2)))),
        ("\\s", "\u{a0}", J::Ok(false, None)),
        ("\\s", "\u{b}", J::Ok(true, Some((0, 1)))),
        ("\\h", "\u{a0}", J::Ok(true, Some((0, 2)))),
        ("\\v", "\u{2028}", J::Ok(true, Some((0, 3)))),
        ("\\R", "\u{d}\u{a}", J::Ok(true, Some((0, 2)))),
        ("\\R\\n", "\u{d}\u{a}", J::Ok(true, Some((0, 2)))),
        ("\\X", "e\u{301}", J::Ok(true, Some((0, 3)))),
        ("\\N{LATIN SMALL LETTER A}", "a", J::Ok(true, Some((0, 1)))),
        ("[\\x41-\\x{5A}]", "Q", J::Ok(true, Some((0, 1)))),
        ("\\u00e9", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\0101", "A", J::Ok(true, Some((0, 1)))),
        ("\\cJ", "\u{a}", J::Ok(true, Some((0, 1)))),
        ("\\e", "\u{1b}", J::Ok(true, Some((0, 1)))),
        ("\\a", "\u{7}", J::Ok(true, Some((0, 1)))),
        ("\\i", "i", J::Err),
        ("\\y", "y", J::Err),
        ("\\<", "<", J::Ok(true, Some((0, 1)))),
        ("\\\u{e9}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\x4", "J", J::Err),
        ("\\Qa.b\\E", "a.b", J::Ok(true, Some((0, 3)))),
        ("\\Qa.b\\E", "axb", J::Ok(false, None)),
        ("\\Qa.b", "a.b", J::Ok(true, Some((0, 3)))),
        ("a\\Q\\E*", "aaa", J::Ok(true, Some((0, 3)))),
        ("\\Q1\\E{2}", "11", J::Ok(true, Some((0, 2)))),
        ("\\bfoo\\b", "a foo b", J::Ok(false, Some((2, 5)))),
        ("\\bfoo\\b", "afoob", J::Ok(false, None)),
        ("\\b\u{e9}", "\u{e9}", J::Ok(false, None)),
        ("a\\b", "a\u{e9}", J::Ok(false, Some((0, 1)))),
        ("(?U)a\\b", "a\u{e9}", J::Ok(false, None)),
        ("\\Bo", "foo", J::Ok(false, Some((1, 2)))),
        ("x\\b", "x\u{301}", J::Ok(false, None)),
        ("\\b", "", J::Ok(false, None)),
        ("\\b{g}", "a", J::Ok(false, Some((0, 0)))),
        ("(a", "a", J::Err),
        ("a)", "a", J::Err),
        ("[a", "a", J::Err),
        ("\\", "a", J::Err),
        ("(?<=a)", "a", J::Ok(false, Some((1, 1)))),
        ("[[:alpha:]]", "a", J::Ok(true, Some((0, 1)))),
        ("(?P<n>a)", "a", J::Err),
        ("a|*", "a", J::Err),
        ("(?", "a", J::Err),
        ("(?<=a*b*)c", "abc", J::Ok(false, None)),
        ("(?<=xa*)b", "xaab", J::Ok(false, Some((3, 4)))),
        ("(?<=a*?)b", "ab", J::Ok(false, Some((1, 2)))),
        ("(?<=(?:a|b){2})c", "abc", J::Err),
        ("(?<=(?:ab){1,2})c", "ababc", J::Ok(false, Some((4, 5)))),
        ("(?<=(ab)+)c", "abc", J::Err),
        ("(?<=a{2,})b", "aaab", J::Ok(false, Some((3, 4)))),
        ("(?<=.)x", "\u{1f600}x", J::Ok(false, Some((4, 5)))),
        ("\\R?\\n", "\u{d}\u{a}", J::Ok(false, Some((1, 2)))),
        ("(?:\\R)*\\n", "\u{d}\u{a}", J::Ok(false, Some((1, 2)))),
        ("(?:\\R|x)*\\n", "\u{d}\u{a}", J::Ok(true, Some((0, 2)))),
        ("(?:\\R){1}\\n", "\u{d}\u{a}", J::Ok(false, None)),
        ("(?>a|ab)c", "abc", J::Ok(false, None)),
        ("(a|ab)(?=c)", "abc", J::Ok(false, Some((0, 2)))),
        ("(?=(a+))a*b\\1", "baaabac", J::Ok(false, Some((3, 6)))),
        ("x*", "xxy", J::Ok(false, Some((0, 2)))),
        ("x*?", "xx", J::Ok(true, Some((0, 0)))),
        ("(?i)STRASSE", "strasse", J::Ok(true, Some((0, 7)))),
        ("(?iu)[k]", "\u{212a}", J::Ok(true, Some((0, 3)))),
        ("(?iu)[a-z]", "\u{212a}", J::Ok(true, Some((0, 3)))),
        ("(?i)[^a]", "A", J::Ok(false, None)),
        ("[\\p{Lu}&&[A-C]]", "B", J::Ok(true, Some((0, 1)))),
        ("[a&&[b]&c]", "a", J::Ok(true, Some((0, 1)))),
        ("[ab&&b-c]", "b", J::Ok(true, Some((0, 1)))),
        ("[a-c&&b]", "a", J::Ok(false, None)),
        ("a|b|", "c", J::Ok(false, Some((0, 0)))),
        ("(a)|b", "b", J::Ok(true, Some((0, 1)))),
        ("(?:a|b)*c", "ababc", J::Ok(true, Some((0, 5)))),
        ("\\p{IsLowercase}", "\u{aa}", J::Ok(true, Some((0, 2)))),
        ("\\p{javaDefined}", "\u{378}", J::Ok(false, None)),
        ("\\p{IsHex_Digit}", "\u{ff21}", J::Ok(true, Some((0, 3)))),
        ("\\p{Graph}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsAssigned}", "\u{378}", J::Ok(false, None)),
        ("\\p{LD}", "1", J::Ok(true, Some((0, 1)))),
        ("\\p{L1}", "\u{ff}", J::Ok(true, Some((0, 2)))),
        ("(?U)\\p{Alpha}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("(?U)\\p{Punct}", "\u{a1}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsEmoji}", "a", J::Ok(false, None)),
        ("\\p{javaMirrored}", "(", J::Ok(true, Some((0, 1)))),
        ("(?x) [ a - c ] + ", "b b", J::Ok(false, Some((0, 1)))),
        ("(?x)a {2}", "aa", J::Ok(true, Some((0, 2)))),
        ("(?x)\\Q a \\E", " a ", J::Ok(true, Some((0, 3)))),
        ("[\\Q-\\E]", "-", J::Ok(true, Some((0, 1)))),
        ("[a\\Q]\\E]+", "a]", J::Ok(true, Some((0, 2)))),
        ("\\012", "\u{a}", J::Ok(true, Some((0, 1)))),
        ("\\08", "\u{0}8", J::Err),
        ("\\c@", "\u{0}", J::Ok(true, Some((0, 1)))),
        ("[\\v-\\x0d]", "\u{c}", J::Ok(true, Some((0, 1)))),
        ("[\\x{1F600}]", "\u{1f600}", J::Ok(true, Some((0, 4)))),
        ("(a)|\\1", "a", J::Ok(true, Some((0, 1)))),
        ("(?:(a)|b)\\1", "ba", J::Ok(false, None)),
        ("(?:(a)|b)\\1", "aa", J::Ok(true, Some((0, 2)))),
        ("(a|ab)*+\\1", "aba", J::Ok(false, None)),
        ("(a|b)*?c", "abc", J::Ok(true, Some((0, 3)))),
        ("(?<=(a|bc))d", "bcd", J::Ok(false, Some((2, 3)))),
        ("(?<!^)x", "xx", J::Ok(false, Some((1, 2)))),
        ("(?<=a|bc|)x", "x", J::Ok(true, Some((0, 1)))),
        ("(?<=(?>a|ab))c", "abc", J::Ok(false, None)),
        ("(?<=\\Ga)b", "ab", J::Ok(false, Some((1, 2)))),
        ("(?<n>a)(?<n>b)", "ab", J::Err),
        ("\\k<n>(?<n>a)", "aa", J::Err),
        ("(?<n>a)|\\k<n>", "a", J::Ok(true, Some((0, 1)))),
        ("(a)(b)(c)(d)(e)(f)(g)(h)(i)\\10", "abcdefghia0", J::Ok(true, Some((0, 11)))),
        ("(?i)[^\\x{100}]", "\u{101}", J::Ok(true, Some((0, 2)))),
        ("(?iu)[^\\x{100}]", "\u{101}", J::Ok(false, None)),
        ("(?iu)\\x{100}", "\u{101}", J::Ok(true, Some((0, 2)))),
        ("(?i)\\x{100}", "\u{101}", J::Ok(false, None)),
        ("(?iu)[\u{100}-\u{105}]", "\u{101}", J::Ok(true, Some((0, 2)))),
        ("(?iu)[A-Z]", "\u{17f}", J::Ok(true, Some((0, 2)))),
        ("(?iu)s", "\u{17f}", J::Ok(true, Some((0, 2)))),
        ("(?iu)[s]", "\u{17f}", J::Ok(true, Some((0, 2)))),
        ("(?i)[s]", "\u{17f}", J::Ok(false, None)),
        (".", "\u{d}\u{a}", J::Ok(false, None)),
        ("(?s).", "\u{d}\u{a}", J::Ok(false, Some((0, 1)))),
        ("\\R{2}", "\u{d}\u{a}", J::Ok(false, None)),
        ("x(?=\\R)", "x\u{d}\u{a}", J::Ok(false, Some((0, 1)))),
        ("a\\b\\B", "a", J::Ok(false, None)),
        ("\\B", "", J::Ok(true, Some((0, 0)))),
        ("(?m)^a$", "a\u{2029}b", J::Ok(false, Some((0, 1)))),
        ("(?m)$", "a", J::Ok(false, Some((1, 1)))),
        ("$", "\u{a}\u{a}", J::Ok(false, Some((1, 1)))),
        ("\\Z", "\u{d}\u{a}", J::Ok(false, Some((0, 0)))),
        ("(?d)\\Z", "\u{a}", J::Ok(false, Some((0, 0)))),
        ("(?d)$", "a\u{d}\u{a}", J::Ok(false, Some((2, 2)))),
        ("(?:a*)+b", "aab", J::Ok(true, Some((0, 3)))),
        ("(?:a*)*", "aaa", J::Ok(true, Some((0, 3)))),
        ("(?:a|b|)+c", "abc", J::Ok(true, Some((0, 3)))),
        ("((a)|b)+\\2", "aba", J::Ok(true, Some((0, 3)))),
        ("(a?)+?b", "aab", J::Ok(true, Some((0, 3)))),
        ("a{0}b", "ab", J::Ok(false, Some((1, 2)))),
        ("(?:){5}", "", J::Ok(true, Some((0, 0)))),
        ("(?=a){2}a", "a", J::Ok(true, Some((0, 1)))),
        ("(?!a)*b", "b", J::Ok(true, Some((0, 1)))),
        ("(?>a*)*b", "aab", J::Ok(true, Some((0, 3)))),
        ("(?i)\\p{IsUppercase}", "a", J::Ok(true, Some((0, 1)))),
        ("(?i)\\p{javaUpperCase}", "a", J::Ok(true, Some((0, 1)))),
        ("(?i)\\p{Upper}", "a", J::Ok(true, Some((0, 1)))),
        ("(?i)\\p{Alpha}", "A", J::Ok(true, Some((0, 1)))),
        ("(?U)\\p{Lower}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("(?U)(?i)\\p{Lower}", "\u{c9}", J::Ok(true, Some((0, 2)))),
        ("(?i)\\w", "K", J::Ok(true, Some((0, 1)))),
        ("(?U)\\s", "\u{a0}", J::Ok(true, Some((0, 2)))),
        ("(?U)\\b\u{e9}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\p{L}+", "\u{e9}\u{1c5}x", J::Ok(true, Some((0, 5)))),
        ("[^\\n]+", "ab\u{a}cd", J::Ok(false, Some((0, 2)))),
        ("[\\[]", "[", J::Ok(true, Some((0, 1)))),
        ("[a-\\[]", "B", J::Err),
        ("[\\]-a]", "^", J::Ok(true, Some((0, 1)))),
        ("[-a]", "-", J::Ok(true, Some((0, 1)))),
        ("[a-c-e]", "-", J::Ok(true, Some((0, 1)))),
        ("x|(?i)Y", "y", J::Ok(true, Some((0, 1)))),
        ("(?i)x|Y", "y", J::Ok(true, Some((0, 1)))),
        ("(x|(?i)y)z", "YZ", J::Ok(false, None)),
        ("(x|(?i)y)z", "Yz", J::Ok(true, Some((0, 2)))),
        ("", "", J::Ok(true, Some((0, 0)))),
        ("", "abc", J::Ok(false, Some((0, 0)))),
        ("|", "x", J::Ok(false, Some((0, 0)))),
        ("a|", "b", J::Ok(false, Some((0, 0)))),
        ("(|a)", "a", J::Ok(true, Some((0, 0)))),
        ("\u{e9}+", "x\u{e9}\u{e9}", J::Ok(false, Some((1, 5)))),
        ("\u{1f600}", "x\u{1f600}", J::Ok(false, Some((1, 5)))),
        ("[\u{1f600}-\u{1f64f}]", "\u{1f603}", J::Ok(true, Some((0, 4)))),
        ("\\x{1F600}", "\u{1f600}", J::Ok(true, Some((0, 4)))),
        ("\\w+", "  ab_1 ", J::Ok(false, Some((2, 6)))),
        ("\\W", "a b", J::Ok(false, Some((1, 2)))),
        ("\\S+", " x\u{a0}y", J::Ok(false, Some((1, 5)))),
        ("\\D", "1a", J::Ok(false, Some((1, 2)))),
        // Unicode scripts and blocks (JDK 21.0.6: Unicode 15.0).
        ("\\p{IsLatin}", "1", J::Ok(false, None)),
        ("\\p{IsLatin}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsLatin}+", "\u{dc}n\u{ef}c\u{f6}d\u{e9}", J::Ok(true, Some((0, 11)))),
        ("\\p{IsLATIN}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{Islatin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLaTiN}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLatn}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLATN}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{Islatn}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLat\u{131}n}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLatin }", "a", J::Err),
        ("\\p{Is Latin}", "a", J::Err),
        ("\\p{isLatin}", "a", J::Err),
        ("\\p{ISLatin}", "a", J::Err),
        ("\\p{Is}", "a", J::Err),
        ("\\p{IsFoo}", "a", J::Err),
        ("\\p{sc=Latin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{sc=Latn}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{sc=latn}", "\u{3b1}", J::Ok(false, None)),
        ("\\p{SC=latn}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{Sc=LATIN}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{script=Latin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{Script=LATIN}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{SCRIPT=latn}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{sc=}", "a", J::Err),
        ("\\p{sc=Foo}", "a", J::Err),
        ("\\p{Sc=Foo}", "a", J::Err),
        ("\\p{script= Latin}", "a", J::Err),
        ("\\p{scx=Latin}", "a", J::Err),
        ("\\p{IsGreek}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsGrek}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsGreek}", "\u{3e2}", J::Ok(false, None)),
        ("\\p{IsCoptic}", "\u{3e2}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsCopt}", "\u{2c80}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsQaac}", "\u{2c80}", J::Err),
        ("\\p{IsGreek}", "\u{378}", J::Ok(false, None)),
        ("\\p{IsGreek}", "\u{2126}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsOld_Italic}", "\u{10300}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsOLD_ITALIC}", "\u{10300}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsOld Italic}", "\u{10300}", J::Err),
        ("\\p{IsOldItalic}", "\u{10300}", J::Err),
        ("\\p{IsOld-Italic}", "\u{10300}", J::Err),
        ("\\p{sc=Ital}", "\u{10300}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsCommon}", "1", J::Ok(true, Some((0, 1)))),
        ("\\p{IsCommon}", "a", J::Ok(false, None)),
        ("\\p{IsZyyy}", "\u{20ac}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsInherited}", "\u{300}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsZinh}", "\u{300}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsQaai}", "\u{300}", J::Err),
        ("\\p{IsUnknown}", "\u{378}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsZzzz}", "\u{378}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsUnknown}", "\u{e01f0}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsUnknown}", "\u{10ffff}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsUnknown}", "\u{e000}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsUnknown}", "a", J::Ok(false, None)),
        ("\\p{IsHan}", "\u{65e5}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsHan}", "\u{20000}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsHani}", "\u{2a6df}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsHan}", "\u{2a6e0}", J::Ok(false, None)),
        ("\\P{IsHan}", "\u{20000}", J::Ok(false, None)),
        ("\\p{IsHan}+", "a\u{20000}\u{65e5}b", J::Ok(false, Some((1, 8)))),
        ("\\p{IsHiragana}", "\u{3042}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsKatakana}", "\u{30a2}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsHangul}", "\u{ac00}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsCyrillic}", "\u{416}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsArabic}", "\u{627}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsHebrew}", "\u{5d0}", J::Ok(true, Some((0, 2)))),
        ("\\p{IsDevanagari}", "\u{915}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsKawi}", "\u{11f04}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsNag_Mundari}", "\u{1e4d0}", J::Ok(true, Some((0, 4)))),
        ("\\p{IsBraille}", "\u{2800}", J::Ok(true, Some((0, 3)))),
        ("\\p{IsL}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsLu}", "a", J::Ok(false, None)),
        ("\\p{IsLetter}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{IsIdeographic}", "a", J::Ok(false, None)),
        ("\\P{IsLatin}", "1", J::Ok(true, Some((0, 1)))),
        ("\\P{IsLatin}", "a", J::Ok(false, None)),
        ("\\P{IsLatin}+", "ab12\u{3b1}c", J::Ok(false, Some((2, 6)))),
        ("[^\\p{IsLatin}]", "a", J::Ok(false, None)),
        ("[^\\p{IsLatin}]+", "ab12\u{3b1}c", J::Ok(false, Some((2, 6)))),
        ("[\\p{IsLatin}\\p{IsGreek}]+", "a\u{3b1}b1", J::Ok(false, Some((0, 4)))),
        ("[\\p{IsLatin}&&\\p{Lu}]", "a", J::Ok(false, None)),
        ("[\\p{IsLatin}&&\\p{Lu}]", "A", J::Ok(true, Some((0, 1)))),
        ("[\\p{IsLatin}&&[^a-z]]+", "xyZ\u{c0}q", J::Ok(false, Some((2, 5)))),
        ("[\\p{InGreek}&&[^\\p{IsGreek}]]", "\u{3e2}", J::Ok(true, Some((0, 2)))),
        ("[\\p{InGreek}&&[^\\p{IsGreek}]]", "\u{3b1}", J::Ok(false, None)),
        ("[\\p{InGreek}&&\\p{IsGreek}&&\\p{Ll}]+", "\u{391}\u{3b1}\u{3b2}\u{3e3}", J::Ok(false, Some((2, 6)))),
        ("[a-z&&[^\\p{InBasic_Latin}]]", "a", J::Ok(false, None)),
        ("[\\P{IsLatin}a]", "a", J::Ok(true, Some((0, 1)))),
        ("[^\\P{IsLatin}]", "a", J::Ok(true, Some((0, 1)))),
        ("[\\p{sc=Grek}x-z]+", "x\u{3b1}y", J::Ok(true, Some((0, 4)))),
        ("\\p{InGreek}", "\u{370}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGreek}", "\u{36f}", J::Ok(false, None)),
        ("\\p{InGreek}", "\u{3ff}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGreek}", "\u{400}", J::Ok(false, None)),
        ("\\p{InGreek}", "\u{378}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGreek}", "\u{1f00}", J::Ok(false, None)),
        ("\\p{InGreek_and_Coptic}", "\u{3b1}", J::Err),
        ("\\p{InGreekAndCoptic}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGreek and Coptic}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGREEK_AND_COPTIC}", "\u{3b1}", J::Err),
        ("\\p{Ingreek}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGreekandcoptic}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{InGreek_And Coptic}", "\u{3b1}", J::Err),
        ("\\p{InGreek-and-Coptic}", "\u{3b1}", J::Err),
        ("\\p{InGreek Extended}", "\u{1f00}", J::Ok(true, Some((0, 3)))),
        ("\\p{InGreekExtended}", "\u{1f00}", J::Ok(true, Some((0, 3)))),
        ("\\p{inGreek}", "\u{3b1}", J::Err),
        ("\\p{INGreek}", "\u{3b1}", J::Err),
        ("\\p{In}", "a", J::Err),
        ("\\p{InFoo}", "a", J::Err),
        ("\\p{In Greek}", "\u{3b1}", J::Err),
        ("\\p{blk=Greek}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{blk=greek_and_coptic}", "\u{3b1}", J::Err),
        ("\\p{block=Greek And Coptic}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{BLOCK=GreekAndCoptic}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("\\p{Blk=Basic Latin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{blk=}", "a", J::Err),
        ("\\p{blk=Foo}", "a", J::Err),
        ("\\p{InBasicLatin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{InBasic_Latin}", "\u{7f}", J::Ok(true, Some((0, 1)))),
        ("\\p{InBasic_Latin}", "\u{80}", J::Ok(false, None)),
        ("\\p{InBasic Latin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{InBa\u{17f}ic_Latin}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{InLatin-1 Supplement}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatin-1Supplement}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatin_1_Supplement}", "\u{e9}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatin1Supplement}", "\u{e9}", J::Err),
        ("\\p{InLatin-1_Supplement}", "\u{e9}", J::Err),
        ("\\p{InLatin_1_Supplement}", "\u{ff}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatin_1_Supplement}", "\u{100}", J::Ok(false, None)),
        ("\\p{InLatin_Extended_A}", "\u{100}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatin Extended-A}", "\u{17f}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatinExtended-A}", "\u{17f}", J::Ok(true, Some((0, 2)))),
        ("\\p{InLatin_Extended-A}", "\u{17f}", J::Err),
        ("\\p{InCyrillic_Supplementary}", "\u{500}", J::Ok(true, Some((0, 2)))),
        ("\\p{InCyrillic Supplementary}", "\u{500}", J::Ok(true, Some((0, 2)))),
        ("\\p{InCyrillicSupplementary}", "\u{500}", J::Ok(true, Some((0, 2)))),
        ("\\p{InCyrillic Supplement}", "\u{500}", J::Ok(true, Some((0, 2)))),
        ("\\p{InCyrillic_Supplement}", "\u{500}", J::Err),
        ("\\p{InCyrillicSupplement}", "\u{500}", J::Ok(true, Some((0, 2)))),
        ("\\p{InCombining_Marks_For_Symbols}", "\u{20d0}", J::Ok(true, Some((0, 3)))),
        ("\\p{InCombining Diacritical Marks for Symbols}", "\u{20d0}", J::Ok(true, Some((0, 3)))),
        ("\\p{InCombiningDiacriticalMarksForSymbols}", "\u{20d0}", J::Ok(true, Some((0, 3)))),
        ("\\p{InCombining_Diacritical_Marks_For_Symbols}", "\u{20d0}", J::Err),
        ("\\p{InSurrogates_Area}", "a", J::Ok(false, None)),
        ("\\P{InSurrogates_Area}", "a", J::Ok(true, Some((0, 1)))),
        ("\\p{InHigh_Surrogates}", "a", J::Ok(false, None)),
        ("\\p{InNo_Block}", "\u{2fe0}", J::Err),
        ("\\P{InCJK_Radicals_Supplement}", "\u{2fe0}", J::Ok(true, Some((0, 3)))),
        ("\\p{InCJK_Radicals_Supplement}", "\u{2fdf}", J::Ok(false, None)),
        ("\\p{InKangxi_Radicals}", "\u{2fdf}", J::Ok(true, Some((0, 3)))),
        ("\\p{InIdeographic_Description_Characters}", "\u{2ff0}", J::Ok(true, Some((0, 3)))),
        ("\\p{InEmoticons}", "\u{1f600}", J::Ok(true, Some((0, 4)))),
        ("\\p{InEmoticons}", "a\u{1f600}b", J::Ok(false, Some((1, 5)))),
        ("\\p{InCJK_Unified_Ideographs_Extension_B}", "\u{20000}", J::Ok(true, Some((0, 4)))),
        ("\\p{InCJKUnifiedIdeographsExtensionB}", "\u{2a6df}", J::Ok(true, Some((0, 4)))),
        ("\\p{InCJK Unified Ideographs Extension B}", "\u{2a6e0}", J::Ok(false, None)),
        ("\\p{InSupplementary_Private_Use_Area_B}", "\u{10ffff}", J::Ok(true, Some((0, 4)))),
        ("\\p{InSupplementary Private Use Area-B}", "\u{10ffff}", J::Ok(true, Some((0, 4)))),
        ("\\p{InSupplementaryPrivateUseArea-B}", "\u{100000}", J::Ok(true, Some((0, 4)))),
        ("\\p{InPrivate_Use_Area}", "\u{e000}", J::Ok(true, Some((0, 3)))),
        ("\\p{InPrivateUse}", "\u{e000}", J::Err),
        ("\\p{InSpecials}", "\u{fffd}", J::Ok(true, Some((0, 3)))),
        ("\\p{InArabic_Extended_C}", "\u{10ec0}", J::Ok(true, Some((0, 4)))),
        ("\\p{InCJK_Unified_Ideographs_Extension_H}", "\u{31350}", J::Ok(true, Some((0, 4)))),
        ("\\p{InKawi}", "\u{11f00}", J::Ok(true, Some((0, 4)))),
        ("\\p{InNag_Mundari}", "\u{1e4d0}", J::Ok(true, Some((0, 4)))),
        ("\\p{InCJK_Unified_Ideographs_Extension_I}", "\u{2ebf0}", J::Err),
        ("\\p{InTags}", "\u{e0001}", J::Ok(true, Some((0, 4)))),
        ("(?i)\\p{IsLatin}", "A", J::Ok(true, Some((0, 1)))),
        ("(?i)\\p{IsGreek}", "A", J::Ok(false, None)),
        ("(?iu)\\p{IsGreek}", "\u{345}", J::Ok(false, None)),
        ("(?iu)\\p{IsGreek}", "\u{3b1}", J::Ok(true, Some((0, 2)))),
        ("(?iu)\\p{IsLatin}", "\u{212a}", J::Ok(true, Some((0, 3)))),
        ("(?iu)\\p{InBasic_Latin}", "\u{212a}", J::Ok(false, None)),
        ("(?i)\\p{InBasic_Latin}", "\u{212a}", J::Ok(false, None)),
        ("(?iu)\\p{InBasic_Latin}", "\u{17f}", J::Ok(false, None)),
        ("(?iu)[\\p{InBasic_Latin}]", "\u{17f}", J::Ok(false, None)),
        ("(?iu)\\p{InGreek}", "\u{2126}", J::Ok(false, None)),
        ("(?iu)\\p{IsGreek}", "\u{2126}", J::Ok(true, Some((0, 3)))),
        ("(?iu)\\p{InGreek}", "\u{1f80}", J::Ok(false, None)),
        ("(?iu)\\p{InLatin_1_Supplement}", "\u{178}", J::Ok(false, None)),
        ("(?iu)\\p{InLatin_Extended_A}", "\u{ff}", J::Ok(false, None)),
        ("(?iu)[^\\p{InBasic_Latin}]", "\u{212a}", J::Ok(true, Some((0, 3)))),
        ("(?iu)\\P{IsLatin}", "\u{212a}", J::Ok(false, None)),
        ("(?i)\\p{InCyrillic}", "\u{416}", J::Ok(true, Some((0, 2)))),
        ("(?iu)\\p{sc=Cyrl}", "\u{1c80}", J::Ok(true, Some((0, 3)))),
        ("(?iu)\\p{InCyrillic}", "\u{1c80}", J::Ok(false, None)),
        ("(?iu)\\p{InCyrillic_Extended_C}", "\u{432}", J::Ok(false, None)),
        ("(?U)\\p{IsLatin}", "a", J::Ok(true, Some((0, 1)))),
        ("(?x)\\p{IsLatin}", "a", J::Ok(true, Some((0, 1)))),
        ("(?x)\\p{Is Latin}", "a", J::Err),
        ("\\pL\\p{IsLatin}", "aa", J::Ok(true, Some((0, 2)))),
        ("\\p{IsLatin}{2,}", "ab\u{3b1}", J::Ok(false, Some((0, 2)))),
        ("(\\p{IsGreek}+)\\p{IsLatin}", "\u{3b1}\u{3b2}a", J::Ok(true, Some((0, 5)))),
    ];

    #[test]
    fn agrees_with_java() {
        let mut wrong = Vec::new();
        for (pattern, text, want) in JAVA {
            let got = Regex::new(pattern);
            let ok = match (want, &got) {
                (_, Err(_)) if UNSUPPORTED.contains(pattern) => true,
                (J::Err, Err(_)) => true,
                (J::Ok(m, f), Ok(re)) => re.matches(text) == *m && re.find(text) == *f && re.contains_match(text) == f.is_some(),
                _ => false,
            };
            if !ok {
                let got = match &got {
                    Ok(re) => format!("matches {} find {:?}", re.matches(text), re.find(text)),
                    Err(e) => format!("error {e}"),
                };
                let want = match want {
                    J::Ok(m, f) => format!("matches {m} find {f:?}"),
                    J::Err => "error".to_string(),
                };
                wrong.push(format!("{pattern:?} on {text:?}: java {want}, greenlight {got}"));
            }
        }
        assert!(wrong.is_empty(), "{} of {} differ from Java:\n{}", wrong.len(), JAVA.len(), wrong.join("\n"));
    }

    /// Script and block names Java refuses, with its `PatternSyntaxException`'s description and
    /// index (from the same JDK).
    #[rustfmt::skip]
    const JAVA_ERRORS: &[(&str, &str, usize)] = &[
        ("\\p{IsLatin }", "Unknown character property name {IsLatin }", 11),
        ("\\p{Is Latin}", "Unknown character property name {Is Latin}", 11),
        ("\\p{isLatin}", "Unknown character property name {isLatin}", 10),
        ("\\p{ISLatin}", "Unknown character property name {ISLatin}", 10),
        ("\\p{Is}", "Unknown character property name {Is}", 5),
        ("\\p{IsFoo}", "Unknown character property name {IsFoo}", 8),
        ("\\p{sc=}", "Unknown Unicode property {name=<sc>, value=<>}", 6),
        ("\\p{sc=Foo}", "Unknown Unicode property {name=<sc>, value=<Foo>}", 9),
        ("\\p{Sc=Foo}", "Unknown Unicode property {name=<sc>, value=<Foo>}", 9),
        ("\\p{script= Latin}", "Unknown Unicode property {name=<script>, value=< Latin>}", 16),
        ("\\p{scx=Latin}", "Unknown Unicode property {name=<scx>, value=<Latin>}", 12),
        ("\\p{IsQaac}", "Unknown character property name {IsQaac}", 9),
        ("\\p{IsOld Italic}", "Unknown character property name {IsOld Italic}", 15),
        ("\\p{IsOldItalic}", "Unknown character property name {IsOldItalic}", 14),
        ("\\p{IsOld-Italic}", "Unknown character property name {IsOld-Italic}", 15),
        ("\\p{IsQaai}", "Unknown character property name {IsQaai}", 9),
        ("\\p{InGreek_and_Coptic}", "Unknown character property name {InGreek_and_Coptic}", 21),
        ("\\p{InGREEK_AND_COPTIC}", "Unknown character property name {InGREEK_AND_COPTIC}", 21),
        ("\\p{InGreek_And Coptic}", "Unknown character property name {InGreek_And Coptic}", 21),
        ("\\p{InGreek-and-Coptic}", "Unknown character property name {InGreek-and-Coptic}", 21),
        ("\\p{inGreek}", "Unknown character property name {inGreek}", 10),
        ("\\p{INGreek}", "Unknown character property name {INGreek}", 10),
        ("\\p{In}", "Unknown character property name {In}", 5),
        ("\\p{InFoo}", "Unknown character property name {InFoo}", 8),
        ("\\p{In Greek}", "Unknown character property name {In Greek}", 11),
        ("\\p{blk=greek_and_coptic}", "Unknown Unicode property {name=<blk>, value=<greek_and_coptic>}", 23),
        ("\\p{blk=}", "Unknown Unicode property {name=<blk>, value=<>}", 7),
        ("\\p{blk=Foo}", "Unknown Unicode property {name=<blk>, value=<Foo>}", 10),
        ("\\p{InLatin1Supplement}", "Unknown character property name {InLatin1Supplement}", 21),
        ("\\p{InLatin-1_Supplement}", "Unknown character property name {InLatin-1_Supplement}", 23),
        ("\\p{InLatin_Extended-A}", "Unknown character property name {InLatin_Extended-A}", 21),
        ("\\p{InCyrillic_Supplement}", "Unknown character property name {InCyrillic_Supplement}", 24),
        ("\\p{InCombining_Diacritical_Marks_For_Symbols}", "Unknown character property name {InCombining_Diacritical_Marks_For_Symbols}", 44),
        ("\\p{InNo_Block}", "Unknown character property name {InNo_Block}", 13),
        ("\\p{InPrivateUse}", "Unknown character property name {InPrivateUse}", 15),
        ("\\p{InCJK_Unified_Ideographs_Extension_I}", "Unknown character property name {InCJK_Unified_Ideographs_Extension_I}", 39),
        ("(?x)\\p{Is Latin}", "Unknown character property name {Is Latin}", 15),
    ];

    #[test]
    fn errors_as_java_words_them() {
        for (pattern, description, index) in JAVA_ERRORS {
            let want = format!("{description} near index {index} in pattern");
            match Regex::new(pattern) {
                Err(e) => assert!(e.starts_with(&want), "{pattern:?}: {e} (java: {want})"),
                Ok(_) => panic!("{pattern:?} compiled; java: {want}"),
            }
        }
    }

    #[test]
    fn unsupported_is_an_error() {
        for p in UNSUPPORTED {
            assert!(Regex::new(p).is_err(), "{p}");
        }
    }

    #[test]
    fn flags_and_find_at() {
        use super::flags::*;
        let re = Regex::with_flags("todo", CASE_INSENSITIVE).unwrap();
        assert!(re.contains_match("// ToDo"));
        let re = Regex::with_flags("a.b", LITERAL).unwrap();
        assert!(re.matches("a.b") && !re.matches("axb"));
        let re = Regex::with_flags("^b", MULTILINE | DOTALL).unwrap();
        assert_eq!(re.find("a\nb"), Some((2, 3)));
        assert!(Regex::with_flags("a", CANON_EQ).is_err());
        let re = Regex::new("a").unwrap();
        assert_eq!(re.find_at("aXa", 1), Some((2, 3)));
        // `^` is the start of the text, not of the search; `\G` is the start of the search.
        assert_eq!(Regex::new("^a").unwrap().find_at("aa", 1), None);
        assert_eq!(Regex::new("\\Ga").unwrap().find_at("aa", 1), Some((1, 2)));
        // Lookbehind sees before the start.
        assert_eq!(Regex::new("(?<=a)a").unwrap().find_at("aa", 1), Some((1, 2)));
    }

    /// Java remembers where a top loop's next iteration failed; without that these take years.
    #[test]
    fn nested_quantifiers_are_not_exponential() {
        let t = std::time::Instant::now();
        let aaa = format!("{}c", "a".repeat(30));
        for p in ["(a*)*b", "(a|aa)*b", "(?:a|a)*b", "(a+)+b", "(?:\\w+\\s?)*:"] {
            assert!(!Regex::new(p).unwrap().contains_match(&aaa), "{p}");
        }
        assert!(!Regex::new("(x+x+)+y").unwrap().contains_match(&"x".repeat(30)));
        // Java's own limit: it recurses per iteration of such a loop too, and overflows its stack
        // at a few thousand; 1000 must work on a test thread's 2 MB.
        assert!(!Regex::new("(a|aa)*b").unwrap().contains_match(&"a".repeat(1000)));
        // A long text puts the memo on the heap.
        assert!(!Regex::new("(?:x\\d|y)*z").unwrap().contains_match(&"x".repeat(10_000)));
        // A deterministic group loops without recursing (Java's GroupCurly).
        assert!(Regex::new("(?:ab)*c").unwrap().contains_match(&format!("{}c", "ab".repeat(100_000))));
        assert!(t.elapsed().as_secs() < 5);
    }

    #[test]
    fn deep_input_does_not_recurse_per_character() {
        let long = "x".repeat(200_000);
        assert!(Regex::new(".*").unwrap().matches(&long));
        assert!(Regex::new("[a-z]+y?").unwrap().matches(&long));
        assert!(Regex::new("\\s*x*?$").unwrap().matches(&long));
    }

    /// `cargo test --release --lib regex::tests::bench -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn bench() {
        let names: Vec<String> = (0..1_000_000).map(|i| if i % 7 == 0 { format!("Bad_name{i}") } else { format!("goodName{i}") }).collect();
        let re = Regex::new("[a-z][A-Za-z0-9]*").unwrap();
        let t = std::time::Instant::now();
        let n = names.iter().filter(|s| re.matches(s)).count();
        eprintln!("matches: {n} of {} in {:?}", names.len(), t.elapsed());
        let re = Regex::new("(?sm)TODO:").unwrap();
        let comment = "// a fairly ordinary comment that says nothing forbidden at all, ".repeat(4);
        let t = std::time::Instant::now();
        let n = (0..100_000).filter(|_| re.contains_match(&comment)).count();
        eprintln!("find in 256-byte comments: {n} of 100000 in {:?}", t.elapsed());
    }
}
