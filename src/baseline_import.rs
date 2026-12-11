//! `greenlight baseline --import`: the baselines detekt, Android lint and ktlint already keep, read
//! and matched to greenlight's findings the way each tool matches its own.
//!
//! - **detekt** (`detekt-baseline.xml`, `<SmellBaseline>`): an entry is `<rule id>:<file name>:<signature>`.
//!   A finding is in the baseline when its own such string is one of the entries (`DefaultBaseline.contains`,
//!   `BaselineResultMapping.filterByBaseline`; the id is `Issue.baselineId`). The file is its *name*,
//!   not its path, and the signature is the entity's (`crate::signature`), so identical findings
//!   share an entry, and a module's baseline holds for every file of that name in the module.
//! - **lint** (`lint-baseline.xml`, `<issues>`): an entry is an issue id, a message and a path. The
//!   line and the line's text are not read (`LintBaseline.readBaselineFile`: "not used for baseline
//!   entry matching"). A reported incident takes the first entry with its id, its exact message and
//!   a path it ends with (`isSamePathSuffix`), and that entry, with the entries of the same issue's
//!   other locations, is used up (`findAndMark`): N entries hold N incidents, wherever they are.
//!   Where several incidents could take an entry, the one on a line that reads like `errorLine1`
//!   takes it, so the findings kept are the ones the baseline was made of.
//! - **ktlint** (`ktlint-baseline.xml`, `<baseline>`): an entry is a file, a line, a column and a rule
//!   (`BaselineKt.isSameAs`: column, line, rule id with `standard:` where it is missing; the message
//!   is not compared). Nothing is used up.
//!
//! An entry whose rule greenlight does not run (not ported, or off in this configuration) is kept
//! as it is in a `#pending` section at the end of the baseline file, and applied the same way when
//! `greenlight check` meets findings of that rule. Entries of a rule that runs and found nothing the
//! entry holds are reported: fixed code, or something greenlight misses.

use crate::baseline::Baseline;
use crate::engine::Run;
use crate::oracle::decode_refs;
use crate::rules::Origin;
use crate::xml::{XmlDoc, XmlFile};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// One entry of another tool's baseline, with where it was found.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Foreign {
    /// `<ID>rule:File.kt:signature</ID>`. `scope` is the module (a directory relative to the
    /// root) the baseline belongs to; detekt looked only at its files.
    Detekt { scope: String, rule: String, file: String, sig: String },
    /// An `<issue>`'s id, message, `errorLine1` and the path of its first location, as written.
    Lint { scope: String, id: String, path: String, message: String, text: String },
    /// An `<error>` of a `<file name>`.
    Ktlint { scope: String, rule: String, path: String, line: u32, col: u32 },
}

impl Foreign {
    pub fn origin(&self) -> Origin {
        match self {
            Foreign::Detekt { .. } => Origin::Detekt,
            Foreign::Lint { .. } => Origin::Lint,
            Foreign::Ktlint { .. } => Origin::Ktlint,
        }
    }

    pub fn rule(&self) -> &str {
        match self {
            Foreign::Detekt { rule, .. } | Foreign::Ktlint { rule, .. } => rule,
            Foreign::Lint { id, .. } => id,
        }
    }

    /// Whether the file this entry is about is surely one `pick` picks (a path relative to the
    /// root). A detekt entry names only the file's name, and a lint entry may match by the end of
    /// its path: those are never sure.
    pub fn names_file(&self, root: &Path, pick: &dyn Fn(&str) -> bool) -> bool {
        match self {
            Foreign::Detekt { .. } => false,
            Foreign::Lint { scope, path, .. } => pick(&join(scope, path)),
            Foreign::Ktlint { scope, path, .. } => {
                let abs = path.strip_prefix(&format!("{}/", root.to_string_lossy())).unwrap_or(path);
                let (a, b) = (join(scope, abs), join("", abs));
                pick(&a) && pick(&b)
            }
        }
    }

    fn tool(&self) -> &'static str {
        match self {
            Foreign::Detekt { .. } => "detekt",
            Foreign::Lint { .. } => "lint",
            Foreign::Ktlint { .. } => "ktlint",
        }
    }

    /// How an entry reads in a report.
    pub fn describe(&self) -> String {
        match self {
            Foreign::Detekt { rule, file, sig, .. } => format!("{rule}:{file}:{sig}"),
            Foreign::Lint { id, path, message, .. } => format!("{id} {path}: {}", message.lines().next().unwrap_or("")),
            Foreign::Ktlint { rule, path, line, col, .. } => format!("{rule} {path}:{line}:{col}"),
        }
    }

    /// The line of the baseline file's `#pending` section: tab-separated, `\` `\t` `\n` `\r` escaped.
    pub fn encode(&self) -> String {
        let fields: Vec<String> = match self {
            Foreign::Detekt { scope, rule, file, sig } => vec![scope.clone(), rule.clone(), file.clone(), sig.clone()],
            Foreign::Lint { scope, id, path, message, text } => vec![scope.clone(), id.clone(), path.clone(), message.clone(), text.clone()],
            Foreign::Ktlint { scope, rule, path, line, col } => vec![scope.clone(), rule.clone(), path.clone(), line.to_string(), col.to_string()],
        };
        let mut out = format!("#pending\t{}", self.tool());
        for f in fields {
            out.push('\t');
            for c in f.chars() {
                match c {
                    '\\' => out.push_str("\\\\"),
                    '\t' => out.push_str("\\t"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    c => out.push(c),
                }
            }
        }
        out
    }

    pub fn decode(line: &str) -> Option<Foreign> {
        let rest = line.strip_prefix("#pending\t")?;
        let mut parts = rest.split('\t');
        let tool = parts.next()?;
        let f: Vec<String> = parts.map(unescape).collect();
        Some(match (tool, f.len()) {
            ("detekt", 4) => Foreign::Detekt { scope: f[0].clone(), rule: f[1].clone(), file: f[2].clone(), sig: f[3].clone() },
            ("lint", 5) => Foreign::Lint { scope: f[0].clone(), id: f[1].clone(), path: f[2].clone(), message: f[3].clone(), text: f[4].clone() },
            ("ktlint", 5) => Foreign::Ktlint { scope: f[0].clone(), rule: f[1].clone(), path: f[2].clone(), line: f[3].parse().ok()?, col: f[4].parse().ok()? },
            _ => return None,
        })
    }
}

fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(c) => out.push(c),
            None => out.push('\\'),
        }
    }
    out
}

// --- reading --------------------------------------------------------------------------------

/// The module a baseline file belongs to: the nearest directory from its own up to the root that
/// holds a Gradle build script, else its own. Relative to the root, `/`-separated, `""` for the root.
pub fn module_scope(file: &Path, root: &Path) -> String {
    let rel_of = |d: &Path| d.strip_prefix(root).ok().map(|r| r.to_string_lossy().replace('\\', "/"));
    let abs = crate::paths::canonical(file).unwrap_or_else(|_| file.to_path_buf());
    let Some(own) = abs.parent() else { return String::new() };
    let mut dir = Some(own);
    while let Some(d) = dir {
        if rel_of(d).is_none() {
            break;
        }
        if d.join("build.gradle").is_file() || d.join("build.gradle.kts").is_file() {
            return rel_of(d).unwrap_or_default();
        }
        dir = d.parent();
    }
    rel_of(own).unwrap_or_default()
}

/// Read a baseline of any of the three tools, told apart by what the file holds: `<SmellBaseline>`
/// is detekt's, `<issues>` lint's, `<baseline>` ktlint's. `Ok(None)` for another file.
pub fn read(path: &Path, root: &Path) -> Result<Option<Vec<Foreign>>, String> {
    let mut src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    crate::xml::decode_xml(&mut src, &mut Vec::new());
    let mut doc = XmlDoc::default();
    doc.parse(&src);
    let f = XmlFile { path: "", src: &src, doc: &doc, kind: crate::rules::XmlKind::Other };
    let Some(top) = f.root() else { return Ok(None) };
    let scope = module_scope(path, root);
    let attr = |e: u32, name: &[u8]| f.attr_str(e, name).map(decode_refs).unwrap_or_default();
    let mut out = Vec::new();
    match f.name(top) {
        b"SmellBaseline" => {
            for list in f.children(top) {
                if !matches!(f.name(list), b"CurrentIssues" | b"ManuallySuppressedIssues") {
                    continue;
                }
                for id in f.children(list).filter(|&c| f.name(c) == b"ID") {
                    let text = String::from_utf8_lossy(&f.text_content(id)).into_owned();
                    // detekt 2.x: `rule:File.kt:signature`; detekt 1.x: `rule:File.kt$signature`.
                    let (rule, rest) = text.split_once(':').unwrap_or((text.as_str(), ""));
                    let (file, sig) = match rest.find(':') {
                        Some(colon) if rest.find('$').map_or(true, |dollar| colon < dollar) => {
                            (&rest[..colon], &rest[colon + 1..])
                        }
                        _ => match rest.split_once('$') {
                            Some((fpart, spart)) if fpart.ends_with(".kt") || fpart.ends_with(".kts") => (fpart, spart),
                            _ => match rest.split_once(':') {
                                Some((fpart, spart)) => (fpart, spart),
                                None => (rest, ""),
                            },
                        },
                    };
                    out.push(Foreign::Detekt { scope: scope.clone(), rule: rule.to_string(), file: file.to_string(), sig: sig.to_string() });
                }
            }
        }
        b"issues" => {
            let mut seen: HashSet<(String, String, u32, u32, String)> = HashSet::new();
            for e in f.children(top).filter(|&c| f.name(c) == b"issue") {
                let message = attr(e, b"message");
                // lint skips an entry with no message or no path.
                let Some(loc) = f.children(e).find(|&c| f.name(c) == b"location") else { continue };
                let path = attr(loc, b"file");
                if message.trim().is_empty() || path.is_empty() {
                    continue;
                }
                let id = attr(e, b"id");
                let line: u32 = attr(loc, b"line").parse().unwrap_or(0);
                let col: u32 = attr(loc, b"column").parse().unwrap_or(0);
                if line > 0 && !seen.insert((id.clone(), fold(&path), line, col, norm_lint_message(&message))) {
                    continue;
                }
                out.push(Foreign::Lint { scope: scope.clone(), id, path, message, text: attr(e, b"errorLine1") });
            }
        }
        b"baseline" => {
            for file in f.children(top).filter(|&c| f.name(c) == b"file") {
                let name = attr(file, b"name");
                for e in f.children(file).filter(|&c| f.name(c) == b"error") {
                    let rule = attr(e, b"source");
                    out.push(Foreign::Ktlint {
                        scope: scope.clone(),
                        rule: prefix_standard(&rule),
                        path: name.clone(),
                        line: attr(e, b"line").parse().unwrap_or(0),
                        col: attr(e, b"column").parse().unwrap_or(0),
                    });
                }
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(out))
}

/// `RuleId.prefixWithStandardRuleSetIdWhenMissing`.
fn prefix_standard(rule: &str) -> String {
    if rule.contains(':') {
        rule.to_string()
    } else {
        format!("standard:{rule}")
    }
}

/// The files the patterns name: a pattern is a path, or a glob over paths relative to the root
/// (`**/detekt-baseline.xml`; `*` within a name, `**` across directories, `{a,b}`).
pub fn expand(patterns: &[String], root: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    let mut walked: Option<Vec<String>> = None;
    for p in patterns {
        let wild = p.contains(['*', '?', '{']);
        if !wild {
            for cand in [PathBuf::from(p), root.join(p)] {
                if cand.is_file() {
                    out.push(cand);
                    break;
                }
            }
            continue;
        }
        let pat = p.strip_prefix(&format!("{}/", root.to_string_lossy())).unwrap_or(p);
        let all = walked.get_or_insert_with(|| {
            let mut v = Vec::new();
            walk(root, "", &mut v);
            v
        });
        for rel in all.iter().filter(|r| crate::glob::glob_match(pat.as_bytes(), r.as_bytes())) {
            if !pat.contains("build") && rel.split('/').any(|s| s == "build") {
                continue;
            }
            out.push(root.join(rel));
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Whether any file the patterns name is a ktlint baseline: then ktlint's rules run too, as the
/// entries need them to match.
pub fn has_ktlint_baseline(patterns: &[String], root: &Path) -> bool {
    expand(patterns, root).iter().any(|p| {
        let mut head = vec![0u8; 512];
        let n = std::fs::File::open(p).and_then(|mut f| std::io::Read::read(&mut f, &mut head)).unwrap_or(0);
        String::from_utf8_lossy(&head[..n]).contains("<baseline")
    })
}

fn walk(dir: &Path, rel: &str, out: &mut Vec<String>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut entries: Vec<_> = rd.flatten().collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = e.file_name().to_string_lossy().into_owned();
        let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        let Ok(ty) = e.file_type() else { continue };
        if ty.is_dir() {
            if !matches!(name.as_str(), ".git" | ".gradle" | "node_modules" | ".idea") {
                walk(&e.path(), &path, out);
            }
        } else if name.ends_with(".xml") {
            out.push(path);
        }
    }
}

// --- matching -------------------------------------------------------------------------------

/// What matching did to one entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// Findings the entry holds.
    pub hits: usize,
    /// The entry's rule does not run: nothing to match it against.
    pub inactive: bool,
}

/// `.`/`..` folded away, `/`-separated.
fn fold(path: &str) -> String {
    let path = path.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for p in path.split('/') {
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

fn join(scope: &str, rel: &str) -> String {
    if scope.is_empty() || rel.starts_with('/') {
        fold(rel)
    } else {
        fold(&format!("{scope}/{rel}"))
    }
}

fn within(scope: &str, file: &str) -> bool {
    scope.is_empty() || (file.len() > scope.len() && file.starts_with(scope) && file.as_bytes()[scope.len()] == b'/')
}

/// The anchor of a line's text, as the engine computes it (FNV-1a over its bytes without white space).
fn anchor_of(text: &str) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &b in text.as_bytes() {
        if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
            continue;
        }
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

/// Normalize a lint message for `sameMessage` baseline matching: strip quotes/backticks,
/// collapse runs of ASCII whitespace, and trim trailing spaces/periods.
pub(crate) fn norm_lint_message(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len());
    let mut prev_space = true;
    for c in msg.chars() {
        if matches!(c, '`' | '\'' | '"' | '\u{2018}' | '\u{2019}' | '\u{201C}' | '\u{201D}') {
            continue;
        }
        if matches!(c, ' ' | '\t' | '\r' | '\n') {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        prev_space = false;
        out.push(c);
    }
    while out.ends_with([' ', '.']) {
        out.pop();
    }
    out
}

/// Match entries to the findings `avail` allows, each tool's way. Returns each entry's outcome
/// and which findings are held.
pub fn apply(entries: &[Foreign], run: &Run, root: &Path, active: &dyn Fn(Origin, &str) -> bool, avail: &[bool]) -> (Vec<Outcome>, Vec<bool>) {
    let mut has_imported: HashSet<(Origin, &str)> = HashSet::new();
    for i in 0..run.findings.len() {
        if avail[i] {
            let m = run.metas[run.findings[i].rule as usize];
            if m.set == "imported" {
                has_imported.insert((m.origin, m.id));
            }
        }
    }
    let native_active: Vec<bool> = entries.iter().map(|e| active(e.origin(), e.rule())).collect();
    let mut out: Vec<Outcome> = entries
        .iter()
        .enumerate()
        .map(|(k, e)| Outcome { hits: 0, inactive: !(native_active[k] || has_imported.contains(&(e.origin(), e.rule()))) })
        .collect();
    let mut covered = vec![false; run.findings.len()];
    let origin = |i: usize| run.metas[run.findings[i].rule as usize].origin;
    let rule_of = |i: usize| run.metas[run.findings[i].rule as usize].id;
    let file_of = |i: usize| run.files[run.findings[i].file as usize].rel.as_str();

    // detekt: by rule id, file name and signature.
    let mut by_key: HashMap<(&str, &str, &str), Vec<usize>> = HashMap::new();
    let mut names: HashSet<(&str, &str)> = HashSet::new();
    for (k, e) in entries.iter().enumerate() {
        if let Foreign::Detekt { rule, file, sig, .. } = e {
            if !out[k].inactive {
                by_key.entry((rule, file, sig)).or_default().push(k);
                names.insert((rule, file));
            }
        }
    }
    if !by_key.is_empty() {
        let wanted = |i: usize, f: &crate::engine::Finding| {
            let m = run.metas[f.rule as usize];
            avail[i] && m.origin == Origin::Detekt && names.contains(&(m.id, run.files[f.file as usize].rel.rsplit('/').next().unwrap_or("")))
        };
        let sigs = crate::signature::all_of_findings(run, root, &wanted);
        for (i, (sig, legacy)) in &sigs {
            if !avail[*i] || origin(*i) != Origin::Detekt {
                continue;
            }
            let file = file_of(*i);
            let name = file.rsplit('/').next().unwrap_or("");
            let rule = rule_of(*i);
            let mut matched = false;
            if let Some(ks) = by_key.get(&(rule, name, sig.as_str())) {
                for &k in ks {
                    let Foreign::Detekt { scope, .. } = &entries[k] else { continue };
                    if within(scope, file) {
                        out[k].hits += 1;
                        covered[*i] = true;
                        matched = true;
                    }
                }
            }
            // A ktlint wrapper finding is named by another entity in detekt 2.0.0-alpha.5/alpha.6
            // (`Finding::alt`): both names are tried, since either release may have written the
            // baseline and the newer name may be another finding's older one.
            if !matched || run.findings[*i].alt != crate::rules::NO_SIG {
                if let Some(lsig) = legacy.as_deref() {
                    if let Some(ks) = by_key.get(&(rule, name, lsig)) {
                        for &k in ks {
                            let Foreign::Detekt { scope, .. } = &entries[k] else { continue };
                            if within(scope, file) {
                                out[k].hits += 1;
                                covered[*i] = true;
                            }
                        }
                    }
                }
            }
        }
    }

    // lint: by id, message (exact before quote/whitespace-normalized) and path; an entry holds one incident.
    let mut exact_pool: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
    let mut norm_pool: HashMap<(&str, String), Vec<usize>> = HashMap::new();
    for i in 0..run.findings.len() {
        if avail[i] && origin(i) == Origin::Lint {
            let rule = rule_of(i);
            let msg = run.findings[i].msg.as_str();
            exact_pool.entry((rule, msg)).or_default().push(i);
            norm_pool.entry((rule, norm_lint_message(msg))).or_default().push(i);
        }
    }
    for (k, e) in entries.iter().enumerate() {
        let Foreign::Lint { scope, id, path, message, text } = e else { continue };
        if out[k].inactive {
            continue;
        }
        let exact = exact_pool.get(&(id.as_str(), message.as_str()));
        let norm_key = (id.as_str(), norm_lint_message(message));
        let norm = norm_pool.get(&norm_key);
        if exact.is_none() && norm.is_none() {
            continue;
        }
        let resolved = join(scope, path);
        let stripped = path.trim_start_matches(['.', '/', '\\']).replace('\\', "/");
        let anchor = anchor_of(text);
        // (message exact before normalized, path exact before suffix, line text alike before not), then source order.
        let pick = |msg_tier: u8, i: usize| {
            let file = file_of(i);
            let tier = if file == resolved {
                0u8
            } else if within(scope, file) && !stripped.is_empty() && file.ends_with(&stripped) {
                1u8
            } else {
                return None;
            };
            let same_text = run.findings[i].line > 0 && run.findings[i].anchor == anchor && !text.is_empty();
            Some(((msg_tier, tier, !same_text as u8), i))
        };
        let best = exact
            .into_iter()
            .flatten()
            .copied()
            .filter(|&i| !covered[i])
            .filter_map(|i| pick(0, i))
            .chain(norm.into_iter().flatten().copied().filter(|&i| !covered[i]).filter_map(|i| pick(1, i)))
            .min();
        if let Some((_, i)) = best {
            covered[i] = true;
            out[k].hits = 1;
        }
    }

    // ktlint: by file, line, column and rule.
    let files: HashSet<&str> = run.files.iter().map(|f| f.rel.as_str()).collect();
    let mut at: HashMap<(String, &str, u32, u32), Vec<usize>> = HashMap::new();
    for (k, e) in entries.iter().enumerate() {
        let Foreign::Ktlint { scope, rule, path, line, col } = e else { continue };
        if out[k].inactive {
            continue;
        }
        let abs = path.strip_prefix(&format!("{}/", root.to_string_lossy())).unwrap_or(path);
        let mut file = join(scope, abs);
        for base in [scope.as_str(), ""] {
            let c = join(base, abs);
            if files.contains(c.as_str()) {
                file = c;
                break;
            }
        }
        at.entry((file, rule.as_str(), *line, *col)).or_default().push(k);
    }
    if !at.is_empty() {
        for i in 0..run.findings.len() {
            if !avail[i] || origin(i) != Origin::Ktlint {
                continue;
            }
            let f = &run.findings[i];
            if let Some(ks) = at.get(&(file_of(i).to_string(), rule_of(i), f.line, f.col)) {
                for &k in ks {
                    out[k].hits += 1;
                }
                covered[i] = true;
            }
        }
    }
    // Unmatched entries for rules only seen via `[import]` stay pending, never stale/gone.
    for (k, o) in out.iter_mut().enumerate() {
        if !native_active[k] && o.hits == 0 {
            o.inactive = true;
        }
    }
    (out, covered)
}

// --- the command ----------------------------------------------------------------------------

pub struct Report {
    pub text: String,
    pub read: usize,
    pub matched: usize,
    pub pending: usize,
    pub unmatched: usize,
    pub held: usize,
}

/// Read the baselines the patterns name, match their entries to the run's findings and add the
/// held findings (as greenlight's fingerprints) and the entries of rules that do not run (as they
/// are) to the baseline at `out`, which keeps what it already holds.
pub fn import(run: &Run, root: &Path, patterns: &[String], out: &Path, active: &dyn Fn(Origin, &str) -> bool) -> Result<Report, String> {
    let files = expand(patterns, root);
    if files.is_empty() {
        return Err(format!("--import: no file matches {}", patterns.join(", ")));
    }
    let mut entries: Vec<Foreign> = Vec::new();
    let mut sources: Vec<String> = Vec::new();
    let mut text = String::new();
    let mut ranges: Vec<(String, usize, usize)> = Vec::new();
    let mut skipped = Vec::new();
    // Multiset union of Foreign::Lint entries per module scope across multiple variant baseline files.
    let mut lint_scope_max: HashMap<(String, String, String, String, u32), usize> = HashMap::new();
    for p in &files {
        let label = p.strip_prefix(root).unwrap_or(p).to_string_lossy().into_owned();
        match read(p, root)? {
            Some(es) => {
                let start = entries.len();
                let mut file_seen: HashMap<(String, String, String, String, u32), usize> = HashMap::new();
                for e in es {
                    if let Foreign::Lint { scope, id, path, message, text } = &e {
                        let key = (scope.clone(), id.clone(), join(scope, path), norm_lint_message(message), anchor_of(text));
                        let n = file_seen.entry(key.clone()).or_insert(0);
                        *n += 1;
                        let prev = lint_scope_max.get(&key).copied().unwrap_or(0);
                        if *n <= prev {
                            continue;
                        }
                    }
                    sources.push(label.clone());
                    entries.push(e);
                }
                for (key, n) in file_seen {
                    let max = lint_scope_max.entry(key).or_insert(0);
                    *max = (*max).max(n);
                }
                ranges.push((label, start, entries.len() - start));
            }
            None => skipped.push(label),
        }
    }
    if ranges.is_empty() {
        return Err(format!("--import: none of the {} file(s) is a detekt, lint or ktlint baseline: {}", skipped.len(), skipped.join(", ")));
    }
    let all = vec![true; run.findings.len()];
    let (outcomes, covered) = apply(&entries, run, root, active, &all);
    let held_findings: Vec<usize> = (0..covered.len()).filter(|&i| covered[i]).collect();
    let pending: Vec<&Foreign> = entries.iter().zip(&outcomes).filter(|(_, o)| o.inactive).map(|(e, _)| e).collect();
    let mut baseline = if out.exists() { Baseline::load(out)? } else { Baseline::default() };
    baseline.add_findings(run, &held_findings);
    for e in &pending {
        baseline.add_pending((*e).clone());
    }
    baseline.save(out).map_err(|e| format!("{}: {e}", out.display()))?;

    let matched = outcomes.iter().filter(|o| !o.inactive && o.hits > 0).count();
    let unmatched = outcomes.iter().filter(|o| !o.inactive && o.hits == 0).count();
    let _ = writeln!(text, "greenlight baseline --import: {} baseline file(s), {} entries read", ranges.len(), entries.len());
    for (label, start, n) in &ranges {
        let os = &outcomes[*start..start + n];
        let tool = if *n == 0 { "" } else { entries[*start].tool() };
        let _ = writeln!(
            text,
            "  {label} ({tool}): {n} entries, {} matched, {} kept for rules that do not run, {} matched nothing",
            os.iter().filter(|o| !o.inactive && o.hits > 0).count(),
            os.iter().filter(|o| o.inactive).count(),
            os.iter().filter(|o| !o.inactive && o.hits == 0).count()
        );
    }
    for s in &skipped {
        let _ = writeln!(text, "  {s}: not a detekt, lint or ktlint baseline, skipped");
    }
    let _ = writeln!(
        text,
        "entries read {}, matched {} (holding {} findings), kept for rules that do not run {}, matched nothing {}",
        entries.len(),
        matched,
        held_findings.len(),
        pending.len(),
        unmatched
    );
    if !pending.is_empty() {
        let mut by_rule: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for e in &pending {
            *by_rule.entry((e.tool(), e.rule())).or_default() += 1;
        }
        let _ = writeln!(text, "Kept for rules that do not run (they hold once the rule is ported and on):");
        for ((tool, rule), n) in &by_rule {
            let _ = writeln!(text, "  {tool} {rule}: {n}");
        }
    }
    if unmatched > 0 {
        let missed: Vec<&Foreign> = entries.iter().zip(&outcomes).filter(|(_, o)| !o.inactive && o.hits == 0).map(|(e, _)| e).collect();
        let mut by_rule: BTreeMap<(&str, &str), (usize, usize)> = BTreeMap::new();
        for (e, o) in entries.iter().zip(&outcomes) {
            if !o.inactive {
                let c = by_rule.entry((e.tool(), e.rule())).or_default();
                c.1 += 1;
                c.0 += (o.hits == 0) as usize;
            }
        }
        let _ = writeln!(text, "Matched nothing, by rule (of the rule's entries):");
        for ((tool, rule), (none, all)) in by_rule.iter().filter(|(_, (none, _))| *none > 0) {
            let _ = writeln!(text, "  {tool} {rule}: {none} of {all}");
        }
        let _ = writeln!(text, "Matched nothing (fixed code, or something greenlight does not report):");
        let hints = Hints::new(run, root, &missed);
        for (k, o) in outcomes.iter().enumerate() {
            if !o.inactive && o.hits == 0 {
                let _ = writeln!(text, "  {}: {}{}", sources[k], entries[k].describe(), hints.of(&entries[k], run));
            }
        }
    }
    let _ = writeln!(text, "wrote {} fingerprints and {} entries kept to {}", baseline.count, baseline.pending.len(), out.display());
    Ok(Report { text, read: entries.len(), matched, pending: pending.len(), unmatched, held: held_findings.len() })
}

/// Why an entry may have found nothing, for the report: what greenlight does report of the same rule
/// in a file of the same name (for detekt, the signatures it would have given).
struct Hints {
    by_rule_file: HashMap<(String, String), Vec<usize>>,
    sigs: HashMap<usize, String>,
}

impl Hints {
    fn new(run: &Run, root: &Path, unmatched: &[&Foreign]) -> Hints {
        let name_of = |f: &crate::engine::Finding| run.files[f.file as usize].rel.rsplit('/').next().unwrap_or("").to_string();
        let mut by_rule_file: HashMap<(String, String), Vec<usize>> = HashMap::new();
        for (i, f) in run.findings.iter().enumerate() {
            by_rule_file.entry((run.metas[f.rule as usize].id.to_string(), name_of(f))).or_default().push(i);
        }
        let want: HashSet<(&str, &str)> = unmatched.iter().filter_map(|e| if let Foreign::Detekt { rule, file, .. } = e { Some((rule.as_str(), file.as_str())) } else { None }).collect();
        let sigs = crate::signature::of_findings(run, root, &|_, f| {
            let m = run.metas[f.rule as usize];
            m.origin == Origin::Detekt && want.contains(&(m.id, run.files[f.file as usize].rel.rsplit('/').next().unwrap_or("")))
        });
        Hints { by_rule_file, sigs }
    }

    fn of(&self, e: &Foreign, run: &Run) -> String {
        let clip = |s: String| if s.chars().count() > 80 { format!("{}...", s.chars().take(77).collect::<String>()) } else { s };
        let (rule, name) = match e {
            Foreign::Detekt { rule, file, .. } => (rule.clone(), file.clone()),
            Foreign::Lint { id, path, .. } => (id.clone(), path.rsplit('/').next().unwrap_or("").to_string()),
            Foreign::Ktlint { rule, path, .. } => (rule.clone(), path.rsplit('/').next().unwrap_or("").to_string()),
        };
        let Some(v) = self.by_rule_file.get(&(rule, name)) else { return "  [greenlight has no finding of this rule in a file of this name]".to_string() };
        let mut shown: Vec<String> = v
            .iter()
            .take(3)
            .map(|&i| match (e, self.sigs.get(&i)) {
                (Foreign::Detekt { .. }, Some(sig)) => clip(format!("{sig:?}")),
                _ => format!("{}:{}", run.findings[i].line, run.findings[i].col),
            })
            .collect();
        if v.len() > 3 {
            shown.push("...".into());
        }
        format!("  [greenlight reports in a file of this name: {}]", shown.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pending_line_round_trips() {
        let e = Foreign::Lint { scope: "app".into(), id: "X".into(), path: "../a\tb.kt".into(), message: "two\nlines \\ end".into(), text: String::new() };
        assert_eq!(Foreign::decode(&e.encode()), Some(e));
        let e = Foreign::Ktlint { scope: String::new(), rule: "standard:no-semi".into(), path: "a.kt".into(), line: 3, col: 9 };
        assert_eq!(Foreign::decode(&e.encode()), Some(e));
        let e = Foreign::Detekt { scope: "m".into(), rule: "R".into(), file: "A.kt".into(), sig: "A$fun f: Int".into() };
        assert_eq!(Foreign::decode(&e.encode()), Some(e));
    }

    fn meta(id: &'static str, origin: Origin) -> &'static crate::rules::RuleMeta {
        Box::leak(Box::new(crate::rules::RuleMeta {
            id,
            origin,
            set: "test",
            default_active: true,
            severity: crate::rules::Severity::Warning,
            default_excludes: &[],
            aliases: &[],
        }))
    }

    /// A run of the given files with findings `(rule, file, line, col, message, line text)`.
    fn run_of(metas: Vec<&'static crate::rules::RuleMeta>, files: &[&str], found: &[(u16, u32, u32, u32, &str, &str)]) -> Run {
        use crate::engine::{FileKind, Finding, SourceFile};
        Run {
            files: files.iter().map(|f| SourceFile { rel: f.to_string(), kind: FileKind::Kotlin }).collect(),
            findings: found
                .iter()
                .map(|&(rule, file, line, col, msg, text)| Finding {
                    rule,
                    file,
                    line,
                    col,
                    msg: msg.to_string(),
                    anchor: anchor_of(text),
                    severity: None,
                    node: u32::MAX,
                    sig: crate::rules::NO_SIG,
                    alt: crate::rules::NO_SIG,
                })
                .collect(),
            stats: Default::default(),
            severities: vec![crate::rules::Severity::Warning; metas.len()],
            metas,
        }
    }

    fn lint(scope: &str, path: &str, message: &str, text: &str) -> Foreign {
        Foreign::Lint { scope: scope.into(), id: "Rule".into(), path: path.into(), message: message.into(), text: text.into() }
    }

    #[test]
    fn a_lint_entry_holds_one_finding_wherever_it_is_and_prefers_the_line_that_reads_alike() {
        let run = run_of(
            vec![meta("Rule", Origin::Lint)],
            &["app/src/A.kt", "lib/src/A.kt"],
            &[(0, 0, 3, 1, "m", "first"), (0, 0, 40, 1, "m", "second"), (0, 0, 50, 1, "other", "second"), (0, 1, 3, 1, "m", "first")],
        );
        let active = |_: Origin, _: &str| true;
        let all = vec![true; 4];
        let root = Path::new(".");
        // One entry, naming the second line's text: the finding on it is held, not the first.
        let (o, covered) = apply(&[lint("app", "src/A.kt", "m", "  second ")], &run, root, &active, &all);
        assert_eq!((o[0].hits, covered.clone()), (1, vec![false, true, false, false]));
        // Two entries hold both, a third holds nothing: they are used up. The message is exact.
        let es = [lint("app", "src/A.kt", "m", ""), lint("app", "src/A.kt", "m", ""), lint("app", "src/A.kt", "m", "")];
        let (o, covered) = apply(&es, &run, root, &active, &all);
        assert_eq!((o.iter().map(|o| o.hits).collect::<Vec<_>>(), covered), (vec![1, 1, 0], vec![true, true, false, false]));
        // The module's baseline does not hold another module's file, and `../` reaches a sibling.
        let (_, covered) = apply(&[lint("app", "src/A.kt", "other", ""), lint("app", "../lib/src/A.kt", "m", "")], &run, root, &active, &all);
        assert_eq!(covered, vec![false, false, true, true]);
    }

    #[test]
    fn a_ktlint_entry_holds_every_finding_at_its_place_and_a_rule_without_a_set_is_standard() {
        let run = run_of(vec![meta("standard:no-semi", Origin::Ktlint)], &["a.kt"], &[(0, 0, 2, 5, "x", ""), (0, 0, 2, 5, "y", ""), (0, 0, 2, 6, "x", "")]);
        let e = Foreign::Ktlint { scope: String::new(), rule: prefix_standard("no-semi"), path: "a.kt".into(), line: 2, col: 5 };
        let (o, covered) = apply(&[e], &run, Path::new("."), &|_, _| true, &[true; 3]);
        assert_eq!((o[0].hits, covered), (2, vec![true, true, false]));
    }

    #[test]
    fn an_entry_of_a_rule_that_does_not_run_is_pending_and_holds_nothing() {
        let run = run_of(vec![meta("standard:no-semi", Origin::Ktlint)], &["a.kt"], &[(0, 0, 2, 5, "x", "")]);
        let e = Foreign::Ktlint { scope: String::new(), rule: "standard:no-semi".into(), path: "a.kt".into(), line: 2, col: 5 };
        let (o, covered) = apply(&[e], &run, Path::new("."), &|_, _| false, &[true]);
        assert_eq!((o[0], covered), (Outcome { hits: 0, inactive: true }, vec![false]));
    }

    #[test]
    fn paths_fold_and_scopes_contain() {
        assert_eq!(join("app", "../core/src/A.kt"), "core/src/A.kt");
        assert_eq!(join("", "./src/A.kt"), "src/A.kt");
        assert!(within("app", "app/src/A.kt"));
        assert!(!within("app", "app2/src/A.kt"));
        assert!(within("", "x"));
    }

    #[test]
    fn norm_lint_message_strips_quotes_collapses_spaces_and_trims_trailing_dot() {
        assert_eq!(norm_lint_message("  Use `View`  \n  or \"Text\". "), "Use View or Text");
        assert_eq!(norm_lint_message("Avoid \u{2018}single\u{2019} and \u{201C}curly\u{201D} 'quotes'..."), "Avoid single and curly quotes");
    }

    #[test]
    fn lint_entry_falls_back_to_normalized_message_and_prefers_exact() {
        let run = run_of(
            vec![meta("Rule", Origin::Lint)],
            &["app/src/A.kt"],
            &[(0, 0, 2, 1, "Use \"bar\" instead.", "a"), (0, 0, 4, 1, "Use 'bar' instead", "b")],
        );
        let active = |_: Origin, _: &str| true;
        let (o, covered) = apply(
            &[lint("app", "src/A.kt", "Use `bar` instead", ""), lint("app", "src/A.kt", "Use 'bar' instead", "")],
            &run,
            Path::new("."),
            &active,
            &[true, true],
        );
        assert_eq!((o[0].hits, o[1].hits), (1, 1));
        assert_eq!(covered, vec![true, true]);

        // Exact match takes priority over normalized match.
        let (_, covered_exact) = apply(
            &[lint("app", "src/A.kt", "Use 'bar' instead", "")],
            &run,
            Path::new("."),
            &active,
            &[true, true],
        );
        assert_eq!(covered_exact, vec![false, true]);
    }

    #[test]
    fn read_deduplicates_positioned_lint_issues_and_keeps_unpositioned() {
        let dir = std::env::temp_dir().join(format!("greenlight-bl-read-dedup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lint-baseline.xml");
        std::fs::write(
            &path,
            r#"<issues format="6">
  <issue id="HardcodedText" message="Hardcoded string &quot;Ok&quot;">
    <location file="res/layout/a.xml" line="4" column="9"/>
  </issue>
  <issue id="HardcodedText" message="Hardcoded string `Ok`">
    <location file="res/layout/a.xml" line="4" column="9"/>
  </issue>
  <issue id="MissingTranslation" message="Missing `x`">
    <location file="res/values/strings.xml"/>
  </issue>
  <issue id="MissingTranslation" message="Missing `x`">
    <location file="res/values/strings.xml"/>
  </issue>
</issues>
"#,
        )
        .unwrap();
        let entries = read(&path, &dir).unwrap().unwrap();
        assert_eq!(entries.len(), 3, "positioned duplicate collapsed, unpositioned kept: {entries:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn imported_findings_hold_pending_entries_without_marking_unmatched_stale() {
        static IMP_META: crate::rules::RuleMeta = crate::rules::RuleMeta {
            id: "CustomLintRule",
            origin: Origin::Lint,
            set: "imported",
            default_active: true,
            severity: crate::rules::Severity::Warning,
            default_excludes: &[],
            aliases: &[],
        };
        let run = run_of(vec![&IMP_META], &["app/src/A.kt"], &[(0, 0, 10, 1, "msg here", "")]);
        let entries = [
            Foreign::Lint { scope: "app".into(), id: "CustomLintRule".into(), path: "src/A.kt".into(), message: "msg here".into(), text: String::new() },
            Foreign::Lint { scope: "app".into(), id: "CustomLintRule".into(), path: "src/A.kt".into(), message: "fixed or another variant".into(), text: String::new() },
        ];
        // Native rule is off: first matches the imported finding, second stays inactive (pending) rather than stale.
        let (o, covered) = apply(&entries, &run, Path::new("."), &|_, _| false, &[true]);
        assert_eq!(covered, vec![true]);
        assert_eq!(o[0], Outcome { hits: 1, inactive: false });
        assert_eq!(o[1], Outcome { hits: 0, inactive: true });
    }
}
