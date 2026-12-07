//! detekt `CouldBeSequence` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/CouldBeSequence.kt
//! Default options: {"allowedOperations": 2}

use crate::classpath::CallableKind;
use crate::rules::prelude::*;
use crate::sem::ty;
use crate::sem::{Sem, SigKind};
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CouldBeSequence",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_operations: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_operations: 2 };
        r.configure(&RuleConfig::empty());
        r
    }
}

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

fn qualified_for_selector_or_this(f: &KtFile, e: u32) -> u32 {
    f.tree.parent_of(e).filter(|&p| is_qualified(f, p) && f.tree.last_child(p) == Some(e)).unwrap_or(e)
}

fn next_chained_call(f: &KtFile, e: u32) -> Option<u32> {
    let q = qualified_for_selector_or_this(f, e);
    let p = f.tree.parent_of(q).filter(|&p| is_qualified(f, p) && f.tree.first_child(p) == Some(q))?;
    f.tree.last_child(p)
}

fn previous_chained_call(f: &KtFile, e: u32) -> Option<u32> {
    let q = f.tree.parent_of(e).filter(|&p| is_qualified(f, p) && f.tree.last_child(p) == Some(e))?;
    let recv = f.tree.first_child(q)?;
    match f.tree.k(recv) {
        K::Call => Some(recv),
        K::DotQualified | K::SafeQualified => f.tree.last_child(recv).filter(|&s| f.tree.k(s) == K::Call),
        _ => None,
    }
}

fn is_top_level_call(cx: &mut Sem, call: u32, pkg: &str, name: &str) -> bool {
    let Ok(cands) = cx.call_cands(call) else { return false };
    !cands.is_empty() && cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == pkg && &*c.sig.name == name)
}

fn is_collection_fun_in_sequence(cx: &mut Sem, expr: u32) -> bool {
    let f = cx.f;
    if f.tree.k(expr) != K::Call {
        return false;
    }
    if callee_name(f, expr).map(unquote) == Some(b"asSequence") {
        return false;
    }
    let Ok(cands) = cx.call_cands(expr) else { return false };
    if cands.is_empty() {
        return false;
    }
    if !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin.collections") {
        return false;
    }
    let name = &*cands[0].sig.name;
    if !cands.iter().all(|c| &*c.sig.name == name) {
        return false;
    }
    let seq_callables = cx.w.cp.callables("kotlin.sequences", name);
    seq_callables.iter().any(|c| c.kind == CallableKind::Fun && ty::fq_of(&c.ret) == Some("kotlin.sequences.Sequence"))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_operations = cfg.int("allowedOperations", 2);
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        let mut visited: HashSet<u32> = HashSet::new();
        for n in 0..f.tree.len() as u32 {
            if f.tree.k(n) != K::Call || visited.contains(&n) {
                continue;
            }
            if is_top_level_call(cx, n, "kotlin.sequences", "toList") {
                let mut chain = Vec::new();
                let mut cur = next_chained_call(f, n);
                while let Some(c) = cur {
                    chain.push(c);
                    cur = next_chained_call(f, c);
                }
                if chain.iter().any(|&c| is_collection_fun_in_sequence(cx, c)) {
                    visited.extend(chain);
                    out.node(
                        f,
                        n,
                        format!("{} turns the sequence into a list, but the chain continues with operations that sequences also have.", f.text_str(n)),
                    );
                }
                continue;
            }
            if !is_collection_fun_in_sequence(cx, n) {
                continue;
            }
            let mut counter: i64 = 1;
            let mut next = next_chained_call(f, n);
            while let Some(c) = next {
                visited.insert(c);
                if !is_collection_fun_in_sequence(cx, c) {
                    break;
                }
                counter += 1;
                next = next_chained_call(f, c);
            }
            if counter > self.allowed_operations {
                if let Some(prev) = previous_chained_call(f, n).filter(|&p| is_top_level_call(cx, p, "kotlin.text", "split")) {
                    let prev_text = f.text_str(prev);
                    let replaced = prev_text.replacen("split", "splitToSequence", 1);
                    out.node(f, prev, format!("{prev_text} could be {replaced}"));
                } else {
                    let t = f.text_str(n);
                    out.node(f, n, format!("{t} could be .asSequence().{t}"));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("could_be_sequence::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/CouldBeSequence");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["CouldBeSequence".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-ops3.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-ops3.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let p = &crate::oracle::compare(&run, &expected, &|_| true, false)["CouldBeSequence"];
        assert!(p.both > 0 && p.extra == 0 && p.missed == 0 && p.same_col == p.both && p.same_msg == p.both, "both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
