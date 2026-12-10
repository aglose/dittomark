//! detekt `DoubleMutabilityForCollection` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/DoubleMutabilityForCollection.kt
//! Default options: {"mutableTypes": [MutableList, MutableMap, MutableSet, java.util.ArrayList,
//! LinkedHashSet, HashSet, LinkedHashMap, HashMap]}
//!
//! A rule of the second pass. detekt reports a `var` property (top-level, member or local) whose
//! type's class is one of `mutableTypes`: `property.returnType.symbol?.classId`. That is the
//! declared type, else the type inferred from the initializer, with type aliases expanded
//! (`ArrayList` is `java.util.ArrayList`). Only the class is compared: a subclass, a nullable
//! type of the class and any type arguments do not matter, a type parameter has no class.
//!
//! The type comes from the resolver (`Sem::local_type`). It reports only when that type is a
//! class known for certain:
//!
//! - unknown (inference the resolver does not do, a delegate without a declared type): silent;
//! - a platform type (a Java method's result, `T!`): silent. detekt's `symbol` is that of a class
//!   type only, and a flexible type is none.

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty};
use crate::sem::{Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DoubleMutabilityForCollection",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["DoubleMutability"],
};

const DEFAULT_TYPES: &[&str] = &[
    "kotlin.collections.MutableList",
    "kotlin.collections.MutableMap",
    "kotlin.collections.MutableSet",
    "java.util.ArrayList",
    "java.util.LinkedHashSet",
    "java.util.HashSet",
    "java.util.LinkedHashMap",
    "java.util.HashMap",
];

pub struct Rule {
    mutable_types: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { mutable_types: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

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
        self.mutable_types = cfg.list("mutableTypes", DEFAULT_TYPES);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn sem_node(&self, cx: &mut Sem, prop: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(var) = f.own_token(prop, T::Var) else { return };
        let Some(name) = f.name(prop) else { return };
        let fq = match cx.local_type(Local::Var(prop)) {
            Ty::Class { fq, null: Null::NotNull | Null::Nullable, flex_mut: false, .. } => fq,
            _ => return,
        };
        if !self.mutable_types.iter().any(|t| **t == *fq) {
            return;
        }
        // `Entity.from(valOrVarKeyword, property)`: reported at the keyword, named in a baseline by
        // the property (its whole text, the doc comment included).
        out.at(
            prop,
            f.tok(var).start,
            format!(
                "Variable {} is declared as `var` with a mutable type {}. Consider using `val` or an immutable collection or value type",
                String::from_utf8_lossy(unquote(name)),
                fq
            ),
        );
    }
}
