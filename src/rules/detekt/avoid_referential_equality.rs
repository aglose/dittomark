//! detekt `AvoidReferentialEquality` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/AvoidReferentialEquality.kt
//! Default options: {"forbiddenTypePatterns": ["kotlin.String"]}
//!
//! A rule of the second pass. detekt visits every binary expression whose operator is `===` or
//! `!==` and asks the compiler for the class of the type of its LEFT operand (a nullable type is
//! its class too); when that class's fully qualified name matches one of the glob patterns, the
//! expression is reported. The one question for the resolver is that class, so an operand of a
//! type it cannot tell is not reported.

use crate::glob::glob_match;
use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "AvoidReferentialEquality",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    patterns: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { patterns: vec!["kotlin.String".to_string()] }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.patterns = cfg.list("forbiddenTypePatterns", &["kotlin.String"]);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if !matches!(f.op_kind(n), T::EqEqEq | T::ExclEqEq) {
            return;
        }
        let Some(left) = f.tree.first_child(n) else { return };
        let t = cx.type_of(left);
        // A platform type (`String!`) is a flexible type, which has no class for the compiler to name.
        let Ty::Class { fq, null, .. } = &t else { return };
        if *null == crate::sem::ty::Null::Platform {
            return;
        }
        if self.patterns.iter().any(|p| glob_match(p.as_bytes(), fq.as_bytes())) {
            out.node(f, n, "Checking referential equality may lead to unwanted results.");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's option, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. (The fixture test of every type rule runs the default options.)
    /// Needs `GREENLIGHT_TEST_CLASSPATH`, as that test does. Three misses with `*` (the default two and one more)
    /// (smart cast, destructuring, a type the resolver does not infer).
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("avoid_referential_equality::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/AvoidReferentialEquality");
        for (name, allowed) in [("star", 3), ("lists", 0)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["AvoidReferentialEquality".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["AvoidReferentialEquality"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
