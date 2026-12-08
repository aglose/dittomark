//! The part of YAML a detekt configuration uses: nested block maps, block and flow lists, flow
//! maps, plain and quoted scalars, comments, `&anchor` / `*alias`, and `|` / `>` block scalars
//! with their chomping indicators (`|-`, `|+`). Not a YAML
//! implementation, and not meant to become one.

#[derive(Clone, Debug, PartialEq)]
pub enum Yaml {
    Map(Vec<(String, Yaml)>),
    List(Vec<Yaml>),
    Scalar(String),
    Null,
}

impl Yaml {
    pub fn get(&self, key: &str) -> Option<&Yaml> {
        match self {
            Yaml::Map(m) => m.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Yaml::Scalar(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self.as_str()? {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.as_str()?.trim().parse().ok()
    }

    /// A list of strings: a YAML list, or (as detekt also accepts) one comma-separated string.
    pub fn as_str_list(&self) -> Vec<String> {
        match self {
            Yaml::List(items) => items
                .iter()
                .filter_map(|i| match i {
                    Yaml::Scalar(s) => Some(s.clone()),
                    // A list of maps, as detekt writes values with reasons: `- value: 'x'`.
                    Yaml::Map(_) => i.get("value").and_then(|v| v.as_str()).map(|s| s.to_string()),
                    _ => None,
                })
                .collect(),
            Yaml::Scalar(s) => s.split(',').map(|p| p.trim().to_string()).filter(|p| !p.is_empty()).collect(),
            _ => Vec::new(),
        }
    }
}

/// Merge detekt configurations read in order, as detekt does with several `--config` files
/// (`CompositeConfig`, the later file looked up first): maps merge key by key, and any other value
/// of a later file replaces the earlier one. A key a later file leaves empty (`key:` or `~`)
/// keeps the earlier value, since detekt falls back to the next file when a lookup finds nothing.
pub fn merge(base: Yaml, over: Yaml) -> Yaml {
    match (base, over) {
        (base, Yaml::Null) => base,
        (Yaml::Map(mut entries), Yaml::Map(more)) => {
            for (k, v) in more {
                // `get` takes a repeated key's last entry: merge into that one.
                match entries.iter().rposition(|(e, _)| *e == k) {
                    Some(i) => {
                        let old = std::mem::replace(&mut entries[i].1, Yaml::Null);
                        entries[i].1 = merge(old, v);
                    }
                    None => entries.push((k, v)),
                }
            }
            Yaml::Map(entries)
        }
        (_, over) => over,
    }
}

/// Write a value back as YAML text that `parse` reads as the same value (for plugins, which
/// are given the configuration as text). Every scalar is quoted, so none reads as `~` or an alias.
pub fn to_text(y: &Yaml) -> String {
    let mut out = String::new();
    match y {
        Yaml::Map(m) if !m.is_empty() => write_map(m, 0, &mut out),
        Yaml::List(l) if !l.is_empty() => write_list(l, 0, &mut out),
        Yaml::Null => {}
        other => {
            out.push_str(&inline_text(other));
            out.push('\n');
        }
    }
    out
}

fn write_map(m: &[(String, Yaml)], indent: usize, out: &mut String) {
    for (k, v) in m {
        out.push_str(&" ".repeat(indent));
        out.push_str(&quote(k));
        out.push(':');
        write_child(v, indent, out);
    }
}

fn write_list(l: &[Yaml], indent: usize, out: &mut String) {
    for v in l {
        out.push_str(&" ".repeat(indent));
        out.push('-');
        write_child(v, indent, out);
    }
}

/// A value after `key:` or `-`: on the same line, or as a block indented below it.
fn write_child(v: &Yaml, indent: usize, out: &mut String) {
    match v {
        Yaml::Map(m) if !m.is_empty() => {
            out.push('\n');
            write_map(m, indent + 2, out);
        }
        Yaml::List(l) if !l.is_empty() => {
            out.push('\n');
            write_list(l, indent + 2, out);
        }
        _ => {
            out.push(' ');
            out.push_str(&inline_text(v));
            out.push('\n');
        }
    }
}

fn inline_text(v: &Yaml) -> String {
    match v {
        Yaml::Scalar(s) => quote(s),
        Yaml::Map(_) => "{}".to_string(),
        Yaml::List(_) => "[]".to_string(),
        Yaml::Null => "~".to_string(),
    }
}

/// A scalar quoted the way `unquote` reads it back: single quotes, or double quotes with escapes
/// when it holds a line break or tab (single-quoted text cannot).
fn quote(s: &str) -> String {
    if s.contains(['\n', '\t']) {
        let mut out = String::from("\"");
        for c in s.chars() {
            match c {
                '\n' => out.push_str("\\n"),
                '\t' => out.push_str("\\t"),
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                c => out.push(c),
            }
        }
        out.push('"');
        out
    } else {
        format!("'{}'", s.replace('\'', "''"))
    }
}

struct Line<'a> {
    indent: usize,
    text: &'a str,
}

pub fn parse(src: &str) -> Yaml {
    let mut lines = Vec::new();
    let mut raw_lines: Vec<&str> = Vec::new();
    for raw in src.lines() {
        raw_lines.push(raw);
    }
    // Keep raw lines for block scalars; build the significant lines with their raw index.
    let mut index = Vec::new();
    for (i, raw) in raw_lines.iter().enumerate() {
        let stripped = strip_comment(raw);
        let trimmed = stripped.trim_end();
        if trimmed.trim().is_empty() || trimmed.trim() == "---" {
            continue;
        }
        let indent = trimmed.len() - trimmed.trim_start().len();
        lines.push(Line { indent, text: trimmed.trim_start() });
        index.push(i);
    }
    let mut p = P { lines, index, raw: raw_lines, pos: 0, anchors: Vec::new() };
    if p.lines.is_empty() {
        return Yaml::Null;
    }
    let indent = p.lines[0].indent;
    p.block(indent)
}

/// Cut a `# comment` off a line, leaving `#` inside quotes alone.
fn strip_comment(line: &str) -> &str {
    let b = line.as_bytes();
    let (mut single, mut double, mut escaped) = (false, false, false);
    for i in 0..b.len() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match b[i] {
            b'\\' if double => escaped = true,
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b'#' if !single && !double && (i == 0 || b[i - 1] == b' ' || b[i - 1] == b'\t') => return &line[..i],
            _ => {}
        }
    }
    line
}

struct P<'a> {
    lines: Vec<Line<'a>>,
    index: Vec<usize>,
    raw: Vec<&'a str>,
    pos: usize,
    anchors: Vec<(String, Yaml)>,
}

impl<'a> P<'a> {
    fn block(&mut self, indent: usize) -> Yaml {
        if self.pos >= self.lines.len() {
            return Yaml::Null;
        }
        if self.lines[self.pos].text.starts_with("- ") || self.lines[self.pos].text == "-" {
            self.list(indent)
        } else {
            self.map(indent)
        }
    }

    fn list(&mut self, indent: usize) -> Yaml {
        let mut items = Vec::new();
        while self.pos < self.lines.len() {
            let (li, text) = (self.lines[self.pos].indent, self.lines[self.pos].text);
            if li != indent || !(text.starts_with("- ") || text == "-") {
                break;
            }
            let rest = text[1..].trim_start();
            if rest.is_empty() {
                self.pos += 1;
                if self.pos < self.lines.len() && self.lines[self.pos].indent > indent {
                    let child = self.lines[self.pos].indent;
                    items.push(self.block(child));
                } else {
                    items.push(Yaml::Null);
                }
            } else if let Some((key, value)) = split_key(rest) {
                // `- key: value`, the first entry of a map that continues on the lines below.
                let child_indent = indent + (text.len() - rest.len());
                let mut entries = Vec::new();
                self.pos += 1;
                let v = self.value(value, child_indent);
                entries.push((key, v));
                if self.pos < self.lines.len() && self.lines[self.pos].indent == child_indent && !self.lines[self.pos].text.starts_with("- ") {
                    if let Yaml::Map(more) = self.map(child_indent) {
                        entries.extend(more);
                    }
                }
                items.push(Yaml::Map(entries));
            } else {
                self.pos += 1;
                items.push(self.value(rest, indent));
            }
        }
        Yaml::List(items)
    }

    fn map(&mut self, indent: usize) -> Yaml {
        let mut entries = Vec::new();
        while self.pos < self.lines.len() {
            let (li, text) = (self.lines[self.pos].indent, self.lines[self.pos].text);
            if li != indent {
                break;
            }
            let Some((key, value)) = split_key(text) else {
                self.pos += 1;
                continue;
            };
            self.pos += 1;
            let v = self.value(value, indent);
            entries.push((key, v));
        }
        Yaml::Map(entries)
    }

    /// The value after `key:`: on the same line, or the more-indented block below.
    fn value(&mut self, inline: &str, indent: usize) -> Yaml {
        let mut inline = inline.trim();
        let mut anchor = None;
        if let Some(rest) = inline.strip_prefix('&') {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            anchor = Some(rest[..end].to_string());
            inline = rest[end..].trim();
        }
        let v = if inline.is_empty() {
            if self.pos < self.lines.len() {
                let next = &self.lines[self.pos];
                // A list may sit at the same indent as its key.
                if next.indent > indent || (next.indent == indent && (next.text.starts_with("- ") || next.text == "-")) {
                    let child = next.indent;
                    self.block(child)
                } else {
                    Yaml::Null
                }
            } else {
                Yaml::Null
            }
        } else if matches!(inline, "|" | ">" | "|-" | ">-" | "|+" | ">+") {
            let chomp = match inline.as_bytes().get(1) {
                Some(b'-') => Chomp::Strip,
                Some(b'+') => Chomp::Keep,
                _ => Chomp::Clip,
            };
            self.block_scalar(indent, inline.starts_with('>'), chomp)
        } else {
            self.scalar_or_flow(inline)
        };
        if let Some(name) = anchor {
            self.anchors.push((name, v.clone()));
        }
        v
    }

    /// A `|` (literal) or `>` (folded) block scalar: the raw lines after the key's line while they
    /// are indented more than the key (or blank). Its final line breaks follow the chomping
    /// indicator: clip (none) keeps one, strip (`-`) none, keep (`+`) all.
    fn block_scalar(&mut self, indent: usize, fold: bool, chomp: Chomp) -> Yaml {
        let start_raw = if self.pos > 0 { self.index[self.pos - 1] + 1 } else { 0 };
        let mut out = String::new();
        let mut base: Option<usize> = None;
        let mut i = start_raw;
        // Blank lines not yet known to be inside the text (they may be its trailing ones).
        let mut blanks = 0usize;
        let mut prev_text = false;
        while i < self.raw.len() {
            let line = self.raw[i];
            if line.trim().is_empty() {
                blanks += 1;
                i += 1;
                continue;
            }
            let ind = line.len() - line.trim_start().len();
            if ind <= indent {
                break;
            }
            let b = *base.get_or_insert(ind);
            if prev_text {
                if fold {
                    // Folding: a single line break is a space; each blank line is one `\n`.
                    if blanks == 0 {
                        out.push(' ');
                    }
                } else {
                    out.push('\n');
                }
            }
            for _ in 0..blanks {
                out.push('\n');
            }
            blanks = 0;
            out.push_str(&line[b.min(ind)..]);
            prev_text = true;
            i += 1;
        }
        while self.pos < self.lines.len() && self.index[self.pos] < i {
            self.pos += 1;
        }
        if prev_text {
            match chomp {
                Chomp::Strip => {}
                Chomp::Clip => out.push('\n'),
                Chomp::Keep => {
                    out.push('\n');
                    for _ in 0..blanks {
                        out.push('\n');
                    }
                }
            }
        } else if chomp == Chomp::Keep {
            for _ in 0..blanks {
                out.push('\n');
            }
        }
        Yaml::Scalar(out)
    }

    fn scalar_or_flow(&mut self, s: &str) -> Yaml {
        let s = s.trim();
        if let Some(name) = s.strip_prefix('*') {
            return self.anchors.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v.clone()).unwrap_or(Yaml::Null);
        }
        if s.starts_with('[') || s.starts_with('{') {
            let mut text = s.to_string();
            // A flow collection may run over several lines.
            while !balanced(&text) && self.pos < self.lines.len() {
                text.push(' ');
                text.push_str(self.lines[self.pos].text);
                self.pos += 1;
            }
            return flow(text.trim());
        }
        if s == "~" || s == "null" {
            return Yaml::Null;
        }
        Yaml::Scalar(unquote(s))
    }
}

fn balanced(s: &str) -> bool {
    let (mut depth, mut single, mut double, mut escaped) = (0i32, false, false, false);
    for c in s.chars() {
        // Inside double quotes a backslash escapes the next character (`\"` does not close them).
        if std::mem::take(&mut escaped) {
            continue;
        }
        match c {
            '\\' if double => escaped = true,
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            '[' | '{' if !single && !double => depth += 1,
            ']' | '}' if !single && !double => depth -= 1,
            _ => {}
        }
    }
    depth <= 0
}

#[derive(Clone, Copy, PartialEq)]
enum Chomp {
    Clip,
    Strip,
    Keep,
}

/// A flow collection: `[a, 'b', [c]]` or `{ kind: [Fun], annotated: [Composable] }`, nested.
fn flow(s: &str) -> Yaml {
    let s = s.trim();
    if let Some(inner) = s.strip_prefix('[') {
        let inner = inner.strip_suffix(']').unwrap_or(inner);
        return Yaml::List(split_flow(inner).into_iter().map(|i| i.trim()).filter(|i| !i.is_empty()).map(flow).collect());
    }
    if let Some(inner) = s.strip_prefix('{') {
        let inner = inner.strip_suffix('}').unwrap_or(inner);
        let mut entries = Vec::new();
        for item in split_flow(inner) {
            let item = item.trim();
            if item.is_empty() {
                continue;
            }
            match split_key(item) {
                Some((k, v)) => entries.push((k, if v.trim().is_empty() { Yaml::Null } else { flow(v) })),
                None => entries.push((unquote(item), Yaml::Null)),
            }
        }
        return Yaml::Map(entries);
    }
    if s == "~" || s == "null" {
        return Yaml::Null;
    }
    Yaml::Scalar(unquote(s))
}

/// Split a flow collection's inside at the commas of its own level.
fn split_flow(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut single, mut double, mut start, mut depth, mut escaped) = (false, false, 0usize, 0i32, false);
    for (i, c) in s.char_indices() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match c {
            '\\' if double => escaped = true,
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            '[' | '{' if !single && !double => depth += 1,
            ']' | '}' if !single && !double => depth -= 1,
            ',' if !single && !double && depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

/// Split `key: value` at the first `: ` (or trailing `:`) outside quotes.
fn split_key(text: &str) -> Option<(String, &str)> {
    let b = text.as_bytes();
    let (mut single, mut double, mut depth, mut escaped) = (false, false, 0i32, false);
    for i in 0..b.len() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match b[i] {
            b'\\' if double => escaped = true,
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b'[' | b'{' if !single && !double => depth += 1,
            b']' | b'}' if !single && !double => depth -= 1,
            b':' if !single && !double && depth == 0 && (i + 1 == b.len() || b[i + 1] == b' ') => {
                return Some((unquote(text[..i].trim()), &text[i + 1..]));
            }
            _ => {}
        }
    }
    None
}

fn unquote(s: &str) -> String {
    let b = s.as_bytes();
    if b.len() >= 2 && b[0] == b'\'' && b[b.len() - 1] == b'\'' {
        return s[1..s.len() - 1].replace("''", "'");
    }
    if b.len() >= 2 && b[0] == b'"' && b[b.len() - 1] == b'"' {
        let inner = &s[1..s.len() - 1];
        let mut out = String::with_capacity(inner.len());
        let mut chars = inner.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some(other) => out.push(other),
                    None => {}
                }
            } else {
                out.push(c);
            }
        }
        return out;
    }
    s.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detekt_shapes() {
        let y = parse(
            "# c\ncomplexity:\n  LongMethod:\n    active: true\n    allowedLines: 60 # x\n    ignoreAnnotated: ['Composable', \"Preview\"]\nstyle:\n  MagicNumber:\n    excludes: &tests\n      - '**/test/**'\n      - '**/x/**'\n    ignoreNumbers:\n      - '-1'\n      - '0'\n  Other:\n    excludes: *tests\n  ForbiddenComment:\n    comments:\n      - reason: 'r'\n        value: 'FIXME:'\n      - value: 'TODO:'\n",
        );
        let lm = y.get("complexity").unwrap().get("LongMethod").unwrap();
        assert_eq!(lm.get("active").unwrap().as_bool(), Some(true));
        assert_eq!(lm.get("allowedLines").unwrap().as_i64(), Some(60));
        assert_eq!(lm.get("ignoreAnnotated").unwrap().as_str_list(), vec!["Composable", "Preview"]);
        let st = y.get("style").unwrap();
        assert_eq!(st.get("MagicNumber").unwrap().get("excludes").unwrap().as_str_list(), vec!["**/test/**", "**/x/**"]);
        assert_eq!(st.get("Other").unwrap().get("excludes").unwrap().as_str_list(), vec!["**/test/**", "**/x/**"]);
        assert_eq!(st.get("MagicNumber").unwrap().get("ignoreNumbers").unwrap().as_str_list(), vec!["-1", "0"]);
        assert_eq!(st.get("ForbiddenComment").unwrap().get("comments").unwrap().as_str_list(), vec!["FIXME:", "TODO:"]);
    }

    #[test]
    fn block_scalars_chomp() {
        let y = parse("a: |\n  one\n  two\n\nb: |-\n  x\n\nc: |+\n  y\n\n\nd: >\n  f\n  g\n\n  h\ne: x\n");
        assert_eq!(y.get("a").unwrap().as_str(), Some("one\ntwo\n"));
        assert_eq!(y.get("b").unwrap().as_str(), Some("x"));
        assert_eq!(y.get("c").unwrap().as_str(), Some("y\n\n\n"));
        assert_eq!(y.get("d").unwrap().as_str(), Some("f g\nh\n"));
        assert_eq!(y.get("e").unwrap().as_str(), Some("x"));
    }

    #[test]
    fn flow_maps() {
        let y = parse("r:\n  match: { kind: [Fun], annotated: [Composable, 'Preview'] }\n  list: [{ a: 1 }, [x, y]]\n");
        let m = y.get("r").unwrap().get("match").unwrap();
        assert_eq!(m.get("kind").unwrap().as_str_list(), vec!["Fun"]);
        assert_eq!(m.get("annotated").unwrap().as_str_list(), vec!["Composable", "Preview"]);
        let l = y.get("r").unwrap().get("list").unwrap();
        assert_eq!(l, &Yaml::List(vec![Yaml::Map(vec![("a".into(), Yaml::Scalar("1".into()))]), Yaml::List(vec![Yaml::Scalar("x".into()), Yaml::Scalar("y".into())])]));
    }

    #[test]
    fn merge_later_wins() {
        let base = parse("style:\n  MagicNumber:\n    active: true\n    ignoreNumbers: ['-1', '0', '1']\n  MaxLineLength:\n    maxLineLength: 120\ncomplexity:\n  LongMethod:\n    active: true\n");
        let over = parse("style:\n  MagicNumber:\n    ignoreNumbers: ['2']\n  MaxLineLength:\n    active: false\n    maxLineLength: ~\nnaming:\n  active: false\n");
        let y = merge(base, over);
        let mn = y.get("style").unwrap().get("MagicNumber").unwrap();
        // Nested maps merge; a list is replaced, not appended to.
        assert_eq!(mn.get("active").unwrap().as_bool(), Some(true));
        assert_eq!(mn.get("ignoreNumbers").unwrap().as_str_list(), vec!["2"]);
        let ml = y.get("style").unwrap().get("MaxLineLength").unwrap();
        assert_eq!(ml.get("active").unwrap().as_bool(), Some(false));
        // An empty value in the later file falls back to the earlier one.
        assert_eq!(ml.get("maxLineLength").unwrap().as_i64(), Some(120));
        assert_eq!(y.get("complexity").unwrap().get("LongMethod").unwrap().get("active").unwrap().as_bool(), Some(true));
        assert_eq!(y.get("naming").unwrap().get("active").unwrap().as_bool(), Some(false));
        // A later scalar replaces an earlier map, and the other way round.
        assert_eq!(merge(parse("a:\n  b: 1\n"), parse("a: x\n")).get("a").unwrap().as_str(), Some("x"));
        assert_eq!(merge(parse("a: x\n"), parse("a:\n  b: 1\n")).get("a").unwrap().get("b").unwrap().as_i64(), Some(1));
        assert_eq!(merge(Yaml::Null, parse("a: 1\n")), parse("a: 1\n"));
    }

    #[test]
    fn to_text_round_trips() {
        let src = "# c\nstyle:\n  MagicNumber:\n    active: true\n    ignoreNumbers: ['-1', \"0\"]\n    excludes: []\n    empty:\n    flow: {}\n  'odd: key':\n    v: \"it's # not a comment\"\n    n: 'null'\n    star: '*x'\n    text: |\n      one\n      two\\ \"q\"\n      \tz\n  ForbiddenComment:\n    comments:\n      - reason: 'r'\n        value: 'FIXME:'\n      - - nested\n        - list\n      - ~\n";
        let y = parse(src);
        let text = to_text(&y);
        assert_eq!(parse(&text), y, "{text}");
        // Double-quoted text (a line break or tab) with quotes, `: `, `#` and a final backslash.
        let odd = Yaml::Map(vec![("k".into(), Yaml::List(vec![Yaml::Scalar("say \"hi: now\n# x \\".into()), Yaml::Scalar("[a, {b\t".into())]))]);
        assert_eq!(parse(&to_text(&odd)), odd, "{}", to_text(&odd));
        assert_eq!(to_text(&Yaml::Null), "");
        assert_eq!(parse(&to_text(&Yaml::Map(Vec::new()))), Yaml::Map(Vec::new()));
    }

    #[test]
    fn list_block_scalars_do_not_swallow_following_rules() {
        let src = "\
rules:
  - id: First
    message: m1
    pattern: fun $F($$$)
    tests:
      match:
        - |
          @Composable
          fun BadName() {
              val x = 1
          }
        - >
          fun AnotherBad() =
          Unit
  - id: Second
    message: m2
    pattern: class $C
";
        let y = parse(src);
        let rules = match y.get("rules") {
            Some(Yaml::List(l)) => l,
            other => panic!("expected rules list, got {other:?}"),
        };
        assert_eq!(rules.len(), 2, "expected 2 rules, got {rules:?}");
        assert_eq!(rules[0].get("id").and_then(|v| v.as_str()), Some("First"));
        assert_eq!(rules[1].get("id").and_then(|v| v.as_str()), Some("Second"));
        let matches = match rules[0].get("tests").and_then(|t| t.get("match")) {
            Some(Yaml::List(l)) => l,
            other => panic!("expected match list, got {other:?}"),
        };
        assert_eq!(matches.len(), 2);
        assert_eq!(
            matches[0].as_str(),
            Some("@Composable\nfun BadName() {\n    val x = 1\n}\n")
        );
        assert_eq!(matches[1].as_str(), Some("fun AnotherBad() = Unit\n"));
    }
}
