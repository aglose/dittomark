//! detekt `NestedScopeFunctions` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/NestedScopeFunctions.kt
//! Default options: {"allowedDepth": 1, "functions": ["kotlin.apply", "kotlin.run", "kotlin.with", "kotlin.let", "kotlin.also"]}

use crate::rules::detekt::call_args::Matcher;
use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NestedScopeFunctions",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_FUNCTIONS: &[&str] = &["kotlin.apply", "kotlin.run", "kotlin.with", "kotlin.let", "kotlin.also"];

pub struct Rule {
    allowed_depth: i64,
    functions: Vec<Matcher>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_depth: 1, functions: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    fn is_scope_function(&self, cx: &mut Sem, call: u32) -> bool {
        let Ok(cands) = cx.call_cands(call) else { return false };
        if cands.is_empty() {
            return false;
        }
        cands.iter().all(|c| c.sig.kind == SigKind::Fun && self.functions.iter().any(|m| m.matches(c) == Some(true)))
    }

    fn visit_subtree(&self, cx: &mut Sem, node: u32, depth: i64, out: &mut Sink) {
        let f = cx.f;
        if f.tree.k(node) == K::Call && self.is_scope_function(cx, node) {
            let next_depth = depth + 1;
            if next_depth > self.allowed_depth {
                if let Some(callee) = f.tree.first_child(node) {
                    out.node(
                        f,
                        node,
                        format!(
                            "The scope function '{}' is nested too deeply ('{next_depth}'). The maximum allowed depth is set to '{}'.",
                            f.text_str(callee),
                            self.allowed_depth
                        ),
                    );
                }
            }
            for c in f.tree.children(node) {
                self.visit_subtree(cx, c, next_depth, out);
            }
        } else {
            for c in f.tree.children(node) {
                self.visit_subtree(cx, c, depth, out);
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_depth = cfg.int("allowedDepth", 1);
        self.functions = cfg.list("functions", DEFAULT_FUNCTIONS).iter().map(|s| Matcher::parse(s)).collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.name(n).is_none() {
            return;
        }
        // `visitNamedFunction` does not call `super`, so nested named functions are walked within the outer one.
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            if f.tree.k(a) == K::Fun && f.name(a).is_some() {
                return;
            }
            p = f.tree.parent_of(a);
        }
        self.visit_subtree(cx, n, 0, out);
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("nested_scope_functions::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/NestedScopeFunctions");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["NestedScopeFunctions".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-depth2.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-depth2.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let p = &crate::oracle::compare(&run, &expected, &|_| true, false)["NestedScopeFunctions"];
        assert!(p.both > 0 && p.extra == 0 && p.missed == 0 && p.same_col == p.both && p.same_msg == p.both, "both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
