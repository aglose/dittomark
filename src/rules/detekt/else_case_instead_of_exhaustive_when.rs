//! detekt `ElseCaseInsteadOfExhaustiveWhen` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/ElseCaseInsteadOfExhaustiveWhen.kt
//! Default options: {"ignoredSubjectTypes": []}
//!
//! A rule of the second pass. Reports `when (subject)` that contains an `else` branch when the
//! subject type (nullable or non-nullable) is an enum class, a non-expect sealed class/interface,
//! or `Boolean`, unless its fully qualified name is in `ignoredSubjectTypes`.

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::Ty;
use crate::sem::{Cls, Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ElseCaseInsteadOfExhaustiveWhen",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignored_subject_types: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignored_subject_types: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

fn has_else_expression(f: &KtFile, when_node: u32) -> bool {
    f.tree.children(when_node).filter(|&c| f.tree.k(c) == K::WhenEntry).any(|entry| {
        let has_cond = f.tree.children(entry).any(|c| matches!(f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern));
        if has_cond {
            return false;
        }
        f.tree.last_child(entry).is_some_and(|last| f.tree.k(last) != K::WhenGuard)
    })
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignored_subject_types = cfg.list("ignoredSubjectTypes", &[]);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::When]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let subj_var = f.tree.child(n, K::Property);
        let subj_expr = f.tree.children(n).find(|&c| Some(c) != subj_var && is_expression(f.tree.k(c)));
        if subj_var.is_none() && subj_expr.is_none() {
            return;
        }
        if !has_else_expression(f, n) {
            return;
        }
        let ty = if let Some(v) = subj_var {
            cx.local_type(Local::Var(v))
        } else if let Some(e) = subj_expr {
            cx.flow_type(e).ty
        } else {
            return;
        };
        let Ty::Class { fq, .. } = ty else { return };
        if self.ignored_subject_types.iter().any(|s| s == &*fq) {
            return;
        }
        let subject_kind = if &*fq == "kotlin.Boolean" {
            "boolean"
        } else {
            match cx.class(&fq) {
                Some(Cls::Proj(id)) => {
                    let d = cx.w.decl(id);
                    if d.kind == DeclKind::EnumClass {
                        "enum class"
                    } else if d.flags & flag::SEALED != 0 && d.flags & flag::EXPECT == 0 {
                        "sealed class"
                    } else {
                        return;
                    }
                }
                Some(Cls::Lib(l)) => {
                    if l.kind == cp::ClassKind::EnumClass {
                        "enum class"
                    } else if l.flags & cp::class_flags::SEALED != 0 {
                        "sealed class"
                    } else {
                        return;
                    }
                }
                None => return,
            }
        };
        out.node(f, n, format!("When expression with {subject_kind} subject should not contain an `else` case."));
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("else_case_instead_of_exhaustive_when::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ElseCaseInsteadOfExhaustiveWhen");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["ElseCaseInsteadOfExhaustiveWhen".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-ignored.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-ignored.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["ElseCaseInsteadOfExhaustiveWhen"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "ignored: both {} missed {} extra {} {:?} {:?}", p.both, p.missed, p.extra, p.missed_examples, p.extra_examples);
    }
}
