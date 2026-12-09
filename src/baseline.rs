//! The baseline: the findings a project already had when it adopted the gate.
//!
//! One format for every rule, whichever tool it came from. A finding is recognised by its rule,
//! its file, the text of the line it is on (whitespace aside) and, where several findings share
//! all three, its place among them. Line numbers are not part of it, so code moving up or down a
//! file changes nothing; editing a line that had a finding makes that finding new again, which is
//! the moment to fix it.
//!
//! The file is text, sorted, one line per (file, rule) with that pair's fingerprints, so a merge
//! conflict in it is as local as the change that caused it.
//!
//! After them, a section of `#pending` lines (they are comments to a reader that does not know
//! them): entries imported from the baselines of detekt, lint and ktlint for rules greenlight does
//! not run. They are kept as the other tool wrote them and apply, the other tool's way, once the
//! rule runs (`crate::baseline_import`).

use crate::baseline_import::Foreign;
use crate::engine::{Finding, Run};
use crate::rules::Origin;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

pub const HEADER: &str = "# greenlight baseline v1";

#[derive(Default)]
pub struct Baseline {
    /// (file, rule) -> fingerprints, with repeats.
    entries: HashMap<(String, String), Vec<u32>>,
    pub count: usize,
    /// Entries of other tools' baselines, for rules that did not run when they were imported.
    pub pending: Vec<Foreign>,
}

/// The fingerprint of each finding of a run, in the run's order: the line's anchor mixed with the
/// finding's ordinal among those of the same rule on an identical line in the same file.
pub fn fingerprints(run: &Run) -> Vec<u32> {
    let mut seen: HashMap<(u32, u16, u32), u32> = HashMap::new();
    run.findings
        .iter()
        .map(|f| {
            let n = seen.entry((f.file, f.rule, f.anchor)).or_insert(0);
            let ordinal = *n;
            *n += 1;
            // Mix the ordinal in so that a second identical line is a second entry.
            f.anchor ^ ordinal.wrapping_mul(0x9E3779B1)
        })
        .collect()
}

impl Baseline {
    pub fn load(path: &Path) -> Result<Baseline, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut b = Baseline::default();
        let mut file = String::new();
        for line in text.lines() {
            if let Some(p) = Foreign::decode(line) {
                b.pending.push(p);
                continue;
            }
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("  ") {
                let mut parts = rest.split(' ');
                let rule = parts.next().unwrap_or("").to_string();
                let prints: Vec<u32> = parts.filter_map(|p| u32::from_str_radix(p, 16).ok()).collect();
                b.count += prints.len();
                b.entries.entry((file.clone(), rule)).or_default().extend(prints);
            } else {
                file = line.to_string();
            }
        }
        Ok(b)
    }

    /// Write a run's findings as a baseline.
    pub fn write(run: &Run, path: &Path) -> std::io::Result<usize> {
        Baseline::write_keeping(run, path, &[])
    }

    /// The pending entries of the baseline at `path` (if there is one) whose rule still does not
    /// run: what a rewritten baseline must keep. Entries of a rule that runs now are dropped; the
    /// run's own findings stand for them.
    pub fn carried(path: &Path, active: &dyn Fn(Origin, &str) -> bool) -> Vec<Foreign> {
        match Baseline::load(path) {
            Ok(b) => b.pending.into_iter().filter(|e| !active(e.origin(), e.rule())).collect(),
            Err(_) => Vec::new(),
        }
    }

    /// `write`, with pending entries added after the fingerprints.
    pub fn write_keeping(run: &Run, path: &Path, pending: &[Foreign]) -> std::io::Result<usize> {
        let prints = fingerprints(run);
        // Findings are sorted by file already; group each file's by rule.
        let mut out = String::with_capacity(run.findings.len() * 12);
        out.push_str(HEADER);
        out.push('\n');
        let mut i = 0;
        while i < run.findings.len() {
            let file = run.findings[i].file;
            let mut j = i;
            while j < run.findings.len() && run.findings[j].file == file {
                j += 1;
            }
            out.push_str(&run.files[file as usize].rel);
            out.push('\n');
            let mut by_rule: Vec<(&str, u32)> = (i..j).map(|k| (run.metas[run.findings[k].rule as usize].id, prints[k])).collect();
            by_rule.sort();
            let mut k = 0;
            while k < by_rule.len() {
                let rule = by_rule[k].0;
                out.push_str("  ");
                out.push_str(rule);
                while k < by_rule.len() && by_rule[k].0 == rule {
                    let _ = write!(out, " {:08x}", by_rule[k].1);
                    k += 1;
                }
                out.push('\n');
            }
            i = j;
        }
        for p in pending {
            out.push_str(&p.encode());
            out.push('\n');
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, out)?;
        Ok(run.findings.len())
    }

    /// Add the fingerprints of the findings `which` (indices into the run) that it does not hold.
    pub fn add_findings(&mut self, run: &Run, which: &[usize]) {
        let prints = fingerprints(run);
        for &i in which {
            let f = &run.findings[i];
            let v = self.entries.entry((run.files[f.file as usize].rel.clone(), run.metas[f.rule as usize].id.to_string())).or_default();
            if !v.contains(&prints[i]) {
                v.push(prints[i]);
                self.count += 1;
            }
        }
    }

    pub fn add_pending(&mut self, e: Foreign) {
        if !self.pending.contains(&e) {
            self.pending.push(e);
        }
    }

    /// Write the baseline sorted by file and rule.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut files: BTreeMap<&str, BTreeMap<&str, &Vec<u32>>> = BTreeMap::new();
        for ((file, rule), v) in &self.entries {
            if !v.is_empty() {
                files.entry(file).or_default().insert(rule, v);
            }
        }
        let mut out = String::from(HEADER);
        out.push('\n');
        for (file, rules) in files {
            out.push_str(file);
            out.push('\n');
            for (rule, prints) in rules {
                out.push_str("  ");
                out.push_str(rule);
                for p in prints {
                    let _ = write!(out, " {p:08x}");
                }
                out.push('\n');
            }
        }
        for p in &self.pending {
            out.push_str(&p.encode());
            out.push('\n');
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, out)
    }

    /// `diff`'s answer, further: the pending entries hold the findings they hold (each tool's
    /// way) among the new ones. Pending entries of a rule that runs and holds nothing now count as
    /// no longer found.
    ///
    /// `targeted`: a targeted run's files (`check FILE…`, `--changed-since`); an entry counts as
    /// gone only if the file it names is surely one of them (`Foreign::names_file`).
    pub fn diff_pending(&self, run: &Run, root: &Path, active: &dyn Fn(Origin, &str) -> bool, fresh: Vec<usize>, stale: usize, targeted: Option<&dyn Fn(&str) -> bool>) -> (Vec<usize>, usize) {
        if self.pending.is_empty() {
            return (fresh, stale);
        }
        let mut avail = vec![false; run.findings.len()];
        for &i in &fresh {
            avail[i] = true;
        }
        let (outcomes, covered) = crate::baseline_import::apply(&self.pending, run, root, active, &avail);
        let judged = |e: &Foreign| targeted.is_none_or(|t| e.names_file(root, t));
        let gone = outcomes.iter().zip(&self.pending).filter(|(o, e)| !o.inactive && o.hits == 0 && judged(e)).count();
        (fresh.into_iter().filter(|&i| !covered[i]).collect(), stale + gone)
    }

    /// Whether the baseline holds an entry (its own, not an imported tool's) that `pick(file, rule)`
    /// picks.
    pub fn holds_any(&self, pick: &dyn Fn(&str, &str) -> bool) -> bool {
        self.entries.iter().any(|((f, r), v)| !v.is_empty() && pick(f, r))
    }

    /// Split a run's findings into those the baseline already holds and those it doesn't. Returns
    /// (indices of new findings, number of baseline entries that matched nothing).
    pub fn diff(&self, run: &Run) -> (Vec<usize>, usize) {
        self.diff_judging(run, &|_, _| true)
    }

    /// `diff`, counting as gone only the unmatched entries `judged(file, rule)` says the run
    /// looked for: the entries of a rule that was off (`--no-types` turns the rules that need
    /// types off), or of a file a targeted run does not report on, are held, not reported gone.
    pub fn diff_judging(&self, run: &Run, judged: &dyn Fn(&str, &str) -> bool) -> (Vec<usize>, usize) {
        let prints = fingerprints(run);
        let mut left: HashMap<(&str, &str), Vec<u32>> = HashMap::with_capacity(self.entries.len());
        for ((file, rule), v) in &self.entries {
            left.insert((file.as_str(), rule.as_str()), v.clone());
        }
        let mut fresh = Vec::new();
        let mut matched = 0usize;
        for (i, f) in run.findings.iter().enumerate() {
            let key = (run.files[f.file as usize].rel.as_str(), run.metas[f.rule as usize].id);
            let hit = left.get_mut(&key).and_then(|v| v.iter().position(|&p| p == prints[i]).map(|at| v.swap_remove(at)));
            if hit.is_some() {
                matched += 1;
            } else {
                fresh.push(i);
            }
        }
        // Entries of rules not judged: neither matched nor gone.
        let unjudged: usize = left.iter().filter(|((file, rule), _)| !judged(file, rule)).map(|(_, v)| v.len()).sum();
        (fresh, self.count - matched - unjudged)
    }

    /// Drop baseline entries (fingerprints and `#pending`) that match nothing in `run`, without
    /// adding any new findings. Entries where `judged(file, rule)` is false (e.g. rules off via
    /// `--no-types`, or files outside a targeted prune) are preserved untouched. Returns the
    /// number of stale entries removed.
    pub fn prune(
        &mut self,
        run: &Run,
        root: &Path,
        active: &dyn Fn(Origin, &str) -> bool,
        judged: &dyn Fn(&str, &str) -> bool,
        targeted: Option<&dyn Fn(&str) -> bool>,
    ) -> usize {
        let prints = fingerprints(run);
        let mut avail: HashMap<(String, String), Vec<(usize, u32)>> = HashMap::new();
        for (i, f) in run.findings.iter().enumerate() {
            avail.entry((run.files[f.file as usize].rel.clone(), run.metas[f.rule as usize].id.to_string())).or_default().push((i, prints[i]));
        }
        let mut used = vec![false; run.findings.len()];
        let mut removed = 0usize;
        let mut kept_count = 0usize;
        self.entries.retain(|(file, rule), v| {
            if !judged(file, rule) {
                kept_count += v.len();
                return !v.is_empty();
            }
            let key = (file.clone(), rule.clone());
            let mut kept = Vec::with_capacity(v.len());
            for &p in v.iter() {
                let matched = avail.get_mut(&key).and_then(|list| {
                    let pos = list.iter().position(|&(_, fp)| fp == p)?;
                    let (idx, _) = list.swap_remove(pos);
                    Some(idx)
                });
                if let Some(idx) = matched {
                    used[idx] = true;
                    kept.push(p);
                } else {
                    removed += 1;
                }
            }
            *v = kept;
            kept_count += v.len();
            !v.is_empty()
        });
        self.count = kept_count;

        if !self.pending.is_empty() {
            let avail_for_pending: Vec<bool> = used.iter().map(|&u| !u).collect();
            let (outcomes, _) = crate::baseline_import::apply(&self.pending, run, root, active, &avail_for_pending);
            let mut next_pending = Vec::with_capacity(self.pending.len());
            for (o, e) in outcomes.into_iter().zip(std::mem::take(&mut self.pending)) {
                let is_judged = targeted.is_none_or(|t| e.names_file(root, t));
                if !o.inactive && o.hits == 0 && is_judged {
                    removed += 1;
                } else {
                    next_pending.push(e);
                }
            }
            self.pending = next_pending;
        }
        removed
    }

    /// Replace baseline entries ONLY for files where `in_scope(file)` is true with the findings of
    /// `run` in those files, preserving all entries for other files and pending entries for
    /// inactive rules (or out-of-scope files). Returns `(written_in_scope, total_entries)`.
    pub fn update_targeted(&mut self, run: &Run, root: &Path, active: &dyn Fn(Origin, &str) -> bool, in_scope: &dyn Fn(&str) -> bool) -> (usize, usize) {
        self.entries.retain(|(file, _), _| !in_scope(file));
        self.pending.retain(|e| !active(e.origin(), e.rule()) || !e.names_file(root, in_scope));
        let prints = fingerprints(run);
        let mut written = 0usize;
        for (i, f) in run.findings.iter().enumerate() {
            let rel = &run.files[f.file as usize].rel;
            if !in_scope(rel) {
                continue;
            }
            self.entries.entry((rel.clone(), run.metas[f.rule as usize].id.to_string())).or_default().push(prints[i]);
            written += 1;
        }
        self.count = self.entries.values().map(Vec::len).sum();
        (written, self.count)
    }

    /// Filter `expected` (from an external tool's report) for `parity --baseline`, dropping every
    /// expected finding already held by this baseline — either because it matched a baselined
    /// finding of `run` (`baselined_run`), or because its line fingerprint is in `self.entries`.
    pub fn filter_expected(
        &self,
        expected: Vec<crate::oracle::Expected>,
        root: &Path,
        baselined_run: &HashMap<(String, String, u32), usize>,
    ) -> Vec<crate::oracle::Expected> {
        let mut run_held = baselined_run.clone();
        let mut left: HashMap<(String, String), Vec<u32>> = self.entries.clone();
        let mut file_cache: HashMap<String, Vec<u8>> = HashMap::new();
        let mut seen: HashMap<(String, String, u32), u32> = HashMap::new();
        let mut out = Vec::with_capacity(expected.len());
        for e in expected {
            let key = (e.file.clone(), e.rule.clone(), e.line);
            if let Some(rem) = run_held.get_mut(&key).filter(|r| **r > 0) {
                *rem -= 1;
                continue;
            }
            let fk = (e.file.clone(), e.rule.clone());
            if e.line > 0 && left.contains_key(&fk) {
                let bytes = file_cache
                    .entry(e.file.clone())
                    .or_insert_with(|| {
                        let mut b = std::fs::read(root.join(&e.file)).unwrap_or_default();
                        crate::engine::normalize_line_ends(&mut b);
                        b
                    });
                if let Some(line_bytes) = bytes.split(|&c| c == b'\n').nth((e.line - 1) as usize) {
                    let anchor = hash_line(line_bytes);
                    let ord = seen.entry((e.file.clone(), e.rule.clone(), anchor)).or_insert(0);
                    let fp = anchor ^ (*ord).wrapping_mul(0x9E3779B1);
                    *ord += 1;
                    if let Some(v) = left.get_mut(&fk) {
                        if let Some(pos) = v.iter().position(|&p| p == fp) {
                            v.swap_remove(pos);
                            continue;
                        }
                    }
                }
            }
            out.push(e);
        }
        out
    }
}

/// FNV-1a over a source line's bytes, skipping ASCII whitespace (` `, `\t`, `\r`, `\n`).
pub fn hash_line(line: &[u8]) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    for &b in line {
        if b == b' ' || b == b'\t' || b == b'\r' || b == b'\n' {
            continue;
        }
        h ^= b as u32;
        h = h.wrapping_mul(0x01000193);
    }
    h
}

pub fn describe(f: &Finding, run: &Run) -> String {
    if f.line == 0 {
        return format!("{}: {} [{}]", run.files[f.file as usize].rel, f.msg, run.metas[f.rule as usize].id);
    }
    format!("{}:{}:{}: {} [{}]", run.files[f.file as usize].rel, f.line, f.col, f.msg, run.metas[f.rule as usize].id)
}
