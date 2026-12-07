//! detekt `ForbiddenNamedParam` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenNamedParam.kt
//! Default options: {"methods": []}

use super::call_args;
use super::forbidden_method_call::{match_cands, FnMatcher, ForbiddenMethod};
use crate::rules::prelude::*;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenNamedParam",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule {
    methods: Vec<ForbiddenMethod>,
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.methods = cfg
            .values_with_reason("methods", &[])
            .into_iter()
            .map(|(v, r)| ForbiddenMethod { matcher: FnMatcher::parse(&v), reason: r })
            .collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        if self.methods.is_empty() { &[] } else { &[K::Call] }
    }

    fn sem_node(&self, cx: &mut Sem, call: u32, out: &mut Sink) {
        let f = cx.f;
        if !value_args(f, call).any(|a| is_named_arg(f, a)) {
            return;
        }
        let Some(r) = call_args::resolve(cx, call) else { return };
        let Some(idx) = match_cands(cx, &r.cands, &self.methods) else { return };
        let m = &self.methods[idx];
        let msg = match &m.reason {
            Some(reason) => format!("The method `{}` has been forbidden from using named param: {reason}", m.matcher.display),
            None => format!("The method `{}` has been forbidden from using named param in the detekt config.", m.matcher.display),
        };
        out.node(f, call, msg);
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("forbidden_named_param::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ForbiddenNamedParam");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["ForbiddenNamedParam".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-active.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-active.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["ForbiddenNamedParam"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "active: both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
