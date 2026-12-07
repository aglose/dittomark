//! detekt `UnnecessaryReversed` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UnnecessaryReversed.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryReversed",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const REVERSE_FUNCTIONS: &[&str] = &["reversed", "asReversed"];
const SORT_FUNCTIONS: &[&str] = &["sortedBy", "sortedByDescending", "sorted", "sortedDescending"];

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

fn collection_call_name(cx: &mut Sem, call: u32) -> Option<String> {
    let Ok(cands) = cx.call_cands(call) else { return None };
    if cands.is_empty() {
        return None;
    }
    let first = &cands[0];
    if first.sig.kind != SigKind::Fun || first.sig.member || &*first.sig.owner != "kotlin.collections" {
        return None;
    }
    let name = &*first.sig.name;
    if !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin.collections" && &*c.sig.name == name) {
        return None;
    }
    Some(name.to_string())
}

fn opposite_of(sort_fn: &str) -> Option<&'static str> {
    match sort_fn {
        "sortedBy" => Some("sortedByDescending"),
        "sortedByDescending" => Some("sortedBy"),
        "sorted" => Some("sortedDescending"),
        "sortedDescending" => Some("sorted"),
        _ => None,
    }
}

fn prev_calls_in_chain(f: &KtFile, call: u32) -> Vec<u32> {
    let Some(parent) = f.tree.parent_of(call) else { return Vec::new() };
    let all: Vec<u32> = f.tree.descendants(parent).filter(|&d| f.tree.k(d) == K::Call).collect();
    for i in (0..all.len()).rev() {
        if all[i] != call {
            return all[..=i].to_vec();
        }
    }
    Vec::new()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(cname) = callee_name(f, n).map(unquote).and_then(|b| std::str::from_utf8(b).ok()) else { return };
        if !REVERSE_FUNCTIONS.contains(&cname) && !SORT_FUNCTIONS.contains(&cname) {
            return;
        }
        let Some(cur_id) = collection_call_name(cx, n) else { return };
        if !REVERSE_FUNCTIONS.contains(&cur_id.as_str()) && !SORT_FUNCTIONS.contains(&cur_id.as_str()) {
            return;
        }
        let prevs = prev_calls_in_chain(f, n);
        let targets = if SORT_FUNCTIONS.contains(&cur_id.as_str()) { REVERSE_FUNCTIONS } else { SORT_FUNCTIONS };
        let mut found = None;
        for &p in &prevs {
            if let Some(pid) = collection_call_name(cx, p) {
                if targets.contains(&pid.as_str()) {
                    found = Some((p, pid));
                    break;
                }
            }
        }
        let Some((_, prev_id)) = found else { return };
        let sort_fn = if SORT_FUNCTIONS.contains(&prev_id.as_str()) { prev_id.as_str() } else { cur_id.as_str() };
        let is_direct_prev = prevs.last().and_then(|&last| collection_call_name(cx, last)).is_some_and(|l| l == prev_id);
        let message = match opposite_of(sort_fn) {
            Some(opp) if is_direct_prev => format!("Replace `{prev_id}().{cur_id}()` by a single `{opp}()`"),
            Some(opp) => format!("Replace `{cur_id}()` following `{prev_id}()` by a single `{opp}() call`"),
            None => "Use single sort operation instead of sorting followed by a reverse operation or vise-versa, eg. use `.sortedByDescending { .. }` instead of `.sortedBy { }.asReversed()`".to_string(),
        };
        out.node(f, n, message);
    }
}
