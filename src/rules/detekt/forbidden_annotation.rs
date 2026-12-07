//! detekt `ForbiddenAnnotation` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenAnnotation.kt
//! Default options: {"annotations": [java.lang.SuppressWarnings, java.lang.Deprecated, java.lang.annotation.Documented, java.lang.annotation.Target, java.lang.annotation.Retention, java.lang.annotation.Repeatable]}

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenAnnotation",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_ANNOTATIONS: &[(&str, Option<&str>)] = &[
    ("java.lang.SuppressWarnings", Some("it is a java annotation. Use `Suppress` instead.")),
    ("java.lang.Deprecated", Some("it is a java annotation. Use `kotlin.Deprecated` instead.")),
    ("java.lang.annotation.Documented", Some("it is a java annotation. Use `kotlin.annotation.MustBeDocumented` instead.")),
    ("java.lang.annotation.Target", Some("it is a java annotation. Use `kotlin.annotation.Target` instead.")),
    ("java.lang.annotation.Retention", Some("it is a java annotation. Use `kotlin.annotation.Retention` instead.")),
    ("java.lang.annotation.Repeatable", Some("it is a java annotation. Use `kotlin.annotation.Repeatable` instead.")),
];

#[derive(Default)]
pub struct Rule {
    annotations: HashMap<String, Option<String>>,
}

impl Rule {
    fn check_fq(&self, f: &KtFile, elem: u32, fq: &str, out: &mut Sink) {
        let Some(reason) = self.annotations.get(fq) else { return };
        let msg = match reason {
            Some(r) => format!("The annotation `{fq}` has been forbidden: {r}"),
            None => format!("The annotation `{fq}` has been forbidden in the detekt config."),
        };
        out.node(f, elem, msg);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.annotations = cfg.values_with_reason("annotations", DEFAULT_ANNOTATIONS).into_iter().collect();
    }

    fn wants_sem_file(&self) -> bool {
        !self.annotations.is_empty()
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        for n in 0..f.tree.len() as u32 {
            let k = f.tree.k(n);
            if k == K::AnnotationEntry {
                let Some(tr) = f.tree.child(n, K::TypeReference) else { continue };
                if let Ty::Class { fq, .. } = cx.type_of_ref(tr) {
                    self.check_fq(f, n, &fq, out);
                }
            } else if is_expression(k) && k != K::Fun {
                if strict_parent(f, n, K::ImportDirective).is_some()
                    || strict_parent(f, n, K::PackageDirective).is_some()
                    || strict_parent(f, n, K::TypeReference).is_some()
                    || strict_parent(f, n, K::LabelQualifier).is_some()
                    || strict_parent(f, n, K::ValueArgumentName).is_some()
                {
                    continue;
                }
                if k == K::NameRef {
                    if let Some(p) = f.tree.parent_of(n) {
                        match f.tree.k(p) {
                            K::Call if f.tree.first_child(p) == Some(n) => continue,
                            K::DotQualified | K::SafeQualified if f.tree.first_child(p) == Some(n) => continue,
                            K::ClassLiteral | K::CallableRef if f.tree.first_child(p) == Some(n) => continue,
                            _ => {}
                        }
                    }
                }
                if let Ty::Class { fq, .. } = cx.type_of(n) {
                    if self.annotations.contains_key(&*fq) {
                        self.check_fq(f, n, &fq, out);
                    }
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
        let Some(classpath) = crate::test_support::classpath_file("forbidden_annotation::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ForbiddenAnnotation");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["ForbiddenAnnotation".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-active.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-active.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["ForbiddenAnnotation"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "active: both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
