//! detekt `ObjectExtendsThrowable` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ObjectExtendsThrowable.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every object declaration (companion objects and
//! `data object`s too, object expressions not) and reports it when one of the supertypes the
//! declaration names is a subtype of `kotlin.Throwable`. The one question for the resolver is
//! that, answered yes or no for each supertype; a supertype that did not resolve (an unknown
//! class, a name a local classifier may mean) is not a yes, and the rule says nothing for it.

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ObjectExtendsThrowable",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const THROWABLE: &str = "kotlin.Throwable";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        // An object expression (`isObjectLiteral()`) is no declaration for this rule.
        if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
            return;
        }
        let (supers, _) = cx.node_supers(n);
        let throwable = supers.iter().any(|s| matches!(s, Ty::Class { .. }) && matches!(cx.as_super(s, THROWABLE), Ok(Some(_))));
        if !throwable {
            return;
        }
        // `nameAsSafeName`: a companion object without a name is called `Companion`.
        let name = match f.name(n) {
            Some(b) => String::from_utf8_lossy(b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)).into_owned(),
            None => "Companion".to_string(),
        };
        out.at(n, psi_start(f, n), format!("{name} should be a class instead of an object because it is a subtype of Throwable."));
    }
}
