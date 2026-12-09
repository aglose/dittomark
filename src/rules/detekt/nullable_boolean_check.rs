//! detekt `NullableBooleanCheck` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/NullableBooleanCheck.kt
//! Default options: {"onlyConditionals": true}

use crate::rules::prelude::*;
use crate::sem::flow::Nn;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NullableBooleanCheck",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    only_conditionals: bool,
}

impl Default for Rule {
    fn default() -> Self {
        let mut r = Self { only_conditionals: true };
        r.configure(&RuleConfig::empty());
        r
    }
}

fn is_used_in_condition(f: &KtFile, expr: u32) -> bool {
    let mut cur = expr;
    while let Some(p) = f.tree.parent_of(cur) {
        match f.tree.k(p) {
            K::Condition => return true,
            K::If | K::While | K::DoWhile => return false,
            K::When => return f.tree.k(cur) != K::WhenEntry,
            K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern => return true,
            K::Fun | K::FunctionLiteral | K::Property => return false,
            _ => cur = p,
        }
    }
    false
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.only_conditionals = cfg.bool("onlyConditionals", true);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.op_kind(n) != T::Elvis {
            return;
        }
        let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
        let (Some(left), Some(right)) = (kids.next(), kids.next()) else { return };
        if f.tree.k(right) != K::BoolConst {
            return;
        }
        if self.only_conditionals && !is_used_in_condition(f, n) {
            return;
        }
        let ft = cx.flow_type(left);
        if ft.nn != Nn::Nullable || !matches!(&ft.ty, Ty::Class { fq, .. } if &**fq == "kotlin.Boolean") {
            return;
        }
        let rec = if f.text(right) == b"true" { "`!= false` rather than `?: true`" } else { "`== true` rather than `?: false`" };
        out.node(f, n, format!("The nullable boolean check `{}` should use {rec}", f.text_str(n)));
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
            assert!(!required, "NullableBooleanCheck: GREENLIGHT_TEST_CLASSPATH is required");
            return;
        };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/NullableBooleanCheck");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["NullableBooleanCheck".into()];
        cfg.lint_enabled = false;
        cfg.detekt_all_rules = true;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-all.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.exclude.push("expected.xml".into());
        cfg.exclude.push("expected-all.xml".into());
        cfg.read_classpath_file(Path::new(&cp));
        let engine = Engine::new(cfg);
        let run = engine.run();
        let expected = oracle::read_detekt(&dir.join("expected-all.xml"), &dir).unwrap();
        let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
        let table = oracle::compare(&run, &expected, &active, false);
        let p = &table["NullableBooleanCheck"];
        assert_eq!((p.extra, p.missed, p.same_col, p.same_msg), (0, 0, p.both, p.both), "extra={:?} missed={:?} msg={:?}", p.extra_examples, p.missed_examples, p.msg_examples);
    }
}
