//! detekt `ForEachOnRange` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/ForEachOnRange.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForEachOnRange",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_range_name(name: &[u8]) -> bool {
    matches!(name, b".." | b"rangeTo" | b"downTo" | b"until" | b"..<")
}

/// detekt's `isRangeOperatorsChainCall`: the expression is a range operation (`a..b`,
/// `a until b`, `a.downTo(b)`), or something applied to one, as an infix call's left side or a
/// dot call's receiver, parentheses aside.
fn is_range_operators_chain_call(f: &KtFile, mut e: u32) -> bool {
    let tree = f.tree;
    loop {
        match tree.k(e) {
            K::Binary => {
                if is_range_name(f.op_text(e)) {
                    return true;
                }
            }
            K::DotQualified => {
                let selector = qualified_parts(f, e).map(|(_, s)| s);
                if let Some(s) = selector.filter(|&s| tree.k(s) == K::Call) {
                    if tree.first_child(s).map_or(false, |c| is_range_name(f.text(c))) {
                        return true;
                    }
                }
            }
            _ => return false,
        }
        // Binary: its left side; dot call: its receiver.
        let Some(first) = tree.first_child(e) else { return false };
        e = deparenthesize(f, first);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(callee) = tree.first_child(n) else { return };
        if tree.k(callee) != K::NameRef || f.text(callee) != b"forEach" {
            return;
        }
        // `getReceiverExpression()` of the callee: the call is the selector of `a.forEach {}` or
        // `a?.forEach {}`.
        let Some(parent) = tree.parent_of(n) else { return };
        if !matches!(tree.k(parent), K::DotQualified | K::SafeQualified) {
            return;
        }
        let Some(receiver) = tree.first_child(parent).filter(|&r| r != n) else { return };
        let for_expression = deparenthesize(f, receiver);
        if is_range_operators_chain_call(f, for_expression) {
            out.node(f, for_expression, "Using the forEach method on ranges has a heavy performance cost. Prefer using simple for loops.");
        }
    }
}
