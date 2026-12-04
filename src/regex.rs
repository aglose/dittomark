//! A small regular-expression matcher, for the rule options that are patterns (detekt's naming
//! rules, forbidden comments, ignored names).
//!
//! It is a backtracking matcher over the pattern's syntax tree: enough for the patterns people
//! write in a lint configuration, in a few hundred lines, with Java's syntax where the two differ
//! from other dialects. Supported: literals, `.`, classes (`[a-z_]`, `[^…]`, `\d \w \s` and their
//! negations, `\p{L}`-style categories for letters, cases and digits), groups (capturing ones are
//! treated as plain groups), `(?:…)`, lookahead `(?=…)` `(?!…)`, alternation, the quantifiers
//! `* + ? {n} {n,} {n,m}` (greedy, lazy `?` and possessive `+` forms; possessive is treated as
//! greedy), anchors `^ $ \b \B \A \z`, and the leading flags `(?i)`, `(?s)`, `(?m)`, `(?x)` is
//! not supported. Not supported: backreferences, lookbehind, named classes like `[[:alpha:]]`.
//! `Regex::new` returns an error for what it cannot parse, so a rule can say so rather than guess.

#[derive(Debug, Clone)]
enum Node {
    Char(char),
    Any,
    Class(Box<Class>),
    Start,
    End,
    WordBoundary,
    NotWordBoundary,
    Group(Vec<Vec<Node>>),
    Look { negative: bool, alts: Vec<Vec<Node>> },
    Repeat { node: Box<Node>, min: u32, max: u32, lazy: bool },
}

#[derive(Debug, Clone, Default)]
struct Class {
    negated: bool,
    ranges: Vec<(char, char)>,
    kinds: Vec<(Kind, bool)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Digit,
    Word,
    Space,
    Letter,
    Upper,
    Lower,
    Alnum,
    Punct,
}

#[derive(Debug, Clone)]
pub struct Regex {
    alts: Vec<Vec<Node>>,
    ignore_case: bool,
    dot_all: bool,
    multiline: bool,
}

struct Parser<'a> {
    chars: Vec<char>,
    pos: usize,
    src: &'a str,
}

impl Regex {
    pub fn new(pattern: &str) -> Result<Regex, String> {
        let mut p = Parser { chars: pattern.chars().collect(), pos: 0, src: pattern };
        let (mut ignore_case, mut dot_all, mut multiline) = (false, false, false);
        // Leading inline flags: (?i), (?s), (?m), or several at once.
        while p.chars[p.pos..].starts_with(&['(', '?']) {
            let rest = &p.chars[p.pos + 2..];
            let Some(close) = rest.iter().position(|&c| c == ')') else { break };
            if close == 0 || !rest[..close].iter().all(|c| matches!(c, 'i' | 's' | 'm' | 'u')) {
                break;
            }
            for c in &rest[..close] {
                match c {
                    'i' => ignore_case = true,
                    's' => dot_all = true,
                    'm' => multiline = true,
                    _ => {}
                }
            }
            p.pos += 2 + close + 1;
        }
        let alts = p.alternation()?;
        if p.pos < p.chars.len() {
            return Err(format!("unexpected `{}` in pattern `{}`", p.chars[p.pos], pattern));
        }
        Ok(Regex { alts, ignore_case, dot_all, multiline })
    }

    /// Whether the whole text matches (Java's `String.matches`, Kotlin's `Regex.matches`).
    pub fn matches(&self, text: &str) -> bool {
        let t: Vec<char> = text.chars().collect();
        self.match_at(&t, 0, true).is_some()
    }

    /// Whether any part of the text matches (Kotlin's `Regex.containsMatchIn`).
    pub fn contains_match(&self, text: &str) -> bool {
        self.find(text).is_some()
    }

    /// The first match, as a range of byte offsets.
    pub fn find(&self, text: &str) -> Option<(usize, usize)> {
        let t: Vec<char> = text.chars().collect();
        for start in 0..=t.len() {
            if let Some(end) = self.match_at(&t, start, false) {
                let b = |n: usize| t[..n].iter().map(|c| c.len_utf8()).sum::<usize>();
                return Some((b(start), b(end)));
            }
        }
        None
    }

    fn match_at(&self, t: &[char], start: usize, whole: bool) -> Option<usize> {
        let mut found = None;
        let m = Matcher { re: self, t };
        m.alts(&self.alts, start, &mut |end| {
            if !whole || end == t.len() {
                found = Some(end);
                true
            } else {
                false
            }
        });
        found
    }
}

impl Parser<'_> {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn err<T>(&self, what: &str) -> Result<T, String> {
        Err(format!("{what} in pattern `{}`", self.src))
    }

    fn alternation(&mut self) -> Result<Vec<Vec<Node>>, String> {
        let mut alts = vec![self.sequence()?];
        while self.peek() == Some('|') {
            self.pos += 1;
            alts.push(self.sequence()?);
        }
        Ok(alts)
    }

    fn sequence(&mut self) -> Result<Vec<Node>, String> {
        let mut seq = Vec::new();
        while let Some(c) = self.peek() {
            if c == '|' || c == ')' {
                break;
            }
            let atom = self.atom()?;
            seq.push(self.quantified(atom)?);
        }
        Ok(seq)
    }

    fn quantified(&mut self, atom: Node) -> Result<Node, String> {
        let (min, max) = match self.peek() {
            Some('*') => (0, u32::MAX),
            Some('+') => (1, u32::MAX),
            Some('?') => (0, 1),
            Some('{') => {
                // {n}, {n,}, {n,m}; anything else is a literal brace.
                let save = self.pos;
                self.pos += 1;
                let n = self.number();
                let mut m = n;
                if self.peek() == Some(',') {
                    self.pos += 1;
                    m = self.number().or(Some(u32::MAX));
                }
                match (n, m, self.peek()) {
                    (Some(n), Some(m), Some('}')) => {
                        self.pos += 1;
                        let lazy = self.lazy_or_possessive();
                        return Ok(Node::Repeat { node: Box::new(atom), min: n, max: m, lazy });
                    }
                    _ => {
                        self.pos = save;
                        return Ok(atom);
                    }
                }
            }
            _ => return Ok(atom),
        };
        self.pos += 1;
        let lazy = self.lazy_or_possessive();
        Ok(Node::Repeat { node: Box::new(atom), min, max, lazy })
    }

    fn lazy_or_possessive(&mut self) -> bool {
        match self.peek() {
            Some('?') => {
                self.pos += 1;
                true
            }
            Some('+') => {
                self.pos += 1;
                false
            }
            _ => false,
        }
    }

    fn number(&mut self) -> Option<u32> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        if start == self.pos {
            return None;
        }
        self.chars[start..self.pos].iter().collect::<String>().parse().ok()
    }

    fn atom(&mut self) -> Result<Node, String> {
        let c = self.peek().unwrap();
        self.pos += 1;
        Ok(match c {
            '.' => Node::Any,
            '^' => Node::Start,
            '$' => Node::End,
            '(' => {
                let mut look = None;
                if self.peek() == Some('?') {
                    match self.chars.get(self.pos + 1) {
                        Some(':') => self.pos += 2,
                        Some('=') => {
                            look = Some(false);
                            self.pos += 2;
                        }
                        Some('!') => {
                            look = Some(true);
                            self.pos += 2;
                        }
                        Some('<') if matches!(self.chars.get(self.pos + 2), Some('=') | Some('!')) => return self.err("lookbehind is not supported"),
                        Some('<') => {
                            // A named group: skip the name.
                            while self.peek().is_some_and(|c| c != '>') {
                                self.pos += 1;
                            }
                            self.pos += 1;
                        }
                        _ => return self.err("unsupported group"),
                    }
                }
                let alts = self.alternation()?;
                if self.peek() != Some(')') {
                    return self.err("unclosed group");
                }
                self.pos += 1;
                match look {
                    Some(negative) => Node::Look { negative, alts },
                    None => Node::Group(alts),
                }
            }
            '[' => Node::Class(Box::new(self.class()?)),
            '\\' => self.escape(false)?,
            c => Node::Char(c),
        })
    }

    /// After a backslash. Inside a class, anchors are not allowed.
    fn escape(&mut self, in_class: bool) -> Result<Node, String> {
        let Some(c) = self.peek() else { return self.err("trailing backslash") };
        self.pos += 1;
        let kind = |k: Kind, neg: bool| Node::Class(Box::new(Class { negated: false, ranges: Vec::new(), kinds: vec![(k, neg)] }));
        Ok(match c {
            'd' => kind(Kind::Digit, false),
            'D' => kind(Kind::Digit, true),
            'w' => kind(Kind::Word, false),
            'W' => kind(Kind::Word, true),
            's' => kind(Kind::Space, false),
            'S' => kind(Kind::Space, true),
            'p' | 'P' => {
                let name: String = if self.peek() == Some('{') {
                    self.pos += 1;
                    let start = self.pos;
                    while self.peek().is_some_and(|c| c != '}') {
                        self.pos += 1;
                    }
                    let n = self.chars[start..self.pos].iter().collect();
                    self.pos += 1;
                    n
                } else {
                    let n = self.peek().map(|c| c.to_string()).unwrap_or_default();
                    self.pos += 1;
                    n
                };
                let name = name.trim_start_matches("Is").trim_start_matches("java");
                let k = match name {
                    "L" | "Alpha" | "Letter" | "IsAlphabetic" | "Alphabetic" => Kind::Letter,
                    "Lu" | "Upper" | "UpperCase" | "Uppercase" => Kind::Upper,
                    "Ll" | "Lower" | "LowerCase" | "Lowercase" => Kind::Lower,
                    "N" | "Nd" | "Digit" => Kind::Digit,
                    "Alnum" | "LetterOrDigit" => Kind::Alnum,
                    "Punct" | "P" => Kind::Punct,
                    "Space" | "Whitespace" | "White_Space" => Kind::Space,
                    _ => return self.err("unsupported \\p{…} class"),
                };
                kind(k, c == 'P')
            }
            'b' if !in_class => Node::WordBoundary,
            'B' if !in_class => Node::NotWordBoundary,
            'A' if !in_class => Node::Start,
            'z' | 'Z' if !in_class => Node::End,
            't' => Node::Char('\t'),
            'n' => Node::Char('\n'),
            'r' => Node::Char('\r'),
            'f' => Node::Char('\u{c}'),
            'e' => Node::Char('\u{1b}'),
            '0' => Node::Char('\0'),
            'u' | 'x' => {
                let len = if c == 'u' { 4 } else { 2 };
                let hex: String = self.chars.iter().skip(self.pos).take(len).collect();
                self.pos += len;
                match u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    Some(ch) => Node::Char(ch),
                    None => return self.err("bad \\u or \\x escape"),
                }
            }
            'Q' => {
                // \Q…\E quotes literally; return the first char and leave the rest as a group.
                let mut seq = Vec::new();
                while self.pos < self.chars.len() && !self.chars[self.pos..].starts_with(&['\\', 'E']) {
                    seq.push(Node::Char(self.chars[self.pos]));
                    self.pos += 1;
                }
                self.pos = (self.pos + 2).min(self.chars.len());
                Node::Group(vec![seq])
            }
            c if c.is_ascii_digit() => return self.err("backreferences are not supported"),
            c => Node::Char(c),
        })
    }

    fn class(&mut self) -> Result<Class, String> {
        let mut class = Class::default();
        if self.peek() == Some('^') {
            class.negated = true;
            self.pos += 1;
        }
        let mut first = true;
        loop {
            let Some(c) = self.peek() else { return self.err("unclosed character class") };
            self.pos += 1;
            if c == ']' && !first {
                break;
            }
            first = false;
            let lo = match c {
                '\\' => match self.escape(true)? {
                    Node::Char(ch) => ch,
                    Node::Class(inner) => {
                        class.kinds.extend(inner.kinds);
                        continue;
                    }
                    Node::Group(seq) => {
                        for n in seq.into_iter().flatten() {
                            if let Node::Char(ch) = n {
                                class.ranges.push((ch, ch));
                            }
                        }
                        continue;
                    }
                    _ => return self.err("unsupported escape in character class"),
                },
                '[' => return self.err("nested character classes are not supported"),
                '&' if self.peek() == Some('&') => return self.err("class intersection is not supported"),
                c => c,
            };
            // A range, unless the dash is last.
            if self.peek() == Some('-') && self.chars.get(self.pos + 1).is_some_and(|&n| n != ']') {
                self.pos += 1;
                let mut hi = self.peek().unwrap();
                self.pos += 1;
                if hi == '\\' {
                    hi = match self.escape(true)? {
                        Node::Char(ch) => ch,
                        _ => return self.err("bad range in character class"),
                    };
                }
                class.ranges.push((lo, hi));
            } else {
                class.ranges.push((lo, lo));
            }
        }
        Ok(class)
    }
}

struct Matcher<'a> {
    re: &'a Regex,
    t: &'a [char],
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

impl Kind {
    fn has(self, c: char) -> bool {
        match self {
            Kind::Digit => c.is_ascii_digit(),
            Kind::Word => c.is_ascii_alphanumeric() || c == '_',
            Kind::Space => matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{b}' | '\u{c}'),
            Kind::Letter => c.is_alphabetic(),
            Kind::Upper => c.is_uppercase(),
            Kind::Lower => c.is_lowercase(),
            Kind::Alnum => c.is_alphanumeric(),
            Kind::Punct => c.is_ascii_punctuation(),
        }
    }
}

impl Matcher<'_> {
    fn class_has(&self, class: &Class, c: char) -> bool {
        let one = |c: char| class.ranges.iter().any(|&(lo, hi)| lo <= c && c <= hi) || class.kinds.iter().any(|&(k, neg)| k.has(c) != neg);
        let mut hit = one(c);
        if !hit && self.re.ignore_case {
            hit = c.to_lowercase().any(one) || c.to_uppercase().any(one);
        }
        hit != class.negated
    }

    fn alts(&self, alts: &[Vec<Node>], pos: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
        alts.iter().any(|seq| self.seq(seq, 0, pos, k))
    }

    /// Match `seq[i..]` at `pos`, then the continuation.
    fn seq(&self, seq: &[Node], i: usize, pos: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
        let Some(node) = seq.get(i) else { return k(pos) };
        match node {
            Node::Group(alts) => self.alts(alts, pos, &mut |p| self.seq(seq, i + 1, p, k)),
            Node::Look { negative, alts } => {
                let found = self.alts(alts, pos, &mut |_| true);
                found != *negative && self.seq(seq, i + 1, pos, k)
            }
            Node::Repeat { node, min, max, lazy } => self.repeat(node, *min, *max, *lazy, 0, pos, &mut |p| self.seq(seq, i + 1, p, k)),
            _ => match self.one(node, pos) {
                Some(next) => self.seq(seq, i + 1, next, k),
                None => false,
            },
        }
    }

    fn repeat(&self, node: &Node, min: u32, max: u32, lazy: bool, count: u32, pos: usize, k: &mut dyn FnMut(usize) -> bool) -> bool {
        if lazy && count >= min && k(pos) {
            return true;
        }
        if count < max {
            let one = std::slice::from_ref(node);
            // An iteration that consumes nothing cannot help once the minimum is met.
            if self.seq(one, 0, pos, &mut |p| (p != pos || count < min) && self.repeat(node, min, max, lazy, count + 1, p, k)) {
                return true;
            }
        }
        !lazy && count >= min && k(pos)
    }

    /// Match a node that consumes at most one character or none; the position after it.
    fn one(&self, node: &Node, pos: usize) -> Option<usize> {
        let t = self.t;
        match node {
            Node::Char(c) => {
                let x = *t.get(pos)?;
                let same = x == *c || (self.re.ignore_case && (x.to_lowercase().eq(c.to_lowercase()) || x.to_uppercase().eq(c.to_uppercase())));
                same.then_some(pos + 1)
            }
            Node::Any => {
                let x = *t.get(pos)?;
                (self.re.dot_all || !matches!(x, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')).then_some(pos + 1)
            }
            Node::Class(class) => {
                let x = *t.get(pos)?;
                self.class_has(class, x).then_some(pos + 1)
            }
            Node::Start => (pos == 0 || (self.re.multiline && t[pos - 1] == '\n')).then_some(pos),
            Node::End => {
                let at_end = pos == t.len() || (pos + 1 == t.len() && t[pos] == '\n') || (self.re.multiline && t[pos] == '\n');
                at_end.then_some(pos)
            }
            Node::WordBoundary | Node::NotWordBoundary => {
                let before = pos > 0 && is_word(t[pos - 1]);
                let after = pos < t.len() && is_word(t[pos]);
                ((before != after) == matches!(node, Node::WordBoundary)).then_some(pos)
            }
            Node::Group(_) | Node::Look { .. } | Node::Repeat { .. } => unreachable!("handled by seq"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Regex;

    fn m(p: &str, t: &str) -> bool {
        Regex::new(p).unwrap().matches(t)
    }

    #[test]
    fn naming_patterns() {
        assert!(m("[a-z][a-zA-Z0-9]*", "fooBar1"));
        assert!(!m("[a-z][a-zA-Z0-9]*", "FooBar"));
        assert!(!m("[a-z][a-zA-Z0-9]*", "foo_bar"));
        assert!(m("[A-Z][_A-Z0-9]*", "MAX_SIZE"));
        assert!(m("(_)?[a-z][A-Za-z0-9]*", "_state"));
        assert!(m("[a-z]+(\\.[a-z][A-Za-z0-9]*)*", "com.example.app2"));
        assert!(!m("[a-z]+(\\.[a-z][A-Za-z0-9]*)*", "com.Example"));
        assert!(m("(is|has|are)[A-Z].*", "isEnabled"));
        assert!(m("^(is|has|are)", "is") && !m("^(is|has|are)", "isX"));
        assert!(m("\\p{Lu}\\p{Ll}+", "Über"));
    }

    #[test]
    fn quantifiers_and_classes() {
        assert!(m("a{2,3}", "aaa") && !m("a{2,3}", "aaaa") && !m("a{2,3}", "a"));
        assert!(m("a{2}", "aa") && m("a{2,}", "aaaaa"));
        assert!(m("x{y", "x{y"));
        assert!(m("\\d+\\.\\d*", "12."));
        assert!(m("[^a-c]+", "xyz") && !m("[^a-c]+", "xbz"));
        assert!(m("[\\w.-]+@[\\w-]+", "a.b-c@d_e"));
        assert!(m("a.*?b", "axxbxxb"));
        assert!(m("(a|ab)(c|bcd)(d*)", "abcd"));
        assert!(m("(a*)*b", "aaab") && !m("(a*)*b", "aaac"));
        assert!(m("[]a]+", "]a]"));
        assert!(m("[a-]+", "a-a"));
    }

    #[test]
    fn anchors_flags_lookahead() {
        let r = Regex::new("TODO:").unwrap();
        assert!(r.contains_match("// TODO: fix") && !r.contains_match("// todo: fix"));
        assert_eq!(r.find("// TODO: fix"), Some((3, 8)));
        assert!(Regex::new("(?i)todo").unwrap().contains_match("// ToDo"));
        assert!(Regex::new("\\bfoo\\b").unwrap().contains_match("a foo b"));
        assert!(!Regex::new("\\bfoo\\b").unwrap().contains_match("afoob"));
        assert!(m("(?!test)[a-z]+", "prod") && !m("(?!test)[a-z]+", "testing"));
        assert!(m("foo(?=bar)bar", "foobar"));
        assert!(Regex::new("^b").unwrap().find("a\nb").is_none());
        assert!(Regex::new("(?m)^b").unwrap().find("a\nb").is_some());
        assert!(m("a.c", "abc") && !m("a.c", "a\nc") && m("(?s)a.c", "a\nc"));
        assert!(m("\\Qa.b\\E", "a.b") && !m("\\Qa.b\\E", "axb"));
    }

    #[test]
    fn unsupported_is_an_error() {
        assert!(Regex::new("(a)\\1").is_err());
        assert!(Regex::new("(?<=a)b").is_err());
        assert!(Regex::new("[a-z&&[^b]]").is_err());
        assert!(Regex::new("(a").is_err());
    }
}
