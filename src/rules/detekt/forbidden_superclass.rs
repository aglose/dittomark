//! detekt `ForbiddenSuperclass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenSuperclass.kt
//! Default options: {"parentClasses": []}

use super::forbidden_import::Glob;
use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenSuperclass",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

struct ForbiddenParent {
    original: String,
    glob: Glob,
    reason: Option<String>,
}

#[derive(Default)]
pub struct Rule {
    parents: Vec<ForbiddenParent>,
}

impl Rule {
    fn match_parent(&self, fq: &str) -> Option<&ForbiddenParent> {
        self.parents.iter().find(|p| p.glob.matches(fq))
    }

    fn report_parent(&self, f: &KtFile, n: u32, p: &ForbiddenParent, out: &mut Sink) {
        let msg = match &p.reason {
            Some(r) => format!("The parent class `{}` has been forbidden: {r}", p.original),
            None => format!("The parent class `{}` has been forbidden in the detekt config.", p.original),
        };
        if f.name_node(n).is_some() {
            out.name(f, n, msg);
        } else if f.tree.parent_of(n).map(|p| f.tree.k(p)) == Some(K::ObjectLiteral) {
            out.node(f, n, msg);
        } else {
            out.at(n, psi_start(f, n), msg);
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.parents = cfg
            .values_with_reason("parentClasses", &[])
            .into_iter()
            .filter_map(|(value, reason)| match Glob::new(&value) {
                Some(glob) => Some(ForbiddenParent { original: value, glob, reason }),
                None => {
                    cfg.invalid("parentClasses", format!("`{value}` is not a valid pattern"));
                    None
                }
            })
            .collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        if self.parents.is_empty() { &[] } else { &[K::Class, K::ObjectDeclaration] }
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.k(n) == K::Class && is_interface(f, n) {
            return;
        }
        let (direct, complete) = cx.node_supers(n);
        if !complete {
            return;
        }
        // Check direct supertypes first (plus implicit `kotlin.Any` when none are listed), then
        // transitive supertypes in linearization order, matching `symbol.superTypes + allSupertypes`.
        let mut direct_fqs: Vec<String> = Vec::new();
        for s in &direct {
            let Ty::Class { fq, .. } = s else { return };
            direct_fqs.push(fq.to_string());
        }
        if direct_fqs.is_empty() {
            direct_fqs.push("kotlin.Any".to_string());
        }
        for fq in &direct_fqs {
            if let Some(p) = self.match_parent(fq) {
                self.report_parent(f, n, p, out);
                return;
            }
        }
        for dfq in &direct_fqs {
            let lin = cx.lin(dfq);
            for item in lin.items.iter().skip(1) {
                let Some(fq) = crate::sem::ty::fq_of(item) else { return };
                if let Some(p) = self.match_parent(fq) {
                    self.report_parent(f, n, p, out);
                    return;
                }
            }
            if !lin.complete {
                return;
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
        let Some(classpath) = crate::test_support::classpath_file("forbidden_superclass::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ForbiddenSuperclass");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["ForbiddenSuperclass".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-active.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-active.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["ForbiddenSuperclass"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "active: both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
