//! detekt `CyclomaticComplexMethod` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/CyclomaticComplexMethod.kt
//! Default options: {"allowedComplexity": 14, "ignoreSingleWhenExpression": false, "ignoreSimpleWhenEntries": false, "ignoreNestingFunctions": false, "ignoreLocalFunctions": false, "nestingFunctions": ["also", "apply", "forEach", "isNotNull", "ifNull", "let", "run", "use", "with"]}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CyclomaticComplexMethod",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_complexity: i64,
    ignore_single_when_expression: bool,
    ignore_simple_when_entries: bool,
    ignore_nesting_functions: bool,
    ignore_local_functions: bool,
    nesting_functions: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule {
            allowed_complexity: 14,
            ignore_single_when_expression: false,
            ignore_simple_when_entries: false,
            ignore_nesting_functions: false,
            ignore_local_functions: false,
            nesting_functions: Vec::new(),
        };
        r.configure(&RuleConfig::empty());
        r
    }
}

impl Rule {
    /// detekt's `hasSingleWhenExpression(function.bodyExpression)`.
    fn has_single_when_expression(&self, f: &KtFile, fun: u32) -> bool {
        let tree = f.tree;
        let Some(body) = body_expression(f, fun) else { return false };
        match tree.k(body) {
            K::Block => {
                let mut statements = tree.children(body);
                let (Some(only), None) = (statements.next(), statements.next()) else { return false };
                match tree.k(only) {
                    K::When => true,
                    // `return when …`; a `return@label when …` too. Not through parentheses.
                    K::Return => tree.last_child(only).map_or(false, |e| tree.k(e) == K::When),
                    _ => false,
                }
            }
            K::When => true,
            _ => false,
        }
    }

    /// detekt's `CyclomaticComplexity.calculate(function)`.
    fn complexity(&self, f: &KtFile, fun: u32) -> i64 {
        let tree = f.tree;
        // A function anywhere inside an object literal is not visited at all, so it has no
        // complexity, not even the 1 every other function starts from.
        if tree.ancestor(fun, &[K::ObjectLiteral]).is_some() {
            return 0;
        }
        let mut complexity: i64 = 1;
        let end = tree.end[fun as usize];
        // One past the last node of the object literal being walked through, if any.
        let mut object_end = 0u32;
        let mut i = fun + 1;
        while i < end {
            match tree.k(i) {
                K::ObjectLiteral => object_end = object_end.max(tree.end[i as usize]),
                K::Fun => {
                    // A function in an object literal is skipped, whatever is in it; the rest
                    // of the literal (initializers, `init` blocks) counts.
                    if i < object_end {
                        i = tree.end[i as usize];
                        continue;
                    }
                    complexity += 1;
                    if self.ignore_local_functions {
                        i = tree.end[i as usize];
                        continue;
                    }
                }
                K::OperationRef => {
                    if matches!(f.first_tok(i).kind, T::Elvis | T::AndAnd | T::OrOr) {
                        complexity += 1;
                    }
                }
                // `KtLoopExpression` is `for`, `while` and `do`-`while`; a `try` counts its
                // `catch` clauses.
                K::Continue | K::Break | K::If | K::For | K::While | K::DoWhile | K::Catch => complexity += 1,
                K::WhenEntry if !self.ignore_simple_when_entries => complexity += 1,
                K::When if self.ignore_simple_when_entries => {
                    // Only the entries with a `{ … }` body count; a `when` without any counts 1.
                    let blocks = tree.children(i).filter(|&e| tree.k(e) == K::WhenEntry && tree.last_child(e).map_or(false, |b| tree.k(b) == K::Block)).count();
                    complexity += blocks.max(1) as i64;
                }
                K::LambdaArgument if !self.ignore_nesting_functions => {
                    // A call of one of the nesting functions that has a trailing lambda. The
                    // callee is compared as written, so `` `let` { } `` is not `let`.
                    if let Some(call) = tree.parent_of(i) {
                        if tree.k(call) == K::Call && tree.child(call, K::LambdaArgument) == Some(i) {
                            if let Some(name) = callee_name(f, call) {
                                if self.nesting_functions.iter().any(|n| n.as_bytes() == name) {
                                    complexity += 1;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
            i += 1;
        }
        complexity
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_complexity = cfg.int("allowedComplexity", 14);
        self.ignore_single_when_expression = cfg.bool("ignoreSingleWhenExpression", false);
        self.ignore_simple_when_entries = cfg.bool("ignoreSimpleWhenEntries", false);
        self.ignore_nesting_functions = cfg.bool("ignoreNestingFunctions", false);
        self.ignore_local_functions = cfg.bool("ignoreLocalFunctions", false);
        self.nesting_functions = cfg.list("nestingFunctions", &["also", "apply", "forEach", "isNotNull", "ifNull", "let", "run", "use", "with"]);
    }

    fn kinds(&self) -> &'static [K] {
        // `KtNamedFunction`: also an anonymous `fun (…) { … }`, not a lambda.
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // The rule's `visitNamedFunction` does not call `super`, so its walk stops at a function
        // and never reaches one declared inside another, at any depth (a local function, a
        // method of a local class or of an object literal in a function body). Those are never
        // reported themselves; they only add to the function around them.
        if f.tree.ancestor(n, &[K::Fun]).is_some() {
            return;
        }
        if self.ignore_single_when_expression && self.has_single_when_expression(f, n) {
            return;
        }
        let complexity = self.complexity(f, n);
        if complexity > self.allowed_complexity {
            // `nameAsSafeName`
            let name = f.name(n).map_or("<no name provided>".into(), String::from_utf8_lossy);
            let msg = format!(
                "The function {name} appears to be too complex based on Cyclomatic Complexity (complexity: {complexity}). The maximum allowed complexity for methods is set to '{}'",
                self.allowed_complexity
            );
            // `Entity.atName`: the name, or without one the start of the function.
            match f.name_node(n) {
                Some(_) => out.name(f, n, msg),
                None => out.at(n, psi_start(f, n), msg),
            }
        }
    }
}
