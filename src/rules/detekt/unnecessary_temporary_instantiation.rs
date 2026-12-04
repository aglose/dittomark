//! detekt `UnnecessaryTemporaryInstantiation` (performance).
//!
//! detekt source: detekt-rules-performance/src/main/kotlin/dev/detekt/rules/performance/UnnecessaryTemporaryInstantiation.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryTemporaryInstantiation",
    origin: Origin::Detekt,
    set: "performance",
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
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(callee) = tree.first_child(n) else { return };
        if !matches!(f.text(callee), b"Boolean" | b"Byte" | b"Short" | b"Integer" | b"Long" | b"Float" | b"Double") {
            return;
        }

        // `expression.nextSibling?.nextSibling?.text == "toString()"`, over the compiler's tree,
        // where whitespace, comments and punctuation are siblings too. So the element right after
        // the call is skipped, whatever it is, and the one after that must read `toString()`:
        // `Integer(1).toString()` and `Integer(1)?.toString()` match, `Integer(1) .toString()`
        // does not (the space is the first sibling, the dot the second). Quirk: so do
        // `Integer(1);toString()` and a `toString()` statement on the line after `Integer(1)`,
        // where the skipped sibling is the semicolon or the line break.
        let Some(parent) = tree.parent_of(n) else { return };
        // The statements of a script are each wrapped in an initializer in the compiler's tree,
        // so there a call has no siblings; here they are the file's children.
        if tree.k(parent) == K::File {
            return;
        }
        let parent_end = tree.end[parent as usize];
        let next = tree.end[n as usize];
        if next >= parent_end {
            return;
        }
        let end = f.span(n).1;
        let (next_start, next_end) = f.span(next);
        let second = if next_start == end {
            // The first sibling is a node (an operator, as in `Integer(1)+toString()`).
            let second = tree.end[next as usize];
            if second >= parent_end || f.span(second).0 != next_end {
                return;
            }
            second
        } else {
            // The first sibling is a token, a run of whitespace or a comment; the next node must
            // start right where it ends.
            let t = tree.tok_end[n as usize];
            let first_end = if (t as usize) < f.toks().len() && f.tok(t).start == end {
                f.tok(t).end
            } else if matches!(f.src.get(end as usize), Some(b' ' | b'\t' | b'\n' | b'\r' | 0x0C)) {
                let rest = &f.src[end as usize..];
                end + rest.iter().take_while(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0C)).count() as u32
            } else {
                let comments = &f.lexed.comments;
                let i = comments.partition_point(|c| c.start < end);
                match comments.get(i) {
                    Some(c) if c.start == end => c.end,
                    _ => return,
                }
            };
            if next_start != first_end {
                return;
            }
            next
        };
        if f.text(second) != b"toString()" {
            return;
        }

        // Quirk: detekt's `visitCallExpression` does not call `super`, so it never descends into
        // a call: one inside another call's arguments or lambda (`println(Integer(1).toString())`)
        // is not visited and not reported.
        if tree.ancestor(n, &[K::Call]).is_some() {
            return;
        }
        out.node(f, n, "Avoid temporary objects when converting primitive types to `String`.");
    }
}
