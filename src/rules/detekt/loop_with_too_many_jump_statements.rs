//! detekt `LoopWithTooManyJumpStatements` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/LoopWithTooManyJumpStatements.kt
//! Default options: {"maxJumpCount": 1}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LoopWithTooManyJumpStatements",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const MESSAGE: &str = "The loop contains more than one break or continue statement. The code should be refactored to increase readability.";

pub struct Rule {
    max_jump_count: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { max_jump_count: 1 };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max_jump_count = cfg.int("maxJumpCount", 1);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::For, K::While, K::DoWhile]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // Only the body is searched: a jump in the loop's own condition does not count. A loop
        // without one (`do while (c)`) counts zero jumps, which a negative `maxJumpCount` still
        // reports.
        // Every `break` and `continue` in the body, whatever it is nested in (a lambda, a local
        // function) and whatever its label, except that detekt's visitor does not enter a nested
        // loop at all: not its body, and not its condition or range either.
        let mut count = 0i64;
        let (mut i, end) = match tree.child(n, K::Body) {
            Some(body) => (body + 1, tree.end[body as usize]),
            None => (0, 0),
        };
        while i < end {
            match tree.k(i) {
                K::For | K::While | K::DoWhile => {
                    i = tree.end[i as usize];
                    continue;
                }
                K::Break | K::Continue => count += 1,
                _ => {}
            }
            i += 1;
        }
        if count > self.max_jump_count {
            // At the `for` / `while` / `do` keyword, the loop's first token.
            out.node(f, n, MESSAGE);
            let k = f.first_tok(n);
            out.sig_span(k.start, k.end);
        }
    }
}
