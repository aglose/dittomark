//! detekt `ExitOutsideMain` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/ExitOutsideMain.kt
//! Default options: {}
//!
//! A rule of the second pass. Reports calls to `kotlin.system.exitProcess`,
//! `java.lang.System.exit`, `java.lang.Runtime.exit`, or `java.lang.Runtime.halt` whose nearest
//! enclosing `KtNamedFunction` is not a `main` function.

use crate::rules::prelude::*;
use crate::sem::name_b;
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExitOutsideMain",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_public_not_overridden(f: &KtFile, fun: u32) -> bool {
    !f.has_modifier(fun, Soft::Private) && !f.has_modifier(fun, Soft::Protected) && !f.has_modifier(fun, Soft::Internal) && !f.has_modifier(fun, Soft::Override)
}

fn has_main_parameter(f: &KtFile, fun: u32) -> bool {
    let params: Vec<u32> = value_params(f, fun).collect();
    if params.is_empty() {
        return true;
    }
    if params.len() != 1 {
        return false;
    }
    let p = params[0];
    let tr = f.tree.child(p, K::TypeReference).map(|t| f.text_str(t));
    tr == Some("Array<String>") || (f.has_modifier(p, Soft::Vararg) && tr == Some("String"))
}

fn is_main_inside_object(f: &KtFile, fun: u32) -> bool {
    let Some(body) = f.tree.parent_of(fun).filter(|&p| f.tree.k(p) == K::ClassBody) else { return false };
    let Some(obj) = f.tree.parent_of(body).filter(|&p| f.tree.k(p) == K::ObjectDeclaration) else { return false };
    let _ = obj;
    f.annotations(fun).any(|a| {
        f.tree
            .child(a, K::TypeReference)
            .is_some_and(|tr| matches!(f.text(tr), b"JvmStatic" | b"kotlin.jvm.JvmStatic"))
    })
}

fn is_main_function(f: &KtFile, fun: u32) -> bool {
    f.name(fun).is_some_and(|n| name_b(n) == b"main")
        && is_public_not_overridden(f, fun)
        && has_main_parameter(f, fun)
        && (is_top_level(f, fun) || is_main_inside_object(f, fun))
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if !matches!(callee_name(f, n).map(name_b), Some(b"exitProcess" | b"exit" | b"halt")) {
            return;
        }
        if f.tree.ancestor(n, &[K::Fun]).is_some_and(|fun| is_main_function(f, fun)) {
            return;
        }
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() {
            return;
        }
        let is_exit = cands.iter().all(|c| {
            c.sig.kind == SigKind::Fun
                && matches!(
                    (&*c.sig.owner, &*c.sig.name, c.sig.member),
                    ("kotlin.system", "exitProcess", false)
                        | ("java.lang.System", "exit", true)
                        | ("java.lang.Runtime", "exit", true)
                        | ("java.lang.Runtime", "halt", true)
                )
        });
        if is_exit {
            out.node(f, n, "Do not directly exit the process outside the `main` function. Throw an exception instead.");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::rules::{detekt, Origin};

    #[test]
    fn nine_potential_bugs_rules_are_registered_and_opt_in() {
        let ids = [
            "CastNullableToNonNullableType",
            "CastToNullableType",
            "ElseCaseInsteadOfExhaustiveWhen",
            "ExitOutsideMain",
            "IgnoredJavaDefaultMethod",
            "NullCheckOnMutableProperty",
            "NullableToStringCall",
            "PropertyUsedBeforeDeclaration",
            "UnnecessaryNotNullCheck",
        ];
        let known = detekt::known();
        for id in ids {
            let (meta, _) = known.iter().find(|(m, _)| m.id == id).unwrap_or_else(|| panic!("{id} missing from detekt::known()"));
            assert_eq!(meta.origin, Origin::Detekt, "{id}");
            assert_eq!(meta.set, "potential-bugs", "{id}");
            assert!(!meta.default_active, "{id} should be opt-in by default");
        }
    }
}
