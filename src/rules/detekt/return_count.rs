//! detekt `ReturnCount` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ReturnCount.kt
//! Default options: {"max": 2, "excludedFunctions": ["equals"], "excludeLabeled": false, "excludeReturnFromLambda": true, "excludeGuardClauses": false}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ReturnCount",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    max: i64,
    excluded_functions: Vec<Regex>,
    exclude_labeled: bool,
    exclude_return_from_lambda: bool,
    exclude_guard_clauses: bool,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { max: 2, excluded_functions: Vec::new(), exclude_labeled: false, exclude_return_from_lambda: true, exclude_guard_clauses: false };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `yieldStatementsSkippingGuardClauses<T>` (shared with `ThrowsCount`): the node at
/// which counting starts in a function's block body when guard clauses are excluded. The leading
/// statements that are guard clauses, `super.x()` calls or local variable declarations are
/// skipped; everything from the first other statement on counts. Returns `end[block]` when
/// nothing is left. `kind` is `K::Return` or `K::Throw`.
pub(super) fn skip_guard_clauses(f: &KtFile, block: u32, kind: K) -> u32 {
    let tree = f.tree;
    for stmt in tree.children(block) {
        // `withoutAnnotations`: `@Suppress("X") if (a) return` is judged by its `if`.
        let s = match tree.k(stmt) {
            K::Annotated => tree.last_child(stmt).filter(|&c| is_expression(tree.k(c))).unwrap_or(stmt),
            _ => stmt,
        };
        let skipped = match tree.k(s) {
            // `isLocalVariableDeclaration` (a destructuring declaration is not one).
            K::Property => true,
            // `isSuperCall`: `super.foo(…)`, the receiver being `super` itself.
            K::DotQualified if tree.first_child(s).map(|c| tree.k(c)) == Some(K::Super) => true,
            _ => is_guard_clause(f, s, kind),
        };
        if !skipped {
            return stmt;
        }
    }
    tree.end[block as usize]
}

/// detekt's `isGuardClause<T>`. It looks only at the *first* `return`/`throw` anywhere in the
/// statement (in source order, lambdas and nested functions included): the statement is a guard
/// clause if that one is the right side of an elvis, or if the statement is an `if` without
/// `else` whose branch is that expression or a block ending with it.
fn is_guard_clause(f: &KtFile, stmt: u32, kind: K) -> bool {
    let tree = f.tree;
    let Some(first) = (stmt..tree.end[stmt as usize]).find(|&n| tree.k(n) == kind) else { return false };
    // `isIfConditionGuardClause`
    if tree.k(stmt) == K::If && tree.child(stmt, K::Else).and_then(|e| tree.first_child(e)).is_none() {
        if let Some(then) = tree.child(stmt, K::Then).and_then(|t| tree.first_child(t)) {
            // `lastBlockStatementOrThis`: an empty block stands for itself.
            let last = if tree.k(then) == K::Block { tree.last_child(then).unwrap_or(then) } else { then };
            if last == first {
                return true;
            }
        }
    }
    // `isElvisOperatorGuardClause`: some `a ?: return` in the statement has it as its right side.
    first != stmt
        && tree.parent_of(first).map_or(false, |p| tree.k(p) == K::Binary && f.op_kind(p) == T::Elvis && tree.last_child(p) == Some(first) && tree.first_child(p) != Some(first))
}

/// `Entity.atName(function)` as a byte offset (shared with `ThrowsCount`): the name, or for a
/// function without one `Entity.from(function)`, the start of the function in PSI. That is not
/// always the `fun` keyword:
///
/// - The Kotlin parser reads `fun (…) {…}` in an expression as a local declaration, so the
///   comments before it are bound to it as they are to any declaration: the nearest doc comment
///   (`val f = /** doc */ fun() {}`), else the plain comments that start the lines directly above
///   it, or one that is the very first thing after the previous token (`call(/* c */ fun() {})`).
///   Plain comments that follow a declaration on its own line are that declaration's.
/// - `@Ann fun() {}` in an expression is a function with a modifier list, so it starts at the
///   annotation. lintel's parser makes that `Annotated > Fun` (reported as a parser issue); the
///   enclosing `Annotated` is used as the start here until it does not.
pub(super) fn name_offset(f: &KtFile, fun: u32) -> u32 {
    let tree = f.tree;
    if let Some(name) = f.name_node(fun) {
        return f.span(name).0;
    }
    let n = match tree.parent_of(fun) {
        Some(p) if tree.k(p) == K::Annotated && tree.last_child(p) == Some(fun) => p,
        _ => fun,
    };
    let first = f.span(n).0;
    let t = tree.tok_start[n as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    let mut rest = &comments[lo..hi];
    if rest.is_empty() {
        return first;
    }
    let has_nl = |a: u32, b: u32| f.src[a as usize..b as usize].contains(&b'\n');
    // `TrailingCommentsBinder` of the declaration that ends at the previous token.
    let mut rest_start = prev_end;
    let sibling = tree.parent_of(n).and_then(|p| tree.children(p).take_while(|&c| c != n).last());
    let ends_declaration = sibling.map_or(false, |s| {
        tree.tok_end[s as usize] == t
            && matches!(tree.k(s), K::Property | K::Fun | K::Class | K::ObjectDeclaration | K::TypeAlias | K::DestructuringDeclaration)
    });
    if ends_declaration {
        while let Some(c) = rest.first() {
            if c.kind == CommentKind::KDoc || has_nl(rest_start, c.start) {
                break;
            }
            rest_start = c.end;
            rest = &rest[1..];
        }
    }
    // `PrecedingCommentsBinder`.
    if let Some(c) = rest.iter().rev().find(|c| c.kind == CommentKind::KDoc) {
        return c.start;
    }
    let mut start = first;
    let mut next = first;
    for (i, c) in rest.iter().enumerate().rev() {
        if f.src[c.end as usize..next as usize].iter().filter(|&&b| b == b'\n').count() > 1 {
            break;
        }
        let before = if i == 0 { rest_start } else { rest[i - 1].end };
        if (i == 0 && before == c.start) || has_nl(before, c.start) {
            start = c.start;
        }
        next = c.start;
    }
    start
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.max = cfg.int("max", 2);
        // `pathGlobToRegex`: `.` is literal, `*` is `.*`, `?` is `.`; the rest is left to the
        // regex engine as written. The whole name must match.
        self.excluded_functions = cfg
            .list("excludedFunctions", &["equals"])
            .iter()
            .filter_map(|glob| Regex::new(&glob.replace('.', "\\.").replace('*', ".*").replace('?', ".")).ok())
            .collect();
        self.exclude_labeled = cfg.bool("excludeLabeled", false);
        self.exclude_return_from_lambda = cfg.bool("excludeReturnFromLambda", true);
        self.exclude_guard_clauses = cfg.bool("excludeGuardClauses", false);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, fun: u32, out: &mut Sink) {
        let tree = f.tree;
        // Only a block body has statements: `fun f() = …` counts nothing.
        let Some(block) = body_block(f, fun) else { return };
        let end = tree.end[block as usize];
        let mut n = if self.exclude_guard_clauses { skip_guard_clauses(f, block, K::Return) } else { block + 1 };
        let mut count: i64 = 0;
        // One past the outermost lambda the scan is inside of, if it is inside one.
        let mut lambda_end = 0;
        while n < end {
            match tree.k(n) {
                // A `return` belongs to the nearest enclosing `KtNamedFunction` (a named or an
                // anonymous `fun`), so nested ones are skipped whole. A lambda is not one, and
                // neither is a property accessor: their returns count for this function.
                K::Fun => {
                    n = tree.end[n as usize];
                    continue;
                }
                K::Lambda if n >= lambda_end => lambda_end = tree.end[n as usize],
                K::Return => {
                    let labeled = tree.first_child(n).map(|c| tree.k(c)) == Some(K::LabelQualifier);
                    // `isNamedReturnFromLambda`: labeled, and inside a lambda of this function
                    // (whatever the label names).
                    let excluded = labeled && ((self.exclude_return_from_lambda && n < lambda_end) || self.exclude_labeled);
                    if !excluded {
                        count += 1;
                    }
                }
                _ => {}
            }
            n += 1;
        }
        if count <= self.max {
            return;
        }
        // `function.name`: null for an anonymous function, which no pattern excludes.
        let name = f.name(fun).map(String::from_utf8_lossy);
        if let Some(name) = &name {
            if self.excluded_functions.iter().any(|r| r.matches(name)) {
                return;
            }
        }
        let name = name.as_deref().unwrap_or("null");
        out.at(fun, name_offset(f, fun), format!("Function {name} has {count} return statements which exceeds the limit of {}.", self.max));
    }
}
