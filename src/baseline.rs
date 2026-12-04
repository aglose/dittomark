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

use crate::engine::{Finding, Run};
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::Path;

pub const HEADER: &str = "# dittomark baseline v1";

#[derive(Default)]
pub struct Baseline {
    /// (file, rule) -> fingerprints, with repeats.
    entries: HashMap<(String, String), Vec<u32>>,
    pub count: usize,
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
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, out)?;
        Ok(run.findings.len())
    }

    /// Split a run's findings into those the baseline already holds and those it doesn't. Returns
    /// (indices of new findings, number of baseline entries that matched nothing).
    pub fn diff(&self, run: &Run) -> (Vec<usize>, usize) {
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
        (fresh, self.count - matched)
    }
}

pub fn describe(f: &Finding, run: &Run) -> String {
    if f.line == 0 {
        return format!("{}: {} [{}]", run.files[f.file as usize].rel, f.msg, run.metas[f.rule as usize].id);
    }
    format!("{}:{}:{}: {} [{}]", run.files[f.file as usize].rel, f.line, f.col, f.msg, run.metas[f.rule as usize].id)
}
