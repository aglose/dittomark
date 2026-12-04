//! detekt `InvalidRange` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/InvalidRange.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "InvalidRange",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// Kotlin's `String.toIntOrNull()` on the text of an integer literal: decimal digits only (no
/// `0x`, `_`, `L` or `u`), within `Int`.
fn to_int(text: &[u8]) -> Option<i32> {
    let mut v: i64 = 0;
    for &c in text {
        if !c.is_ascii_digit() {
            return None;
        }
        v = v * 10 + (c - b'0') as i64;
        if v > i32::MAX as i64 {
            return None;
        }
    }
    Some(v as i32)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let mut kids = tree.children(n);
        let (Some(left), Some(op), Some(right)) = (kids.next(), kids.next(), kids.next()) else { return };
        // Both sides are literals: `-1`, `(2)` or a constant's name are not.
        if tree.k(left) != K::IntConst || tree.k(right) != K::IntConst || tree.k(op) != K::OperationRef {
            return;
        }
        let (Some(lower), Some(upper)) = (to_int(f.text(left)), to_int(f.text(right))) else { return };
        let invalid = match f.text(op) {
            b".." => lower > upper,
            b"downTo" => lower < upper,
            b"until" | b"..<" => lower >= upper,
            _ => false,
        };
        if invalid {
            out.node(f, n, "This loop will never be executed due to its expression.");
        }
    }
}
