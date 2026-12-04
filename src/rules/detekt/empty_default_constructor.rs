//! detekt `EmptyDefaultConstructor` (empty-blocks).
//!
//! detekt source: detekt-rules-empty-blocks/src/main/kotlin/dev/detekt/rules/emptyblocks/EmptyDefaultConstructor.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "EmptyDefaultConstructor",
    origin: Origin::Detekt,
    set: "empty-blocks",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::PrimaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `hasSuitableSignature`: no parameters, no annotations, public or no visibility.
        if value_params(f, n).next().is_some() {
            return;
        }
        if let Some(list) = tree.child(n, K::ModifierList) {
            if f.annotations(n).next().is_some() || !is_public(f, list) {
                return;
            }
        }
        // `isExpectedOrActualClass`: the class's own modifiers; an `actual constructor()` of a
        // class that is not `actual` does not count.
        let Some(class) = tree.parent_of(n) else { return };
        if tree.k(class) == K::Class && (f.has_modifier(class, Soft::Expect) || f.has_modifier(class, Soft::Actual)) {
            return;
        }
        // `isNotCalled`: no secondary constructor of the class delegates to `this()`.
        let called = members(f, class).any(|m| {
            tree.k(m) == K::SecondaryConstructor
                && tree.child(m, K::ConstructorDelegationCall).map_or(false, |call| f.first_tok(call).kind == T::This && value_args(f, call).next().is_none())
        });
        if called {
            return;
        }
        // detekt's `visitPrimaryConstructor` does not call super, so its visitor never descends
        // into a primary constructor: the constructor of a class declared inside another's
        // parameter list (in an object literal used as a default value, say) is never looked at.
        if tree.ancestor(n, &[K::PrimaryConstructor]).is_some() {
            return;
        }
        out.node(f, n, "An empty default constructor can be removed.");
    }
}

/// `visibilityModifierType()` is null or `public`. PSI looks the visibility keywords up in a
/// fixed order, not in source order, and takes the first it finds: `private` before `public`,
/// `public` before `internal` and `protected`. That only matters for code that does not compile,
/// with two of them on one constructor: `public private constructor()` is private,
/// `internal public constructor()` is public.
fn is_public(f: &KtFile, list: u32) -> bool {
    VISIBILITY_ORDER.iter().find(|&&m| f.modifier_list_has(list, m)).map_or(true, |&m| m == Soft::Public)
}

const VISIBILITY_ORDER: [Soft; 4] = [Soft::Private, Soft::Public, Soft::Internal, Soft::Protected];
