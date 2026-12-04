//! The part of YAML a detekt configuration uses: nested block maps, block and flow lists, plain
//! and quoted scalars, comments, `&anchor` / `*alias`, and `|` / `>` block scalars. Not a YAML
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
    let (mut single, mut double) = (false, false);
    for i in 0..b.len() {
        match b[i] {
            b'\'' if !double => single = !single,
            b'"' if !single && (i == 0 || b[i - 1] != b'\\') => double = !double,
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
                items.push(self.scalar_or_flow(rest));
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
        } else if inline == "|" || inline == ">" || inline == "|-" || inline == ">-" {
            self.block_scalar(indent, inline.starts_with('>'))
        } else {
            self.scalar_or_flow(inline)
        };
        if let Some(name) = anchor {
            self.anchors.push((name, v.clone()));
        }
        v
    }

    fn block_scalar(&mut self, indent: usize, fold: bool) -> Yaml {
        // Raw lines after the key's line, while indented more than the key (or blank).
        let start_raw = if self.pos > 0 { self.index[self.pos - 1] + 1 } else { 0 };
        let mut out = String::new();
        let mut base: Option<usize> = None;
        let mut i = start_raw;
        while i < self.raw.len() {
            let line = self.raw[i];
            if line.trim().is_empty() {
                out.push('\n');
                i += 1;
                continue;
            }
            let ind = line.len() - line.trim_start().len();
            if ind <= indent {
                break;
            }
            let b = *base.get_or_insert(ind);
            out.push_str(&line[b.min(ind)..]);
            out.push(if fold { ' ' } else { '\n' });
            i += 1;
        }
        while self.pos < self.lines.len() && self.index[self.pos] < i {
            self.pos += 1;
        }
        Yaml::Scalar(out.trim_end().to_string())
    }

    fn scalar_or_flow(&mut self, s: &str) -> Yaml {
        let s = s.trim();
        if let Some(name) = s.strip_prefix('*') {
            return self.anchors.iter().rev().find(|(n, _)| n == name).map(|(_, v)| v.clone()).unwrap_or(Yaml::Null);
        }
        if s.starts_with('[') {
            let mut text = s.to_string();
            // A flow list may run over several lines.
            while !balanced(&text) && self.pos < self.lines.len() {
                text.push(' ');
                text.push_str(self.lines[self.pos].text);
                self.pos += 1;
            }
            let inner = text.trim().trim_start_matches('[').trim_end_matches(']');
            return Yaml::List(split_flow(inner).into_iter().map(|i| Yaml::Scalar(unquote(i.trim()))).filter(|y| y != &Yaml::Scalar(String::new())).collect());
        }
        if s == "~" || s == "null" {
            return Yaml::Null;
        }
        Yaml::Scalar(unquote(s))
    }
}

fn balanced(s: &str) -> bool {
    let (mut depth, mut single, mut double) = (0i32, false, false);
    for c in s.chars() {
        match c {
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            '[' if !single && !double => depth += 1,
            ']' if !single && !double => depth -= 1,
            _ => {}
        }
    }
    depth <= 0
}

fn split_flow(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut single, mut double, mut start) = (false, false, 0usize);
    for (i, c) in s.char_indices() {
        match c {
            '\'' if !double => single = !single,
            '"' if !single => double = !double,
            ',' if !single && !double => {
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
    let (mut single, mut double) = (false, false);
    for i in 0..b.len() {
        match b[i] {
            b'\'' if !double => single = !single,
            b'"' if !single => double = !double,
            b':' if !single && !double && (i + 1 == b.len() || b[i + 1] == b' ') => {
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
}
