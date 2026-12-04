//! detekt `ThrowingNewInstanceOfSameException` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ThrowingNewInstanceOfSameException.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ThrowingNewInstanceOfSameException",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "Avoid catch blocks that rethrow a caught exception wrapped inside a new instance of the same exception.";

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Catch]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(body) = tree.child(n, K::Block) else { return };
        // `catchParameter`: the parameter, if there is exactly one.
        let Some(list) = tree.child(n, K::ValueParameterList) else { return };
        let mut params = tree.children(list).filter(|&p| tree.k(p) == K::ValueParameter);
        let (Some(param), None) = (params.next(), params.next()) else { return };
        let (Some(name), Some(ty)) = (f.name(param), tree.child(param, K::TypeReference)) else { return };
        let ty = f.text(ty);

        // The first `throw Type(name)` in the body: the call's callee is the caught type as
        // written, and its only argument (a trailing lambda is an argument) is the parameter.
        let throw = tree.descendants(body).find(|&t| {
            if tree.k(t) != K::Throw {
                return false;
            }
            let Some(call) = tree.first_child(t).filter(|&c| tree.k(c) == K::Call) else { return false };
            if tree.first_child(call).map(|c| f.text(c)) != Some(ty) {
                return false;
            }
            let (mut count, mut first) = (0, None);
            for c in tree.children(call) {
                match tree.k(c) {
                    K::ValueArgumentList => {
                        for a in tree.children(c).filter(|&a| tree.k(a) == K::ValueArgument) {
                            count += 1;
                            first = first.or(Some(a));
                        }
                    }
                    K::LambdaArgument => {
                        count += 1;
                        first = first.or(Some(c));
                    }
                    _ => {}
                }
            }
            count == 1 && first.map(|a| f.text(a)) == Some(name)
        });
        let Some(throw) = throw else { return };
        // Quirk: `visitCatchSection` does not call `super`, so a try/catch inside a catch clause
        // is never visited: only the outermost catch clause is checked (and it finds a `throw`
        // of a nested one only if that names the outer type and parameter).
        if strict_parent(f, n, K::Catch).is_some() {
            return;
        }
        out.node(f, throw, MSG);
    }
}
