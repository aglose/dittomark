//! Parity: how dittomark's findings compare with what detekt and Android lint themselves reported.
//!
//! dittomark's claim is that a rule here reports what the rule of the same id reports there. This is
//! the check of that claim: read the other tool's report, and for every rule count the findings
//! both made, the ones only it made (missed) and the ones only dittomark made (extra).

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

/// Normalise a path from a report to one relative to the root: strip the root if it is absolute,
/// resolve it against `base` if it is relative, and fold away `..`.
fn normalise(path: &str, root: &Path, base: &str) -> String {
    let root_str = root.to_string_lossy();
    let rel = if let Some(r) = path.strip_prefix(root_str.as_ref()) {
        r.trim_start_matches('/').to_string()
    } else if path.starts_with('/') {
        path.to_string()
    } else if base.is_empty() {
        path.to_string()
    } else {
        format!("{base}/{path}")
    };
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
    parts.join("/")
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
                });
            }
            _ => {}
        }
    }
    Ok(out)
}

/// ktlint's checkstyle report (`--reporter=checkstyle`): `<file name=…><error line column message
/// source="standard:no-semi"/></file>`. The rule is the source as written: ktlint's ids hold a `:`.
pub fn read_ktlint(path: &Path, root: &Path) -> Result<Vec<Expected>, String> {
    let src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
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
            }),
            _ => {}
        }
    }
    Ok(out)
}

/// A lint XML report or baseline: `<issue id=…><location file line column/></issue>`. Paths in a
/// baseline are relative to the module that owns it (`base`).
pub fn read_lint(path: &Path, root: &Path, base: &str) -> Result<Vec<Expected>, String> {
    let src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut doc = XmlDoc::default();
    doc.parse(&src);
    let f = XmlFile { path: "", src: &src, doc: &doc, kind: crate::rules::XmlKind::Other };
    let mut out = Vec::new();
    for e in 0..doc.elems.len() as u32 {
        if f.name(e) != b"issue" {
            continue;
        }
        let id = attr(&f, e, b"id");
        // The first location is where the issue is reported; the rest are related places.
        if let Some(loc) = f.children(e).find(|&c| f.name(c) == b"location") {
            out.push(Expected {
                rule: id,
                file: normalise(&attr(&f, loc, b"file"), root, base),
                line: attr(&f, loc, b"line").parse().unwrap_or(0),
                col: attr(&f, loc, b"column").parse().unwrap_or(0),
                msg: attr(&f, e, b"message"),
                severity: attr(&f, e, b"severity"),
            });
        }
    }
    Ok(out)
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
/// checkstyle `error`/`warning`/`info`. dittomark has no fatal level: lint's `Fatal` is `Error`.
fn report_severity(s: &str) -> Option<Severity> {
    match s.to_ascii_lowercase().as_str() {
        "fatal" | "error" => Some(Severity::Error),
        "warning" => Some(Severity::Warning),
        "information" | "info" | "informational" => Some(Severity::Info),
        _ => None,
    }
}

/// Compare a run with what the other tool reported. Only rules dittomark implements and had switched
/// on are compared, unless `all` is set, in which case every rule in the report is listed.
///
/// Findings are matched per (rule, file, line); a finding without a line (a whole file or folder)
/// has line 0, as a report's `<location>` without one is read. On one line, pairs that agree on
/// column and message are taken first, then those that agree on the column, then on the message,
/// then the rest in order; so one wrong message among many findings at one place shows as one.
pub fn compare(run: &Run, expected: &[Expected], active: &dyn Fn(&str) -> bool, all: bool) -> BTreeMap<String, RuleParity> {
    let mut table: BTreeMap<String, RuleParity> = BTreeMap::new();
    // (rule, file, line) -> (expected (col, msg), dittomark's (col, msg))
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
                    entry.missed_examples.push(format!("{}:{}:{} {}", file, line, t.0, t.1));
                }
            }
        }
    }
    table
}

/// How many missed and extra findings `parity --examples` shows per rule: 8, or
/// `DITTOMARK_EXAMPLES`.
fn example_limit() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *N.get_or_init(|| std::env::var("DITTOMARK_EXAMPLES").ok().and_then(|v| v.parse().ok()).unwrap_or(8))
}
