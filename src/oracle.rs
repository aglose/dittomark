//! Parity: how greenlight's findings compare with what detekt and Android lint themselves reported.
//!
//! greenlight's claim is that a rule here reports what the rule of the same id reports there. This is
//! the check of that claim: read the other tool's report, and for every rule count the findings
//! both made, the ones only it made (missed) and the ones only greenlight made (extra).

use crate::engine::Run;
use crate::rules::Severity;
use crate::xml::{XmlDoc, XmlFile};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Expected {
    pub rule: String,
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub msg: String,
    /// The severity the report gives it (`error`, `warning`, …), as written.
    pub severity: String,
    /// The text of the reported line (lint's `errorLine1`), when the report gives it.
    pub text: Option<String>,
}

/// An attribute's value with its entity and character references decoded (detekt's and lint's
/// writers use `&#xe9;`, `&#xA;` for what is not ASCII or not printable). A line break written
/// as it is stays a line break: detekt's checkstyle writer puts a message's line breaks in the
/// attribute raw, so the value is not normalised as an XML parser would.
fn attr(f: &XmlFile, e: u32, name: &[u8]) -> String {
    decode_refs(f.attr_str(e, name).unwrap_or(b""))
}

/// `&lt;` `&gt;` `&quot;` `&apos;` `&amp;` and `&#N;` / `&#xH;` decoded; anything else kept.
pub fn decode_refs(v: &[u8]) -> String {
    let s = String::from_utf8_lossy(v);
    if !s.contains('&') {
        return s.into_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest: &str = &s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(end) = rest.find(';').filter(|&e| e <= 12) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let name = &rest[1..end];
        let ch = match name {
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "amp" => Some('&'),
            _ => {
                let n = if let Some(h) = name.strip_prefix("#x").or_else(|| name.strip_prefix("#X")) {
                    u32::from_str_radix(h, 16).ok()
                } else if let Some(d) = name.strip_prefix('#') {
                    d.parse().ok()
                } else {
                    None
                };
                n.and_then(char::from_u32)
            }
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn is_windows_abs(p: &str) -> bool {
    let b = p.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'/'
}

fn strip_root<'a>(path: &'a str, root: &str) -> Option<&'a str> {
    if root.is_empty() {
        return None;
    }
    let matches_prefix = if path.starts_with(root) {
        true
    } else if is_windows_abs(path) && is_windows_abs(root) {
        path.as_bytes()[0].eq_ignore_ascii_case(&root.as_bytes()[0]) && path[1..].starts_with(&root[1..])
    } else {
        false
    };
    if !matches_prefix {
        return None;
    }
    let rest = &path[root.len()..];
    (rest.is_empty() || rest.starts_with('/')).then_some(rest)
}

/// Normalise a path from a report to one relative to the root: strip the root if it is absolute,
/// resolve it against `base` if it is relative, and fold away `..`.
fn normalise(path: &str, root: &Path, base: &str) -> String {
    let path_norm = path.replace('\\', "/");
    let root_norm = root.to_string_lossy().replace('\\', "/");
    let root_norm = root_norm.trim_end_matches('/');
    let rel = if let Some(r) = strip_root(&path_norm, root_norm) {
        r.trim_start_matches('/').to_string()
    } else if path_norm.starts_with('/') || is_windows_abs(&path_norm) {
        // Reports may spell the same file through a symlink (macOS `/var` -> `/private/var`) or
        // Windows 8.3 short path (`RUNNER~1`) while `root` is canonical.
        crate::paths::canonical(Path::new(path))
            .ok()
            .and_then(|c| {
                let c = c.to_string_lossy().replace('\\', "/");
                strip_root(&c, root_norm)
                    .or_else(|| {
                        let r = crate::paths::canonical(root).ok()?;
                        let r = r.to_string_lossy().replace('\\', "/");
                        strip_root(&c, r.trim_end_matches('/'))
                    })
                    .map(|r| r.trim_start_matches('/').to_string())
            })
            .unwrap_or(path_norm)
    } else if base.is_empty() {
        path_norm
    } else {
        format!("{}/{path_norm}", base.replace('\\', "/"))
    };
    let abs = rel.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for p in rel.split('/') {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    if abs {
        format!("/{}", parts.join("/"))
    } else {
        parts.join("/")
    }
}

/// detekt's checkstyle report: `<file name=…><error line column source="detekt.Rule"/></file>`.
pub fn read_detekt(path: &Path, root: &Path) -> Result<Vec<Expected>, String> {
    let src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut doc = XmlDoc::default();
    doc.parse(&src);
    let f = XmlFile { path: "", src: &src, doc: &doc, kind: crate::rules::XmlKind::Other };
    let mut out = Vec::new();
    let mut file = String::new();
    for e in 0..doc.elems.len() as u32 {
        match f.name(e) {
            b"file" => file = normalise(&attr(&f, e, b"name"), root, ""),
            b"error" => {
                let source = attr(&f, e, b"source");
                let source = source.as_str();
                out.push(Expected {
                    rule: source.rsplit('.').next().unwrap_or(source).to_string(),
                    file: file.clone(),
                    line: attr(&f, e, b"line").parse().unwrap_or(0),
                    col: attr(&f, e, b"column").parse().unwrap_or(0),
                    msg: attr(&f, e, b"message"),
                    severity: attr(&f, e, b"severity"),
                    text: None,
                });
            }
            _ => {}
        }
    }
    Ok(out)
}

/// ktlint's checkstyle XML (`--reporter=checkstyle`) or SARIF JSON (`--reporter=sarif`).
pub fn read_ktlint(path: &Path, root: &Path) -> Result<Vec<Expected>, String> {
    let src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let body = src.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&src);
    if body.trim_ascii_start().starts_with(b"{") {
        let s = std::str::from_utf8(body).map_err(|e| format!("{}: {e}", path.display()))?;
        return parse_ktlint_sarif(s, root).map_err(|e| format!("{}: {e}", path.display()));
    }
    let mut doc = XmlDoc::default();
    doc.parse(&src);
    let f = XmlFile { path: "", src: &src, doc: &doc, kind: crate::rules::XmlKind::Other };
    let mut out = Vec::new();
    let mut file = String::new();
    for e in 0..doc.elems.len() as u32 {
        match f.name(e) {
            b"file" => file = normalise(&attr(&f, e, b"name"), root, ""),
            b"error" => out.push(Expected {
                rule: attr(&f, e, b"source"),
                file: file.clone(),
                line: attr(&f, e, b"line").parse().unwrap_or(0),
                col: attr(&f, e, b"column").parse().unwrap_or(0),
                msg: attr(&f, e, b"message"),
                severity: attr(&f, e, b"severity"),
                text: None,
            }),
            _ => {}
        }
    }
    Ok(out)
}

fn parse_ktlint_sarif(src: &str, root: &Path) -> Result<Vec<Expected>, String> {
    let doc = JsonParser::new(src).parse()?;
    let runs = doc.get("runs").and_then(Json::as_array).unwrap_or(&[]);
    let mut out = Vec::new();
    for run in runs {
        let results = run.get("results").and_then(Json::as_array).unwrap_or(&[]);
        for res in results {
            let rule = res.get("ruleId").and_then(Json::as_str).unwrap_or("").to_string();
            let msg = res
                .get("message")
                .and_then(|m| m.get("text").or_else(|| m.get("markdown")))
                .and_then(Json::as_str)
                .unwrap_or("")
                .to_string();
            let severity = match res.get("level").and_then(Json::as_str) {
                Some("warning") => "warning",
                Some("note") => "info",
                _ => "error",
            }
            .to_string();
            let loc = res.get("locations").and_then(Json::as_array).and_then(|l| l.first());
            let phys = loc.and_then(|l| l.get("physicalLocation"));
            let raw_uri = phys.and_then(|p| p.get("artifactLocation")).and_then(|a| a.get("uri")).and_then(Json::as_str).unwrap_or("");
            let decoded = sarif_uri_path(raw_uri);
            let file = if decoded.is_empty() { String::new() } else { normalise(&decoded, root, "") };
            let region = phys.and_then(|p| p.get("region"));
            let line = region.and_then(|r| r.get("startLine")).and_then(Json::as_u32).unwrap_or(1);
            let col = region.and_then(|r| r.get("startColumn")).and_then(Json::as_u32).unwrap_or(1);
            out.push(Expected { rule, file, line, col, msg, severity, text: None });
        }
    }
    Ok(out)
}

fn sarif_uri_path(uri: &str) -> String {
    let stripped = if let Some(rest) = uri.strip_prefix("file://") {
        // file:///abs/path -> /abs/path; file://localhost/abs/path -> /abs/path
        rest.strip_prefix("localhost").unwrap_or(rest)
    } else if let Some(rest) = uri.strip_prefix("file:") {
        rest
    } else {
        uri
    };
    let decoded = percent_decode(stripped);
    let b = decoded.as_bytes();
    if b.len() >= 4 && b[0] == b'/' && b[1].is_ascii_alphabetic() && b[2] == b':' && b[3] == b'/' {
        decoded[1..].to_string()
    } else {
        decoded
    }
}

fn percent_decode(s: &str) -> String {
    if !s.contains('%') {
        return s.to_string();
    }
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[allow(dead_code)]
#[derive(Debug)]
enum Json {
    Null,
    Bool(bool),
    Num(i64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(entries) => entries.iter().rev().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }
    fn as_u32(&self) -> Option<u32> {
        match self {
            Json::Num(n) => u32::try_from(*n).ok(),
            _ => None,
        }
    }
    fn as_array(&self) -> Option<&[Json]> {
        match self {
            Json::Arr(v) => Some(v),
            _ => None,
        }
    }
}

struct JsonParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JsonParser<'a> {
    fn new(s: &'a str) -> Self {
        Self { b: s.as_bytes(), i: 0 }
    }
    fn parse(mut self) -> Result<Json, String> {
        self.ws();
        let v = self.value()?;
        self.ws();
        if self.i < self.b.len() {
            return Err(format!("trailing JSON content at byte {}", self.i));
        }
        Ok(v)
    }
    fn ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\t' | b'\n' | b'\r') {
            self.i += 1;
        }
    }
    fn peek(&self) -> Option<u8> {
        self.b.get(self.i).copied()
    }
    fn next(&mut self) -> Result<u8, String> {
        let c = self.peek().ok_or_else(|| format!("unexpected end of JSON at byte {}", self.i))?;
        self.i += 1;
        Ok(c)
    }
    fn expect(&mut self, ch: u8) -> Result<(), String> {
        let got = self.next()?;
        if got != ch {
            return Err(format!("expected `{}` at byte {}", ch as char, self.i - 1));
        }
        Ok(())
    }
    fn value(&mut self) -> Result<Json, String> {
        self.ws();
        match self.peek() {
            Some(b'{') => self.object(),
            Some(b'[') => self.array(),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b't') if self.b[self.i..].starts_with(b"true") => {
                self.i += 4;
                Ok(Json::Bool(true))
            }
            Some(b'f') if self.b[self.i..].starts_with(b"false") => {
                self.i += 5;
                Ok(Json::Bool(false))
            }
            Some(b'n') if self.b[self.i..].starts_with(b"null") => {
                self.i += 4;
                Ok(Json::Null)
            }
            Some(c) if c == b'-' || c.is_ascii_digit() => self.number(),
            _ => Err(format!("unexpected token in JSON at byte {}", self.i)),
        }
    }
    fn object(&mut self) -> Result<Json, String> {
        self.expect(b'{')?;
        self.ws();
        let mut entries = Vec::new();
        if self.peek() == Some(b'}') {
            self.i += 1;
            return Ok(Json::Obj(entries));
        }
        loop {
            self.ws();
            let key = self.string()?;
            self.ws();
            self.expect(b':')?;
            let val = self.value()?;
            entries.push((key, val));
            self.ws();
            match self.next()? {
                b',' => {}
                b'}' => return Ok(Json::Obj(entries)),
                c => return Err(format!("expected `,` or `}}` in JSON object, got `{}` at byte {}", c as char, self.i - 1)),
            }
        }
    }
    fn array(&mut self) -> Result<Json, String> {
        self.expect(b'[')?;
        self.ws();
        let mut items = Vec::new();
        if self.peek() == Some(b']') {
            self.i += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value()?);
            self.ws();
            match self.next()? {
                b',' => {}
                b']' => return Ok(Json::Arr(items)),
                c => return Err(format!("expected `,` or `]` in JSON array, got `{}` at byte {}", c as char, self.i - 1)),
            }
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        while self.i < self.b.len() {
            let start = self.i;
            while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' {
                self.i += 1;
            }
            let chunk = std::str::from_utf8(&self.b[start..self.i]).map_err(|e| e.to_string())?;
            out.push_str(chunk);
            match self.next()? {
                b'"' => return Ok(out),
                b'\\' => match self.next()? {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'b' => out.push('\x08'),
                    b'f' => out.push('\x0c'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        let u = self.hex4()?;
                        if (0xD800..=0xDBFF).contains(&u) && self.b[self.i..].starts_with(b"\\u") {
                            self.i += 2;
                            let low = self.hex4()?;
                            let cp = 0x10000 + (((u as u32 - 0xD800) << 10) | (low as u32 - 0xDC00));
                            if let Some(ch) = char::from_u32(cp) {
                                out.push(ch);
                            }
                        } else if let Some(ch) = char::from_u32(u as u32) {
                            out.push(ch);
                        }
                    }
                    other => out.push(other as char),
                },
                _ => unreachable!(),
            }
        }
        Err("unterminated JSON string".into())
    }
    fn hex4(&mut self) -> Result<u16, String> {
        if self.i + 4 > self.b.len() {
            return Err("incomplete \\uXXXX escape in JSON".into());
        }
        let s = std::str::from_utf8(&self.b[self.i..self.i + 4]).map_err(|e| e.to_string())?;
        self.i += 4;
        u16::from_str_radix(s, 16).map_err(|e| e.to_string())
    }
    fn number(&mut self) -> Result<Json, String> {
        let start = self.i;
        if self.peek() == Some(b'-') {
            self.i += 1;
        }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        let int_end = self.i;
        if self.peek() == Some(b'.') {
            self.i += 1;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.i += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.i += 1;
            }
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        let s = std::str::from_utf8(&self.b[start..int_end]).map_err(|e| e.to_string())?;
        let n = s.parse::<i64>().unwrap_or(0);
        Ok(Json::Num(n))
    }
}

/// A lint XML report or baseline: `<issue id=…><location file line column/></issue>`. Relative paths
/// start from `base` (a directory relative to the root); without one, from a baseline's own
/// directory, as lint writes them relative to the module that owns the baseline, and from the root
/// for any other report. A baseline's location may have no line or column: the line is left 0
/// (`place_by_text` finds it), the column is where `errorLine2`'s marker starts.
pub fn read_lint(path: &Path, root: &Path, base: Option<&str>) -> Result<Vec<Expected>, String> {
    let src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut doc = XmlDoc::default();
    doc.parse(&src);
    let f = XmlFile { path: "", src: &src, doc: &doc, kind: crate::rules::XmlKind::Other };
    let own;
    let base = match base {
        Some(b) => b,
        None => {
            own = if is_baseline(&f, path) { own_dir(path, root) } else { String::new() };
            own.as_str()
        }
    };
    let mut out = Vec::new();
    for e in 0..doc.elems.len() as u32 {
        if f.name(e) != b"issue" {
            continue;
        }
        let id = attr(&f, e, b"id");
        // The first location is where the issue is reported; the rest are related places.
        if let Some(loc) = f.children(e).find(|&c| f.name(c) == b"location") {
            let line = attr(&f, loc, b"line").parse().unwrap_or(0);
            let mut col = attr(&f, loc, b"column").parse().unwrap_or(0);
            let text = f.attr_str(e, b"errorLine1").map(decode_refs);
            if line == 0 && col == 0 {
                // errorLine2 underlines the reported range: `~~~` (or `^`) from the column on.
                let marker = attr(&f, e, b"errorLine2");
                if let Some(i) = marker.chars().position(|c| c != ' ') {
                    col = i as u32 + 1;
                }
            }
            out.push(Expected {
                rule: id,
                file: normalise(&attr(&f, loc, b"file"), root, base),
                line,
                col,
                msg: attr(&f, e, b"message"),
                severity: attr(&f, e, b"severity"),
                text,
            });
        }
    }
    Ok(out)
}

/// A lint baseline rather than a report: `<issues type="baseline">`, or, from lint versions that
/// did not write the type, a file named as lint names one (`lint-baseline*.xml`).
fn is_baseline(f: &XmlFile, path: &Path) -> bool {
    let typed = (0..f.doc.elems.len() as u32).find(|&e| f.name(e) == b"issues").is_some_and(|e| f.attr_str(e, b"type") == Some(b"baseline"));
    typed || path.file_name().is_some_and(|n| n.to_string_lossy().starts_with("lint-baseline"))
}

/// The directory holding `path`, relative to the root; empty if it is the root or outside it.
fn own_dir(path: &Path, root: &Path) -> String {
    let Some(dir) = crate::paths::canonical(path).ok().and_then(|p| p.parent().map(Path::to_path_buf)) else { return String::new() };
    let root = crate::paths::canonical(root).unwrap_or_else(|_| root.to_path_buf());
    dir.strip_prefix(&root).map(|r| r.to_string_lossy().replace('\\', "/")).unwrap_or_default()
}

/// The line of an expected finding that has its line's text but no line of greenlight's reads the
/// same: one that pairs with none of greenlight's findings, not even one without a line.
pub const UNPLACED: u32 = u32::MAX;

/// Give a line to each expected finding that has none but has its line's text (a lint baseline's
/// `errorLine1`): the line of a finding of greenlight's with the same rule and file whose source
/// line reads the same, leading and trailing whitespace aside. Each of greenlight's findings is
/// taken once; those with the same message and column are taken first, then the same message,
/// then the same column, then any, so that a different message shows as one. A baseline cannot
/// tell lines that read the same apart: a finding on one of them counts as on any. An expected
/// finding no line of which reads the same gets `UNPLACED` and shows as missed.
pub fn place_by_text(expected: &mut [Expected], run: &Run, root: &Path) {
    if !expected.iter().any(|e| e.line == 0 && e.text.is_some()) {
        return;
    }
    // (rule, file) -> greenlight's (line, col, message, taken)
    let mut ours: HashMap<(String, String), Vec<(u32, u32, &str, bool)>> = HashMap::new();
    for f in run.findings.iter().filter(|f| f.line > 0) {
        let key = (run.metas[f.rule as usize].id.to_string(), run.files[f.file as usize].rel.clone());
        ours.entry(key).or_default().push((f.line, f.col, f.msg.as_str(), false));
    }
    for v in ours.values_mut() {
        v.sort();
    }
    let mut sources: HashMap<String, Vec<String>> = HashMap::new();
    let todo: Vec<usize> = (0..expected.len()).filter(|&i| expected[i].line == 0 && expected[i].text.is_some()).collect();
    for (same_msg, same_col) in [(true, true), (true, false), (false, true), (false, false)] {
        for &i in &todo {
            let e = &mut expected[i];
            if e.line != 0 {
                continue;
            }
            let Some(cands) = ours.get_mut(&(e.rule.clone(), e.file.clone())) else { continue };
            let lines = sources.entry(e.file.clone()).or_insert_with(|| {
                let mut src = std::fs::read(root.join(&e.file)).unwrap_or_default();
                if e.file.ends_with(".xml") {
                    // As lint reads it: by its byte order mark or declared encoding (UTF-16 resources).
                    crate::xml::decode_xml(&mut src, &mut Vec::new());
                }
                let src = String::from_utf8_lossy(&src);
                src.trim_start_matches('\u{feff}').lines().map(str::to_string).collect()
            });
            let text = e.text.as_deref().unwrap_or("").trim();
            let pick = cands.iter().position(|&(l, c, m, taken)| {
                !taken && (!same_msg || m == e.msg) && (!same_col || c == e.col) && lines.get(l as usize - 1).is_some_and(|l| l.trim() == text)
            });
            if let Some(k) = pick {
                cands[k].3 = true;
                e.line = cands[k].0;
            }
        }
    }
    for &i in &todo {
        if expected[i].line == 0 {
            expected[i].line = UNPLACED;
        }
    }
}

#[derive(Default, Clone)]
pub struct RuleParity {
    pub both: u32,
    pub missed: u32,
    pub extra: u32,
    /// Of `both`, how many also agree on the column.
    pub same_col: u32,
    /// Of `both`, how many also agree on the message.
    pub same_msg: u32,
    /// Of `both`, how many also agree on the severity (where the report states one).
    pub same_sev: u32,
    pub msg_examples: Vec<String>,
    pub sev_examples: Vec<String>,
    pub missed_examples: Vec<String>,
    pub extra_examples: Vec<String>,
}

impl RuleParity {
    /// Every finding matched, at the same column, with the same message.
    pub fn exact(&self) -> bool {
        self.missed == 0 && self.extra == 0 && self.same_col == self.both && self.same_msg == self.both && self.same_sev == self.both
    }
}

/// A severity as a report writes it: lint's `Fatal`/`Error`/`Warning`/`Information`, detekt's
/// checkstyle `error`/`warning`/`info`. greenlight has no fatal level: lint's `Fatal` is `Error`.
fn report_severity(s: &str) -> Option<Severity> {
    match s.to_ascii_lowercase().as_str() {
        "fatal" | "error" => Some(Severity::Error),
        "warning" => Some(Severity::Warning),
        "information" | "info" | "informational" | "hint" => Some(Severity::Info),
        _ => None,
    }
}

/// Compare a run with what the other tool reported. Only rules greenlight implements and had switched
/// on are compared, unless `all` is set, in which case every rule in the report is listed.
///
/// Findings are matched per (rule, file, line); a finding without a line (a whole file or folder)
/// has line 0, as a report's `<location>` without one is read (`place_by_text` first gives a
/// baseline's findings their lines). On one line, pairs that agree on
/// column and message are taken first, then those that agree on the column, then on the message,
/// then the rest in order; so one wrong message among many findings at one place shows as one.
pub fn compare(run: &Run, expected: &[Expected], active: &dyn Fn(&str) -> bool, all: bool) -> BTreeMap<String, RuleParity> {
    let mut table: BTreeMap<String, RuleParity> = BTreeMap::new();
    // (rule, file, line) -> (expected (col, msg), greenlight's (col, msg))
    type Side<'a> = Vec<(u32, &'a str, Option<Severity>)>;
    let mut at: HashMap<(&str, &str, u32), (Side, Side)> = HashMap::new();
    for e in expected {
        if all || active(&e.rule) {
            at.entry((e.rule.as_str(), e.file.as_str(), e.line)).or_default().0.push((e.col, e.msg.as_str(), report_severity(&e.severity)));
            table.entry(e.rule.clone()).or_default();
        }
    }
    for f in &run.findings {
        let id = run.metas[f.rule as usize].id;
        let file = run.files[f.file as usize].rel.as_str();
        table.entry(id.to_string()).or_default();
        at.entry((id, file, f.line)).or_default().1.push((f.col, f.msg.as_str(), Some(run.severity(f))));
    }
    let mut keys: Vec<&(&str, &str, u32)> = at.keys().collect();
    keys.sort();
    for key in keys {
        let (theirs, ours) = &at[key];
        let (rule, file, line) = *key;
        let entry = table.get_mut(rule).unwrap();
        let mut t_used = vec![false; theirs.len()];
        let mut o_used = vec![false; ours.len()];
        let passes: [&dyn Fn(&(u32, &str, Option<Severity>), &(u32, &str, Option<Severity>)) -> bool; 4] =
            [&|t, o| t.0 == o.0 && t.1 == o.1, &|t, o| t.0 == o.0, &|t, o| t.1 == o.1, &|_, _| true];
        for pass in passes {
            for (oi, o) in ours.iter().enumerate() {
                if o_used[oi] {
                    continue;
                }
                if let Some(ti) = (0..theirs.len()).find(|&ti| !t_used[ti] && pass(&theirs[ti], o)) {
                    t_used[ti] = true;
                    o_used[oi] = true;
                    let t = &theirs[ti];
                    entry.both += 1;
                    if t.0 == o.0 {
                        entry.same_col += 1;
                    }
                    // A report that states no severity agrees with any.
                    if t.2.is_none() || t.2 == o.2 {
                        entry.same_sev += 1;
                    } else if entry.sev_examples.len() < 3 {
                        entry.sev_examples.push(format!("{}:{}:{} theirs {:?}, ours {:?}", file, line, t.0, t.2.unwrap(), o.2.unwrap()));
                    }
                    if t.1 == o.1 {
                        entry.same_msg += 1;
                    } else if entry.msg_examples.len() < 3 {
                        entry.msg_examples.push(format!("{}:{}\n            theirs: {}\n            ours:   {}", file, line, t.1, o.1));
                    }
                }
            }
        }
        for (oi, o) in ours.iter().enumerate() {
            if !o_used[oi] {
                entry.extra += 1;
                if entry.extra_examples.len() < example_limit() {
                    entry.extra_examples.push(format!("{}:{}:{} {}", file, line, o.0, o.1));
                }
            }
        }
        for (ti, t) in theirs.iter().enumerate() {
            if !t_used[ti] {
                entry.missed += 1;
                if entry.missed_examples.len() < example_limit() {
                    let line = if line == UNPLACED { "?".to_string() } else { line.to_string() };
                    entry.missed_examples.push(format!("{}:{}:{} {}", file, line, t.0, t.1));
                }
            }
        }
    }
    table
}

/// How many missed and extra findings `parity --examples` shows per rule: 8, or
/// `GREENLIGHT_EXAMPLES`.
fn example_limit() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("GREENLIGHT_EXAMPLES").ok().and_then(|v| v.parse().ok()).unwrap_or(8))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASELINE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<issues format="6" by="lint 9.6.0" type="baseline" client="gradle" dependencies="true">
    <issue
        id="HardcodedText"
        message="Hardcoded string &quot;Hi&quot;, should use `@string` resource"
        errorLine1="        android:text=&quot;Hi&quot; />"
        errorLine2="        ~~~~~~~~~~~~~~~~~">
        <location
            file="../core/src/main/res/layout/a.xml"/>
    </issue>
    <issue
        id="SdCardPath"
        message="Do not hardcode"
        errorLine1="val p = &quot;/sdcard&quot;"
        errorLine2="        ^">
        <location
            file="src/main/kotlin/A.kt"/>
    </issue>
</issues>
"#;

    fn project(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("greenlight-oracle-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("app")).unwrap();
        crate::paths::canonical(&root).unwrap()
    }

    #[test]
    fn a_baseline_resolves_from_its_own_directory_and_takes_its_columns_from_the_marker() {
        let root = project("own");
        let path = root.join("app/lint-baseline.xml");
        std::fs::write(&path, BASELINE).unwrap();
        let found = read_lint(&path, &root, None).unwrap();
        let got: Vec<(&str, &str, u32, u32, Option<&str>)> = found.iter().map(|e| (e.rule.as_str(), e.file.as_str(), e.line, e.col, e.text.as_deref())).collect();
        assert_eq!(
            got,
            [
                ("HardcodedText", "core/src/main/res/layout/a.xml", 0, 9, Some("        android:text=\"Hi\" />")),
                ("SdCardPath", "app/src/main/kotlin/A.kt", 0, 9, Some("val p = \"/sdcard\"")),
            ]
        );
        // An explicit base wins.
        let found = read_lint(&path, &root, Some("lib")).unwrap();
        assert_eq!(found[1].file, "lib/src/main/kotlin/A.kt");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_report_resolves_from_the_root_and_a_baseline_is_known_by_its_name_too() {
        let root = project("report");
        let report = BASELINE.replace(r#" type="baseline""#, "");
        std::fs::write(root.join("app/lint-results.xml"), &report).unwrap();
        std::fs::write(root.join("app/lint-baseline.xml"), &report).unwrap();
        assert_eq!(read_lint(&root.join("app/lint-results.xml"), &root, None).unwrap()[1].file, "src/main/kotlin/A.kt");
        assert_eq!(read_lint(&root.join("app/lint-baseline.xml"), &root, None).unwrap()[1].file, "app/src/main/kotlin/A.kt");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_location_with_a_line_keeps_its_line_and_column() {
        let root = project("lines");
        let report = BASELINE.replace(r#"file="src/main/kotlin/A.kt"/>"#, r#"file="src/main/kotlin/A.kt" line="4" column="3"/>"#);
        std::fs::write(root.join("app/lint-baseline.xml"), &report).unwrap();
        let e = &read_lint(&root.join("app/lint-baseline.xml"), &root, None).unwrap()[1];
        assert_eq!((e.line, e.col), (4, 3));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn normalise_preserves_leading_slash_for_outside_root_paths() {
        assert_eq!(normalise("/other/repo/Foo.kt", Path::new("/proj"), ""), "/other/repo/Foo.kt");
        assert_eq!(normalise("/proj/src/Foo.kt", Path::new("/proj"), ""), "src/Foo.kt");
        assert_eq!(normalise("/proj2/Foo.kt", Path::new("/proj"), ""), "/proj2/Foo.kt");
        assert_eq!(normalise("/other/a/../b/Foo.kt", Path::new("/proj"), ""), "/other/b/Foo.kt");
        assert_eq!(normalise(r"c:\Proj\src\Foo.kt", Path::new(r"C:\Proj"), ""), "src/Foo.kt");
        assert_eq!(normalise(r"D:\other\Foo.kt", Path::new(r"C:\Proj"), ""), "D:/other/Foo.kt");
        assert_eq!(sarif_uri_path("file:///C:/Users/me/A%20B.kt"), "C:/Users/me/A B.kt");
    }

    #[cfg(unix)]
    #[test]
    fn normalise_strips_root_across_symlink_aliases() {
        let root = project("symlink-alias");
        let file = root.join("app/src/main/kotlin/A.kt");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "class A\n").unwrap();
        let alias = std::env::temp_dir().join(format!("greenlight-oracle-link-{}", std::process::id()));
        let _ = std::fs::remove_file(&alias);
        std::os::unix::fs::symlink(&root, &alias).unwrap();
        let canon_root = crate::paths::canonical(&root).unwrap();
        let via_alias = alias.join("app/src/main/kotlin/A.kt");
        assert_eq!(normalise(via_alias.to_str().unwrap(), &canon_root, ""), "app/src/main/kotlin/A.kt");
        let _ = std::fs::remove_file(&alias);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn read_ktlint_parses_checkstyle_xml_and_sarif_json() {
        let root = project("ktlint-reports");
        let xml_path = root.join("ktlint.xml");
        std::fs::write(
            &xml_path,
            "<checkstyle version=\"8.0\"><file name=\"src/A.kt\"><error line=\"2\" column=\"5\" severity=\"error\" message=\"Unnecessary semicolon\" source=\"standard:no-semi\" /></file></checkstyle>",
        )
        .unwrap();
        let xml = read_ktlint(&xml_path, &root).unwrap();
        assert_eq!(xml.len(), 1);
        assert_eq!(xml[0].rule, "standard:no-semi");
        assert_eq!(xml[0].file, "src/A.kt");
        assert_eq!((xml[0].line, xml[0].col), (2, 5));

        let sarif_path = root.join("ktlint.sarif");
        let root_s = root.to_string_lossy().replace('\\', "/");
        let uri = if root_s.starts_with('/') {
            format!("file://{root_s}/app/src/main/kotlin/B%20File.kt")
        } else {
            format!("file:///{root_s}/app/src/main/kotlin/B%20File.kt")
        };
        let sarif = format!(
            "\u{feff}{{\n  \"version\": \"2.1.0\",\n  \"runs\": [{{\n    \"results\": [\n      {{\n        \"ruleId\": \"custom:no-todo\",\n        \"level\": \"warning\",\n        \"message\": {{ \"text\": \"Avoid \\\"TODO\\\" \\u0021\" }},\n        \"locations\": [{{\n          \"physicalLocation\": {{\n            \"artifactLocation\": {{ \"uri\": \"{uri}\" }},\n            \"region\": {{ \"startLine\": 7, \"startColumn\": 3 }}\n          }}\n        }}]\n      }},\n      {{\n        \"ruleId\": \"standard:final-newline\",\n        \"message\": {{ \"text\": \"Missing newline\" }},\n        \"locations\": [{{\n          \"physicalLocation\": {{\n            \"artifactLocation\": {{ \"uri\": \"file:///outside/Other.kt\" }}\n          }}\n        }}]\n      }}\n    ]\n  }}]\n}}"
        );
        std::fs::write(&sarif_path, sarif).unwrap();
        let parsed = read_ktlint(&sarif_path, &root).unwrap();
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].rule, "custom:no-todo");
        assert_eq!(parsed[0].file, "app/src/main/kotlin/B File.kt");
        assert_eq!(parsed[0].severity, "warning");
        assert_eq!(parsed[0].msg, "Avoid \"TODO\" !");
        assert_eq!((parsed[0].line, parsed[0].col), (7, 3));
        assert_eq!(parsed[1].rule, "standard:final-newline");
        assert_eq!(parsed[1].file, "/outside/Other.kt");
        assert_eq!(parsed[1].severity, "error");
        assert_eq!((parsed[1].line, parsed[1].col), (1, 1));
    }
}
