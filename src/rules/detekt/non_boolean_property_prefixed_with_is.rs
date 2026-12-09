//! detekt `NonBooleanPropertyPrefixedWithIs` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/NonBooleanPropertyPrefixedWithIs.kt
//! Default options: {"allowSingleTypedGenerics": false}; off by default.
//!
//! A rule of the second pass. detekt visits every property and every constructor parameter that is
//! a `val` or `var` whose name starts with `is` followed by an upper-case letter, takes its type
//! (a function type is replaced by its return type), and reports it unless the type's class is
//! `kotlin.Boolean`, `java.lang.Boolean` or `java.util.concurrent.atomic.AtomicBoolean`. With
//! `allowSingleTypedGenerics` a class type with exactly one type argument whose class is one of
//! those is accepted too. A type without a class (a type parameter, an unresolved type) is
//! silently accepted; so is a platform type here, since the resolver cannot tell what detekt's
//! analysis sees of a flexible type.
//!
//! The finding is at the start of the declaration (`Entity.from`) and names the short name of the
//! type's class. The type is the declared type, else the initializer's, when the resolver knows it;
//! otherwise nothing is reported (a miss where detekt reports).

use crate::classpath::Null;
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NonBooleanPropertyPrefixedWithIs",
    origin: Origin::Detekt,
    set: "naming",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allow_single_typed_generics: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allow_single_typed_generics: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

const BOOLEAN_TYPES: &[&str] = &["kotlin.Boolean", "java.lang.Boolean", "java.util.concurrent.atomic.AtomicBoolean"];

fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_single_typed_generics = cfg.bool("allowSingleTypedGenerics", false);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Property, K::ValueParameter]
    }

    fn sem_node(&self, cx: &mut Sem, decl: u32, out: &mut Sink) {
        let f = cx.f;
        if f.tree.k(decl) == K::ValueParameter && f.own_token(decl, T::Val).is_none() && f.own_token(decl, T::Var).is_none() {
            return;
        }
        let Some(name) = f.name(decl) else { return };
        let name = String::from_utf8_lossy(unquote(name)).into_owned();
        let Some(rest) = name.strip_prefix("is") else { return };
        if !rest.chars().next().is_some_and(char::is_uppercase) {
            return;
        }
        let raw = match vararg_array(cx, decl) {
            Some(t) => t,
            None => super::boolean_property_naming::property_type(cx, decl),
        };
        let ty = match ty::fn_parts(&raw) {
            Some((_, _, ret)) => ret.clone(),
            None => raw,
        };
        let Ty::Class { fq, args, null: Null::NotNull | Null::Nullable, .. } = &ty else { return };
        if BOOLEAN_TYPES.contains(&&**fq) {
            return;
        }
        if self.allow_single_typed_generics && args.len() == 1 {
            if let Ty::Class { fq: arg, .. } = &args[0].ty {
                if BOOLEAN_TYPES.contains(&&**arg) {
                    return;
                }
            }
        }
        let short = fq.rsplit(|c| c == '.' || c == '$').next().unwrap_or(fq);
        out.at(decl, psi_start(f, decl), format!("Non-boolean properties shouldn't start with 'is' prefix. Actual type of {name}: {short}"));
    }
}

/// The type of a `vararg val` parameter: the array of its element type (`IntArray` for the
/// primitives, `Array` for the rest). `None` when the parameter is not a vararg.
fn vararg_array(cx: &mut Sem, param: u32) -> Option<Ty> {
    let f = cx.f;
    if f.tree.k(param) != K::ValueParameter || !f.has_modifier(param, Soft::Vararg) {
        return None;
    }
    let element = f.tree.child(param, K::TypeReference).map(|t| cx.type_of_ref(t)).unwrap_or(Ty::Unknown);
    let Ty::Class { fq, null, .. } = &element else { return Some(Ty::Unknown) };
    let array = match (&**fq, null) {
        ("kotlin.Boolean", Null::NotNull) => "kotlin.BooleanArray",
        ("kotlin.Byte", Null::NotNull) => "kotlin.ByteArray",
        ("kotlin.Short", Null::NotNull) => "kotlin.ShortArray",
        ("kotlin.Int", Null::NotNull) => "kotlin.IntArray",
        ("kotlin.Long", Null::NotNull) => "kotlin.LongArray",
        ("kotlin.Char", Null::NotNull) => "kotlin.CharArray",
        ("kotlin.Float", Null::NotNull) => "kotlin.FloatArray",
        ("kotlin.Double", Null::NotNull) => "kotlin.DoubleArray",
        (_, Null::Platform) => return Some(Ty::Unknown),
        _ => "kotlin.Array",
    };
    Some(ty::cls(array))
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// `allowSingleTypedGenerics`, over the rule's fixture: `config-generics.yml` beside the real
    /// tool's `expected-generics.xml`. (The fixture test of every type rule runs the default
    /// options.) Needs `GREENLIGHT_TEST_CLASSPATH` with kotlinx-coroutines, as that test does.
    #[test]
    fn single_typed_generics_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("non_boolean_property_prefixed_with_is::single_typed_generics_never_over_report") else { return };
        let text = std::fs::read_to_string(&classpath).unwrap_or_default();
        if !text.contains("kotlinx-coroutines") {
            crate::test_support::skipped("non_boolean_property_prefixed_with_is::single_typed_generics_never_over_report", "the classpath has no kotlinx-coroutines", true);
            return;
        }
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/NonBooleanPropertyPrefixedWithIs");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["NonBooleanPropertyPrefixedWithIs".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-generics.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-generics.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["NonBooleanPropertyPrefixedWithIs"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= 5, "both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
