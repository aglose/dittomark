//! detekt `ThrowsCount` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ThrowsCount.kt
//! Default options: {"max": 2, "excludeGuardClauses": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ThrowsCount",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max: i64,
    exclude_guard_clauses: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { max: 2, exclude_guard_clauses: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max = cfg.int("max", 2);
        self.exclude_guard_clauses = cfg.bool("excludeGuardClauses", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, fun: u32, out: &mut Sink) {
        let tree = f.tree;
        // Only a block body has statements: `fun f() = throw …` counts nothing.
        let Some(block) = body_block(f, fun) else { return };
        let end = tree.end[block as usize];
        let mut n = if self.exclude_guard_clauses { super::return_count::skip_guard_clauses(f, block, K::Throw) } else { block + 1 };
        let mut count: i64 = 0;
        while n < end {
            match tree.k(n) {
                // A `throw` belongs to the nearest enclosing `KtNamedFunction` (a named or an
                // anonymous `fun`), so nested ones are skipped whole. Lambdas, accessors and
                // initializers of local classes are not functions: their throws count here.
                K::Fun => {
                    n = tree.end[n as usize];
                    continue;
                }
                K::Throw => count += 1,
                _ => {}
            }
            n += 1;
        }
        if count > self.max {
            // `nameAsSafeName`: an anonymous function is `<no name provided>`.
            let name = f.name(fun).map_or("<no name provided>".into(), String::from_utf8_lossy);
            out.at(
                fun,
                super::return_count::name_offset(f, fun),
                format!("Too many throw statements in the function {name}. The maximum number of allowed throw statements is {}.", self.max),
            );
        }
    }
}
