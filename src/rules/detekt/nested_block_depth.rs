//! detekt `NestedBlockDepth` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/NestedBlockDepth.kt
//! Default options: {"allowedDepth": 4}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NestedBlockDepth",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_depth: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_depth: 4 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// The calls detekt counts as nesting when they take a lambda: `isUsedForNesting`. It compares
/// the callee's text, so a name in backticks is not one of them.
fn is_used_for_nesting(f: &KtFile, call: u32) -> bool {
    match f.tree.first_child(call) {
        Some(c) if f.tree.k(c) == K::NameRef => matches!(f.text(c), b"run" | b"let" | b"apply" | b"with" | b"use" | b"forEach"),
        _ => false,
    }
}

/// Where the compiler's element for the anonymous function `n` starts, which is where
/// `Entity.atName` reports a function without a name.
///
/// - In an expression, `@Ann fun() {}` is a function declaration whose modifier list holds the
///   annotation (the compiler tries a local declaration before an annotated expression), so the
///   function starts at the `@`; lintel's tree has `Annotated > Fun` there. With a label in
///   between (`@Ann l@ fun() {}`) it is an annotated expression in both.
/// - The comments above it are part of it, but only out of the gap the function is the first
///   thing after. When an enclosing element begins at the function's own first token (a value
///   argument without a name, the left side of a binary, qualified, call or `as` expression, an
///   unbraced branch or loop body, a loop range, a `when` condition), that element owns the gap
///   and the function cannot reach back over it: `foo(/** doc */ fun() {})` leaves the comment
///   in the argument list. The body of a lambda is the exception: it takes the comments in, so
///   its first statement can still bind them.
fn fun_start(f: &KtFile, n: u32) -> u32 {
    let tree = f.tree;
    let mut top = n;
    while let Some(p) = tree.parent_of(top) {
        if tree.k(p) != K::Annotated || tree.last_child(p) != Some(top) {
            break;
        }
        top = p;
    }
    if let Some(p) = tree.parent_of(top) {
        let lambda_body = tree.k(p) == K::Block && tree.parent_of(p).map(|g| tree.k(g)) == Some(K::FunctionLiteral);
        if tree.tok_start[p as usize] == tree.tok_start[top as usize] && tree.k(p) != K::File && !lambda_body {
            return f.span(top).0;
        }
    }
    psi_start(f, top)
}

/// The open nesting constructs while scanning a function: where each one ends. Depths beyond
/// the allowed one are never pushed (the scan stops there), so the common case fits inline.
struct Open {
    inline: [u32; 16],
    spill: Vec<u32>,
    len: usize,
}

impl Open {
    #[inline]
    fn top(&self) -> u32 {
        if self.len <= 16 {
            self.inline[self.len - 1]
        } else {
            self.spill[self.len - 17]
        }
    }
    #[inline]
    fn push(&mut self, end: u32) {
        if self.len < 16 {
            self.inline[self.len] = end;
        } else {
            self.spill.truncate(self.len - 16);
            self.spill.push(end);
        }
        self.len += 1;
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_depth = cfg.int("allowedDepth", 4);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // The rule's `visitNamedFunction` hands the function to its depth visitor and does not
        // go on into it, so a function inside a function (directly, or in a local class, an
        // object literal or a lambda) is never looked at on its own: its nesting adds to the
        // outer function's instead.
        if tree.ancestor(n, &[K::Fun]).is_some() {
            return;
        }
        let end = tree.end[n as usize];
        let mut open = Open { inline: [0; 16], spill: Vec::new(), len: 0 };
        let mut i = n + 1;
        while i < end {
            while open.len > 0 && i >= open.top() {
                open.len -= 1;
            }
            let nests = match tree.k(i) {
                // An `if` that is itself a branch or a loop body (`else if`, `for (…) if (…)`)
                // does not add a level: its parent is a `KtContainerNodeForControlStructureBody`.
                K::If => !matches!(tree.parent_of(i).map(|p| tree.k(p)), Some(K::Then) | Some(K::Else) | Some(K::Body)),
                K::For | K::While | K::DoWhile | K::When | K::Try => true,
                K::Call => {
                    // The depth visitor's `visitCallExpression` calls `super` only for the
                    // calls it counts as nesting, so nothing inside any other call is visited:
                    // not its arguments, not its lambda.
                    if !is_used_for_nesting(f, i) {
                        i = tree.end[i as usize];
                        continue;
                    }
                    // One of them adds a level when it has a trailing lambda (whose body is
                    // never null); `with(x, { … })` and `run(block)` add none.
                    tree.child(i, K::LambdaArgument).is_some()
                }
                _ => false,
            };
            if nests {
                if open.len as i64 + 1 > self.allowed_depth {
                    // `function.name` is null for an anonymous function.
                    let name = f.name(n).map_or(std::borrow::Cow::Borrowed("null"), String::from_utf8_lossy);
                    let msg = format!("Function {} is nested too deeply.", name);
                    match f.name_node(n) {
                        Some(name_node) => out.at(n, f.span(name_node).0, msg),
                        None => out.at(n, fun_start(f, n), msg),
                    }
                    return;
                }
                open.push(tree.end[i as usize]);
            }
            i += 1;
        }
    }
}
