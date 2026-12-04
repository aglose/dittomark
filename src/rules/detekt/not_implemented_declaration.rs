//! detekt `NotImplementedDeclaration` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/NotImplementedDeclaration.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NotImplementedDeclaration",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MSG: &str = "The NotImplementedDeclaration should only be used when a method stub is necessary. \
This defers the development of the functionality of this function. \
Hence, the `NotImplementedDeclaration` should only serve as a temporary declaration. \
Before releasing, this type of declaration should be removed.";

/// The text of `KtElement.getCalleeExpressionIfAny()`: through parentheses, labels and
/// annotations, a name is its own callee, a call has its callee, a qualified expression has its
/// selector's, and a binary or unary expression has its operator (so `a NotImplementedError b`,
/// an infix call, has the callee `NotImplementedError`).
fn callee_text_if_any<'a>(f: &KtFile<'a>, mut n: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    loop {
        n = deparenthesize(f, n);
        return match tree.k(n) {
            K::NameRef => Some(f.text(n)),
            K::Call => tree.first_child(n).map(|c| f.text(c)),
            K::DotQualified | K::SafeQualified => match qualified_parts(f, n) {
                Some((_, selector)) => {
                    n = selector;
                    continue;
                }
                None => None,
            },
            K::Binary | K::Prefix | K::Postfix | K::BinaryWithType | K::IsExpr => tree.child(n, K::OperationRef).map(|o| f.text(o)),
            _ => None,
        };
    }
}

/// Quirk: neither `visitThrowExpression` nor `visitCallExpression` calls `super`, so detekt's
/// visitor never descends into a `throw` or into a call: a `TODO()` in a call's arguments or in a
/// lambda passed to a call (`run { TODO() }`), or anywhere under a `throw`, is never looked at.
fn visited(f: &KtFile, n: u32) -> bool {
    f.tree.ancestor(n, &[K::Call, K::Throw]).is_none()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Throw, K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(first) = tree.first_child(n) else { return };
        if tree.k(n) == K::Throw {
            if callee_text_if_any(f, first) == Some(b"NotImplementedError") && visited(f, n) {
                out.node(f, n, MSG);
            }
        } else if f.text(first) == b"TODO" {
            // `valueArguments` are the ones in parentheses and the trailing lambdas.
            let mut args = 0;
            for c in tree.children(n) {
                match tree.k(c) {
                    K::ValueArgumentList => args += tree.children(c).filter(|&a| tree.k(a) == K::ValueArgument).count(),
                    K::LambdaArgument => args += 1,
                    _ => {}
                }
            }
            if args <= 1 && visited(f, n) {
                out.node(f, n, MSG);
            }
        }
    }
}
