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
//! them): entries imported from the baselines of detekt, lint and ktlint for rules dittomark does
//! not run. They are kept as the other tool wrote them and apply, the other tool's way, once the
//! rule runs (`crate::baseline_import`).

use crate::baseline_import::Foreign;
use crate::engine::{Finding, Run};
use crate::rules::Origin;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

pub const HEADER: &str = "# dittomark baseline v1";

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
}

pub fn describe(f: &Finding, run: &Run) -> String {
    if f.line == 0 {
        return format!("{}: {} [{}]", run.files[f.file as usize].rel, f.msg, run.metas[f.rule as usize].id);
    }
    format!("{}:{}:{}: {} [{}]", run.files[f.file as usize].rel, f.line, f.col, f.msg, run.metas[f.rule as usize].id)
}
