//! detekt `MaxChainedCallsOnSameLine` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/MaxChainedCallsOnSameLine.kt
//! Default options: {"maxChainedCalls": 5}

use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::{Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MaxChainedCallsOnSameLine",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max_chained_calls: i64,
}

impl Default for Rule {
    fn default() -> Self {
        let mut r = Self { max_chained_calls: 5 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Byte offset of the last byte of the first `Call`'s callee inside `recv` (without descending
/// into a nested `DotQualified` after the first `DotQualified` has been visited), or the last
/// byte of `recv` itself.
fn receiver_end_offset(f: &KtFile, recv: u32) -> u32 {
    fn walk(f: &KtFile, el: u32, recv: u32, visited_dot: &mut bool) -> Option<u32> {
        let k = f.tree.k(el);
        if k == K::Call {
            if let Some(callee) = f.tree.first_child(el) {
                let (_, end) = f.span(callee);
                return Some(end.saturating_sub(1));
            }
        }
        let should_descend = el == recv || !*visited_dot || k != K::DotQualified;
        if k == K::DotQualified {
            *visited_dot = true;
        }
        if should_descend {
            for c in f.tree.children(el) {
                if let Some(found) = walk(f, c, recv, visited_dot) {
                    return Some(found);
                }
            }
        }
        None
    }
    let mut visited_dot = false;
    walk(f, recv, recv, &mut visited_dot).unwrap_or_else(|| f.span(recv).1.saturating_sub(1))
}

fn call_on_new_line(f: &KtFile, qual: u32) -> bool {
    let Some((recv, sel)) = qualified_parts(f, qual) else { return false };
    let recv_end = receiver_end_offset(f, recv);
    let sel_start = f.span(sel).0;
    if recv_end > sel_start || sel_start >= f.src.len() as u32 {
        return false;
    }
    f.src[recv_end as usize..=sel_start as usize].contains(&b'\n')
}

/// True if `expr` (or its selector if qualified) resolves to a package or class/object symbol,
/// OR conservatively true when unknown so we never over-report.
fn is_reference_to_package_or_class(cx: &mut Sem, expr: u32) -> bool {
    let f = cx.f;
    let operand = match f.tree.k(expr) {
        K::DotQualified | K::SafeQualified => match qualified_parts(f, expr) {
            Some((_, sel)) => sel,
            None => return false,
        },
        _ => expr,
    };
    if f.tree.k(operand) != K::NameRef {
        return false;
    }
    if matches!(f.tree.k(expr), K::DotQualified | K::SafeQualified) {
        match cx.qualifier(expr) {
            Qual::Package(_) | Qual::Class(_) => return true,
            Qual::Value => return false,
            Qual::Unknown(_) => return true,
        }
    }
    let name = f.text(operand);
    match cx.resolve_value(operand, name) {
        Val::Package(_) | Val::Classifier(_) | Val::Unknown(_) => true,
        Val::Local(Local::Class(_)) => true,
        _ => false,
    }
}

fn count_chained_calls(cx: &mut Sem, expr: u32) -> i64 {
    let f = cx.f;
    match f.tree.k(expr) {
        K::DotQualified | K::SafeQualified => {
            let Some((recv, _)) = qualified_parts(f, expr) else { return 0 };
            if is_reference_to_package_or_class(cx, recv) || call_on_new_line(f, expr) {
                0
            } else {
                count_chained_calls(cx, recv) + 1
            }
        }
        K::Prefix | K::Postfix => {
            let Some(base) = f.tree.children(expr).find(|&c| f.tree.k(c) != K::OperationRef) else { return 0 };
            count_chained_calls(cx, base)
        }
        _ => 0,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max_chained_calls = cfg.int("maxChainedCalls", 5);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::DotQualified, K::SafeQualified]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if let Some(parent) = f.tree.parent_of(n) {
            match f.tree.k(parent) {
                K::DotQualified | K::SafeQualified if !call_on_new_line(f, parent) => return,
                K::ImportDirective | K::PackageDirective => return,
                _ => {}
            }
        }
        let chained = count_chained_calls(cx, n) + 1;
        if chained > self.max_chained_calls {
            out.node(
                f,
                n,
                format!("{chained} chained calls on a single line; more than {} calls should be wrapped to a new line.", self.max_chained_calls),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use crate::oracle;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let required = ["CI", "GREENLIGHT_REQUIRE_CLASSPATH"].iter().any(|v| std::env::var(v).is_ok_and(|v| !matches!(v.trim(), "" | "0" | "false")));
        let Some(cp) = std::env::var_os("GREENLIGHT_TEST_CLASSPATH") else {
            assert!(!required, "MaxChainedCallsOnSameLine: GREENLIGHT_TEST_CLASSPATH is required");
            return;
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/MaxChainedCallsOnSameLine");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["MaxChainedCallsOnSameLine".into()];
        cfg.lint_enabled = false;
        cfg.detekt_all_rules = true;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-max2.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.exclude.push("expected.xml".into());
        cfg.exclude.push("expected-max2.xml".into());
        cfg.read_classpath_file(Path::new(&cp));
        let engine = Engine::new(cfg);
        let run = engine.run();
        let expected = oracle::read_detekt(&dir.join("expected-max2.xml"), &dir).unwrap();
        let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
        let table = oracle::compare(&run, &expected, &active, false);
        let p = &table["MaxChainedCallsOnSameLine"];
        assert_eq!((p.extra, p.missed, p.same_col, p.same_msg), (0, 0, p.both, p.both), "extra={:?} missed={:?} msg={:?}", p.extra_examples, p.missed_examples, p.msg_examples);
    }
}
