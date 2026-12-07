//! detekt `ForbiddenOptIn` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenOptIn.kt
//! Default options: {"markerClasses": []}

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenOptIn",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule {
    markers: HashMap<String, Option<String>>,
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.markers = cfg.values_with_reason("markerClasses", &[]).into_iter().collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        if self.markers.is_empty() { &[] } else { &[K::AnnotationEntry] }
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(tr) = f.tree.child(n, K::TypeReference) else { return };
        let Ty::Class { fq, .. } = cx.type_of_ref(tr) else { return };
        if &*fq != "kotlin.OptIn" {
            return;
        }
        // detekt checks `valueArguments` whose expression is `KtClassLiteralExpression` with a
        // simple `KtNameReferenceExpression` receiver, comparing `referencedName` against `markerClasses`.
        let mut seen: Vec<&str> = Vec::new();
        for arg in value_args(f, n) {
            let Some(expr) = arg_expression(f, arg) else { continue };
            if f.tree.k(expr) != K::ClassLiteral {
                continue;
            }
            let Some(recv) = f.tree.first_child(expr).filter(|&c| f.tree.k(c) == K::NameRef) else { continue };
            let name = f.text_str(recv).trim_matches('`');
            if !seen.contains(&name) {
                seen.push(name);
            }
        }
        for name in seen {
            let Some(reason) = self.markers.get(name) else { continue };
            let msg = match reason {
                Some(r) => format!("The opt-in `{name}` has been forbidden: {r}"),
                None => format!("The opt-in `{name}` has been forbidden in the detekt config."),
            };
            out.node(f, n, msg);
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
        let Some(classpath) = crate::test_support::classpath_file("forbidden_opt_in::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ForbiddenOptIn");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["ForbiddenOptIn".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-active.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-active.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["ForbiddenOptIn"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "active: both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
