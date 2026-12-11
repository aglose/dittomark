//! The deep tier: findings of the real detekt or Android lint, taken from their reports.
//!
//! Some checks need what only a compiler has: resolved types, the classpath, bytecode. greenlight does
//! not pretend otherwise. Those checks keep running in the original tools, where they can afford
//! to (a nightly job, the main branch, a merge queue), and their reports are read here, so that
//! every finding, whichever tool made it, meets one baseline and one gate and is reported one way.
//!
//! For a rule greenlight also runs natively, the two are merged: every native finding stays, and an
//! imported finding is added where greenlight made none at that place. A native port reports exactly
//! what the original does wherever the source decides it, and nothing where it cannot (types);
//! the imported report fills in the latter, so the merge is the original tool's answer.

use crate::engine::{Finding, Run, SourceFile};
use crate::oracle::Expected;
use crate::rules::{Origin, RuleMeta, Severity};
use std::collections::HashMap;
use std::path::Path;

/// The rule set of the rules `merge` makes for a report's findings.
pub const SET: &str = "imported";

/// The tool whose report a finding of this rule was taken from; `None` for greenlight's own rules.
pub fn imported_from(meta: &RuleMeta) -> Option<Origin> {
    (meta.set == SET && meta.origin != Origin::Custom).then_some(meta.origin)
}

/// Add a report's findings to a run. Returns how many were added.
pub fn merge(run: &mut Run, root: &Path, found: Vec<Expected>, origin: Origin, native: &dyn Fn(&str) -> bool) -> usize {
    let mut file_index: HashMap<String, u32> = run.files.iter().enumerate().map(|(i, f)| (f.rel.clone(), i as u32)).collect();
    let mut rule_index: HashMap<String, u16> = HashMap::new();
    // One file's findings together, so each file is read once.
    // Where greenlight already reported this rule, at this place, the native finding stands.
    let mut have: std::collections::HashSet<(String, String, u32, u32)> = std::collections::HashSet::new();
    for f in &run.findings {
        let id = run.metas[f.rule as usize].id;
        if native(id) {
            have.insert((id.to_string(), run.files[f.file as usize].rel.clone(), f.line, f.col));
        }
    }
    let mut found: Vec<Expected> = found
        .into_iter()
        .filter(|e| !(native(&e.rule) && have.contains(&(e.rule.clone(), e.file.clone(), e.line, e.col))))
        .collect();
    found.sort_by(|a, b| (&a.file, a.line, a.col).cmp(&(&b.file, b.line, b.col)));
    let mut added = 0;
    let mut text: Vec<u8> = Vec::new();
    let mut current = String::new();
    for e in found {
        let b = e.file.as_bytes();
        let is_win_abs = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'/';
        if e.file.is_empty() || e.file.starts_with('/') || is_win_abs {
            // Outside the project (a dependency, a generated file elsewhere): nothing to anchor to.
            continue;
        }
        if e.file != current {
            text = std::fs::read(root.join(&e.file)).unwrap_or_default();
            current = e.file.clone();
        }
        let file = *file_index.entry(e.file.clone()).or_insert_with(|| {
            run.files.push(SourceFile { rel: e.file.clone(), kind: crate::engine::FileKind::Asset });
            (run.files.len() - 1) as u32
        });
        let rule = *rule_index.entry(e.rule.clone()).or_insert_with(|| {
            let severity = match e.severity.to_ascii_lowercase().as_str() {
                "error" | "fatal" => Severity::Error,
                "information" | "informational" | "info" => Severity::Info,
                _ => Severity::Warning,
            };
            // A handful of metas for the life of the process: leaked on purpose.
            let meta: &'static RuleMeta = Box::leak(Box::new(RuleMeta {
                id: Box::leak(e.rule.clone().into_boxed_str()),
                origin,
                set: SET,
                default_active: true,
                severity,
                default_excludes: &[],
                aliases: &[],
            }));
            run.metas.push(meta);
            run.severities.push(severity);
            (run.metas.len() - 1) as u16
        });
        // A location without a line (lint's `Location.create(file)`) stays a file-level finding.
        let (line, col, anchor) = if e.line == 0 { (0, 0, 0) } else { (e.line, e.col.max(1), line_anchor(&text, e.line)) };
        run.findings.push(Finding { rule, file, line, col, msg: e.msg, anchor, severity: None, node: u32::MAX, sig: crate::rules::NO_SIG, alt: crate::rules::NO_SIG });
        added += 1;
    }
    let metas = run.metas.clone();
    let files = &run.files;
    // By path, as the baseline groups them; imported files were appended out of order.
    run.findings.sort_by(|a, b| {
        (&files[a.file as usize].rel, a.line, a.col, metas[a.rule as usize].id, &a.msg).cmp(&(&files[b.file as usize].rel, b.line, b.col, metas[b.rule as usize].id, &b.msg))
    });
    added
}

/// The anchor of a line: FNV-1a over its bytes without whitespace, as the engine computes it.
fn line_anchor(text: &[u8], line: u32) -> u32 {
    let mut h: u32 = 0x811c9dc5;
    if let Some(l) = text.split(|&b| b == b'\n').nth((line - 1) as usize) {
        for &b in l {
            if b == b' ' || b == b'\t' || b == b'\r' {
                continue;
            }
            h ^= b as u32;
            h = h.wrapping_mul(0x01000193);
        }
    }
    h
}
