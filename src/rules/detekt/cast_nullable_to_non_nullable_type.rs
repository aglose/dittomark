//! detekt `CastNullableToNonNullableType` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/CastNullableToNonNullableType.kt
//! Default options: {"ignorePlatformTypes": true}
//!
//! A rule of the second pass. Reports `expr as NonNullType` when the left operand is nullable
//! (or a platform type when `ignorePlatformTypes` is `false`), `expr` is not literally `null`,
//! and the target type is non-nullable.

use crate::rules::prelude::*;
use crate::sem::flow::{compiler_suppressed, Nn};
use crate::sem::name_str;
use crate::sem::ty::{Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CastNullableToNonNullableType",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_platform_types: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignore_platform_types: true };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Whether the type parameter `name` in scope of `at` has an explicit non-nullable upper bound.
fn type_param_is_non_null(cx: &mut Sem, at: u32, name: &str) -> bool {
    let f = cx.f;
    let mut cur = Some(at);
    while let Some(n) = cur {
        if matches!(f.tree.k(n), K::Fun | K::Class | K::Property | K::TypeAlias | K::ObjectDeclaration) {
            if let Some(list) = f.tree.child(n, K::TypeParameterList) {
                for tp in f.tree.children(list).filter(|&c| f.tree.k(c) == K::TypeParameter) {
                    if f.name(tp).is_some_and(|nm| name_str(nm) == name) {
                        let mut bounds: Vec<u32> = f.tree.children(tp).filter(|&c| f.tree.k(c) == K::TypeReference).collect();
                        if let Some(cl) = f.tree.child(n, K::TypeConstraintList) {
                            for tc in f.tree.children(cl).filter(|&c| f.tree.k(c) == K::TypeConstraint) {
                                if f.tree.child(tc, K::NameRef).is_some_and(|nr| name_str(f.text(nr)) == name) {
                                    if let Some(tr) = f.tree.child(tc, K::TypeReference) {
                                        bounds.push(tr);
                                    }
                                }
                            }
                        }
                        if bounds.is_empty() {
                            return false;
                        }
                        return bounds.into_iter().any(|b| matches!(cx.type_of_ref(b), Ty::Class { null: Null::NotNull, .. }));
                    }
                }
            }
        }
        cur = f.tree.parent_of(n);
    }
    false
}

fn target_is_non_nullable(cx: &mut Sem, right: u32) -> bool {
    match cx.type_of_ref(right) {
        Ty::Class { null: Null::NotNull, .. } => true,
        Ty::Param { name, null: Null::NotNull } => type_param_is_non_null(cx, right, &name),
        _ => false,
    }
}

/// Mirrors `dev.detekt.psi.TypeUtilsKt.isNullable(expr, !ignorePlatformTypes)`, returning `None`
/// when unknown so the caller stays silent.
fn expr_is_nullable(cx: &mut Sem, expr: u32, ignore_platform_types: bool) -> Option<bool> {
    let f = cx.f;
    if f.tree.k(expr) == K::SafeQualified {
        let recv = f.tree.first_child(expr)?;
        return match cx.flow_type(recv).nn {
            Nn::Nullable | Nn::Platform => Some(true),
            Nn::NotNull => {
                if compiler_suppressed(f, expr, "UNNECESSARY_SAFE_CALL") {
                    None
                } else {
                    Some(false)
                }
            }
            Nn::Unknown => None,
        };
    }
    match cx.flow_type(expr).nn {
        Nn::Nullable => Some(true),
        Nn::NotNull => Some(false),
        Nn::Platform => Some(!ignore_platform_types),
        Nn::Unknown => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_platform_types = cfg.bool("ignorePlatformTypes", true);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::BinaryWithType]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(op) = f.tree.child(n, K::OperationRef) else { return };
        if f.first_tok(op).kind != T::As {
            return;
        }
        let Some(left) = f.tree.first_child(n) else { return };
        if f.text(left) == b"null" {
            return;
        }
        let Some(right) = f.tree.child(n, K::TypeReference) else { return };
        if !target_is_non_nullable(cx, right) {
            return;
        }
        if expr_is_nullable(cx, left, self.ignore_platform_types) != Some(true) {
            return;
        }
        out.node(
            f,
            op,
            format!(
                "Use separate `null` assertion and type cast like ('({} ?: error(\"null assertion message\")) as {}') instead of '{}'.",
                f.text_str(left),
                f.text_str(right),
                f.text_str(n)
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("cast_nullable_to_non_nullable_type::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/CastNullableToNonNullableType");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["CastNullableToNonNullableType".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-platform.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-platform.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["CastNullableToNonNullableType"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "platform: both {} missed {} extra {} {:?} {:?}", p.both, p.missed, p.extra, p.missed_examples, p.extra_examples);
    }
}
