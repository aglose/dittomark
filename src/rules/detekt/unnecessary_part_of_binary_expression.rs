//! detekt `UnnecessaryPartOfBinaryExpression` (performance).
//!
//! detekt source: detekt-rules-performance/src/main/kotlin/dev/detekt/rules/performance/UnnecessaryPartOfBinaryExpression.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryPartOfBinaryExpression",
    origin: Origin::Detekt,
    set: "performance",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// The operands of a chain of one operator (`a || b || c`), in order. Chains are short, so they
/// live on the stack; a longer one spills to the heap.
struct Operands {
    inline: [u32; 16],
    len: usize,
    spill: Vec<u32>,
}

impl Operands {
    fn push(&mut self, n: u32) {
        if self.len < self.inline.len() {
            self.inline[self.len] = n;
        } else {
            self.spill.push(n);
        }
        self.len += 1;
    }

    fn get(&self, i: usize) -> u32 {
        if i < self.inline.len() {
            self.inline[i]
        } else {
            self.spill[i - self.inline.len()]
        }
    }
}

/// detekt's `expressions(operator)`: a binary expression of the same operator is split into its
/// sides, anything else (one in parentheses included) is an operand.
fn collect(f: &KtFile, e: u32, op: T, out: &mut Operands) {
    let tree = f.tree;
    if tree.k(e) == K::Binary && f.op_kind(e) == op {
        for c in tree.children(e) {
            if tree.k(c) != K::OperationRef {
                collect(f, c, op, out);
            }
        }
    } else {
        out.push(e);
    }
}

/// What Java's `\s` matches.
#[inline]
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}

/// Whether two texts are equal once their whitespace is removed
/// (`text.replace("\\s".toRegex(), "")`).
fn same_without_spaces(a: &[u8], b: &[u8]) -> bool {
    let mut x = a.iter().copied().filter(|&c| !is_space(c));
    let mut y = b.iter().copied().filter(|&c| !is_space(c));
    loop {
        match (x.next(), y.next()) {
            (None, None) => return true,
            (p, q) if p != q => return false,
            _ => {}
        }
    }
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
        let op = f.op_kind(n);
        if op != T::OrOr && op != T::AndAnd {
            return;
        }
        // Only the top of a chain: a direct parent with the same operator covers this one.
        if tree.parent_of(n).map_or(false, |p| tree.k(p) == K::Binary && f.op_kind(p) == op) {
            return;
        }
        let mut operands = Operands { inline: [0; 16], len: 0, spill: Vec::new() };
        collect(f, n, op, &mut operands);
        for i in 1..operands.len {
            let text = f.text(operands.get(i));
            for j in 0..i {
                if same_without_spaces(text, f.text(operands.get(j))) {
                    out.node(f, n, "Detects unnecessary checks in binary expressions.");
                    return;
                }
            }
        }
    }
}
