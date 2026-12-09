//! detekt `NamedArguments` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/NamedArguments.kt
//! Default options: {"allowedArguments": 3, "ignoreMethods": [], "ignoreArgumentsMatchingNames": false}
//!
//! A rule of the second pass. detekt reports a call with more than `allowedArguments` arguments
//! (not counting a trailing lambda) when it resolves to one function or constructor that is not
//! ignored and has stable parameter names (not Java, not the `invoke` of a function type), and
//! its unnamed arguments that are mapped to a parameter (with `ignoreArgumentsMatchingNames`,
//! those whose text is not the parameter's name) are not none, at most one of them is a spread,
//! and none that is not a spread is passed to a `vararg` parameter.
//!
//! A reported call is not gone into: no call inside it (in its arguments, its lambdas) is looked
//! at. So a call is decided only when no call around it is reported or unknown.

use super::call_args::{self, Matcher};
use crate::rules::prelude::*;
use crate::sem::{Sem, SigKind};
use std::cell::RefCell;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NamedArguments",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_arguments: usize,
    ignore_methods: Vec<Matcher>,
    ignore_arguments_matching_names: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { allowed_arguments: 3, ignore_methods: Vec::new(), ignore_arguments_matching_names: false }
    }
}

thread_local! {
    /// Each call's verdict in the file being checked (`None`: unknown), by node. Keyed by the
    /// file's path too, as a worker checks one file after another.
    static VERDICTS: RefCell<(String, HashMap<u32, Option<bool>>)> = RefCell::new((String::new(), HashMap::new()));
}

impl Rule {
    /// `canNameArguments()` (`None`: unknown).
    fn can_name_arguments(&self, cx: &mut Sem, call: u32) -> Option<bool> {
        let f = cx.f;
        let r = call_args::resolve(cx, call)?;
        if r.cands.iter().any(|c| c.sig.kind == SigKind::Prop) {
            return None;
        }
        if call_args::any_matches(&self.ignore_methods, &r)? {
            return Some(false);
        }
        if !r.stable {
            return Some(false);
        }
        let args: Vec<u32> = value_args(f, call).collect();
        let mut unnamed: Vec<(bool, bool)> = Vec::new();
        for (&a, p) in args.iter().zip(&r.params) {
            if is_named_arg(f, a) {
                continue;
            }
            let Some(p) = p else { continue };
            let e = arg_expression(f, a);
            if self.ignore_arguments_matching_names && e.is_some_and(|e| f.text(e) == p.name.as_bytes()) {
                continue;
            }
            let spread = f.tree.tok_start[a as usize] < f.tree.tok_end[a as usize] && f.tok(f.tree.tok_start[a as usize]).kind == T::Mul;
            unnamed.push((spread, p.vararg));
        }
        Some(!unnamed.is_empty() && unnamed.iter().filter(|u| u.0).count() <= 1 && unnamed.iter().all(|&(spread, vararg)| spread || !vararg))
    }

    /// Whether detekt reports the call, as far as it can be told.
    fn verdict(&self, cx: &mut Sem, call: u32) -> Option<bool> {
        let path = cx.f.path;
        if let Some(v) = VERDICTS.with(|v| {
            let v = v.borrow();
            if v.0 == path {
                v.1.get(&call).copied()
            } else {
                None
            }
        }) {
            return v;
        }
        let f = cx.f;
        let n = value_args(f, call).count();
        let v = if n > self.allowed_arguments { self.can_name_arguments(cx, call) } else { Some(false) };
        VERDICTS.with(|m| {
            let mut m = m.borrow_mut();
            if m.0 != path {
                m.0 = path.to_string();
                m.1.clear();
            }
            m.1.insert(call, v);
        });
        v
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_arguments = cfg.int("allowedArguments", 3).max(0) as usize;
        self.ignore_methods = cfg.values_with_reason("ignoreMethods", &[]).iter().map(|(s, _)| Matcher::parse(s)).collect();
        self.ignore_arguments_matching_names = cfg.bool("ignoreArgumentsMatchingNames", false);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, call: u32, out: &mut Sink) {
        let f = cx.f;
        let n = value_args(f, call).count();
        if n <= self.allowed_arguments {
            return;
        }
        // Not visited when a call around it is reported.
        let mut p = f.tree.parent_of(call);
        while let Some(a) = p {
            if f.tree.k(a) == K::Call && self.verdict(cx, a) != Some(false) {
                return;
            }
            p = f.tree.parent_of(a);
        }
        if self.verdict(cx, call) == Some(true) {
            out.node(f, call, format!("This function call has {n} arguments. To call a function with more than {} arguments you should set the name of each argument.", self.allowed_arguments));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's options, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. Needs `GREENLIGHT_TEST_CLASSPATH`, as the fixture test does.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("named_arguments::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/NamedArguments");
        for (name, allowed) in [("allowed2", 0), ("matching", 0), ("ignore", 5)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["NamedArguments".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["NamedArguments"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
