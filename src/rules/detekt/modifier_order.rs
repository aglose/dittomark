//! detekt `ModifierOrder` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ModifierOrder.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ModifierOrder",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// A modifier keyword's place in detekt's `order` array, or -1 for a `KtModifierKeywordToken`
/// the array does not list (`in`, `out`, `reified`, `noinline`, `crossinline`): `indexOf` gives
/// those -1, so they sort before everything else. `None` for a token that is no modifier keyword.
fn rank(t: Tok) -> Option<i8> {
    Some(match t.kind {
        T::Fun => 20,
        T::In => -1,
        T::Ident => match t.soft() {
            Soft::Public => 0,
            Soft::Protected => 1,
            Soft::Private => 2,
            Soft::Internal => 3,
            Soft::Expect => 4,
            Soft::Actual => 5,
            Soft::Final => 6,
            Soft::Open => 7,
            Soft::Abstract => 8,
            Soft::Sealed => 9,
            Soft::Const => 10,
            Soft::External => 11,
            Soft::Override => 12,
            Soft::Lateinit => 13,
            Soft::Tailrec => 14,
            Soft::Vararg => 15,
            Soft::Suspend => 16,
            Soft::Inner => 17,
            Soft::Enum => 18,
            Soft::Annotation => 19,
            Soft::Companion => 21,
            Soft::Inline => 22,
            Soft::Value => 23,
            Soft::Infix => 24,
            Soft::Operator => 25,
            Soft::Data => 26,
            s if s.is_modifier() => -1,
            _ => return None,
        },
        _ => return None,
    })
}

/// Calls `each` with every modifier keyword of a modifier list: its own tokens, not those of the
/// annotations and context receivers inside it.
fn modifiers(f: &KtFile, list: u32, mut each: impl FnMut(i8, u32)) {
    let tree = f.tree;
    let mut t = tree.tok_start[list as usize];
    let end = tree.tok_end[list as usize];
    let mut kids = tree.children(list);
    let mut next_kid = kids.next();
    while t < end {
        if let Some(kid) = next_kid {
            if t >= tree.tok_start[kid as usize] {
                t = tree.tok_end[kid as usize].max(t + 1);
                next_kid = kids.next();
                continue;
            }
        }
        if let Some(r) = rank(f.tok(t)) {
            each(r, t);
        }
        t += 1;
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ModifierList]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // The list is in order when no keyword ranks below the one before it: the sort is
        // stable, so only then does sorting leave it as it is.
        let mut prev = i8::MIN;
        let mut sorted = true;
        modifiers(f, n, |r, _| {
            if r < prev {
                sorted = false;
            }
            prev = r;
        });
        if sorted {
            return;
        }
        let mut found: Vec<(i8, u32)> = Vec::new();
        modifiers(f, n, |r, t| found.push((r, t)));
        found.sort_by_key(|&(r, _)| r);
        let mut msg = String::from("Modifier order should be:");
        for (_, t) in found {
            msg.push(' ');
            msg.push_str(std::str::from_utf8(f.tok_text(t)).unwrap_or(""));
        }
        out.node(f, n, msg);
    }
}
