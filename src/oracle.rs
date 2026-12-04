//! Parity: how lintel's findings compare with what detekt and Android lint themselves reported.
//!
//! lintel's claim is that a rule here reports what the rule of the same id reports there. This is
//! the check of that claim: read the other tool's report, and for every rule count the findings
//! both made, the ones only it made (missed) and the ones only lintel made (extra).

use crate::engine::Run;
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

fn attr<'a>(f: &XmlFile<'a>, e: u32, name: &[u8]) -> &'a str {
    std::str::from_utf8(f.attr_str(e, name).unwrap_or(b"")).unwrap_or("")
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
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
            b"file" => file = normalise(&unescape(attr(&f, e, b"name")), root, ""),
            b"error" => {
                let source = attr(&f, e, b"source");
                out.push(Expected {
                    rule: source.rsplit('.').next().unwrap_or(source).to_string(),
                    file: file.clone(),
                    line: attr(&f, e, b"line").parse().unwrap_or(0),
                    col: attr(&f, e, b"column").parse().unwrap_or(0),
                    msg: unescape(attr(&f, e, b"message")),
                    severity: attr(&f, e, b"severity").to_string(),
                });
            }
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
        let id = attr(&f, e, b"id").to_string();
        // The first location is where the issue is reported; the rest are related places.
        if let Some(loc) = f.children(e).find(|&c| f.name(c) == b"location") {
            out.push(Expected {
                rule: id,
                file: normalise(&unescape(attr(&f, loc, b"file")), root, base),
                line: attr(&f, loc, b"line").parse().unwrap_or(0),
                col: attr(&f, loc, b"column").parse().unwrap_or(0),
                msg: unescape(attr(&f, e, b"message")),
                severity: attr(&f, e, b"severity").to_string(),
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
    pub msg_examples: Vec<String>,
    pub missed_examples: Vec<String>,
    pub extra_examples: Vec<String>,
}

/// Compare a run with what the other tool reported. Only rules lintel implements and had switched
/// on are compared, unless `all` is set, in which case every rule in the report is listed.
pub fn compare(run: &Run, expected: &[Expected], active: &dyn Fn(&str) -> bool, all: bool) -> BTreeMap<String, RuleParity> {
    let mut table: BTreeMap<String, RuleParity> = BTreeMap::new();
    // (rule, file, line) -> columns still unmatched.
    let mut want: HashMap<(&str, &str, u32), Vec<(u32, &str)>> = HashMap::new();
    for e in expected {
        if all || active(&e.rule) {
            want.entry((e.rule.as_str(), e.file.as_str(), e.line)).or_default().push((e.col, e.msg.as_str()));
            table.entry(e.rule.clone()).or_default();
        }
    }
    for f in &run.findings {
        let id = run.metas[f.rule as usize].id;
        let file = run.files[f.file as usize].rel.as_str();
        let entry = table.entry(id.to_string()).or_default();
        match want.get_mut(&(id, file, f.line)) {
            Some(cols) if !cols.is_empty() => {
                // Prefer the expected finding with this column and message, then this column.
                let at = cols
                    .iter()
                    .position(|&(c, m)| c == f.col && m == f.msg)
                    .or_else(|| cols.iter().position(|&(c, _)| c == f.col));
                if at.is_some() {
                    entry.same_col += 1;
                }
                let (_, msg) = cols.swap_remove(at.unwrap_or(0));
                if msg == f.msg {
                    entry.same_msg += 1;
                } else if entry.msg_examples.len() < 3 {
                    entry.msg_examples.push(format!("{}:{}\n            theirs: {}\n            ours:   {}", file, f.line, msg, f.msg));
                }
                entry.both += 1;
            }
            _ => {
                entry.extra += 1;
                if entry.extra_examples.len() < 8 {
                    entry.extra_examples.push(format!("{}:{}:{} {}", file, f.line, f.col, f.msg));
                }
            }
        }
    }
    let mut left: Vec<(&(&str, &str, u32), &Vec<(u32, &str)>)> = want.iter().filter(|(_, v)| !v.is_empty()).collect();
    left.sort();
    for ((rule, file, line), cols) in left {
        let entry = table.entry(rule.to_string()).or_default();
        entry.missed += cols.len() as u32;
        if entry.missed_examples.len() < 8 {
            entry.missed_examples.push(format!("{}:{}:{} {}", file, line, cols[0].0, cols[0].1));
        }
    }
    table
}
