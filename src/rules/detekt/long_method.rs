//! detekt `LongMethod` (complexity).
//!
//! detekt source: detekt-rules-complexity/src/main/kotlin/dev/detekt/rules/complexity/LongMethod.kt
//! Default options: {"allowedLines": 60}
//!
//! What detekt computes, once its caches are unfolded:
//!
//! - a function declared inside another function (however far up: `getStrictParentOfType`) is
//!   measured by the lines of code of its body alone, functions nested in it included;
//! - any other function is measured by the lines of code of its body, minus the lines of code of
//!   every function directly nested in it. Those are measured whole (modifiers, doc comment,
//!   signature and body) and wherever they are in the function, a default argument included; a
//!   line shared by the outer body and a nested function is therefore subtracted, not shared.
//!
//! "Lines of code" (`detekt-metrics`, `linesOfCode`) is the number of distinct lines on which a
//! token of the element starts, comments and whitespace left out.
//!
//! "Whole" is the compiler's element for the function, which is not always what starts at `fun`
//! (see `fun_start`): annotations before an anonymous function are part of it, and so are the
//! comments above it, unless an enclosing element begins at the same token.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LongMethod",
    origin: Origin::Detekt,
    set: "complexity",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    allowed_lines: i64,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_lines: 60 };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// detekt's `linesOfCode` of the tokens `toks`, which lie in the bytes `from..to`.
///
/// Two things are not what the name says:
/// - a doc comment is not left out entirely. `linesOfCode` skips the PSI classes it lists, and
///   the class of a doc comment (`KDocImpl`) is not among them, only the classes of what is
///   inside one; so its `/**` and its `*/` count as tokens, and the lines they are on as code.
///   Plain comments (`//`, `/* */`) are skipped;
/// - the compiler's lexer cuts the text of a raw string at every line break, so every line a
///   raw string runs over has a token and counts, blank ones included.
fn lines_of_code(f: &KtFile, toks: std::ops::Range<u32>, from: u32, to: u32) -> i64 {
    let comments = &f.lexed.comments;
    let mut lines = Lines { starts: &f.lexed.line_starts, count: 0, next: 0 };
    let mut ci = comments.partition_point(|c| c.start < from);
    for t in toks {
        let tok = f.tok(t);
        while ci < comments.len() && comments[ci].start < tok.start {
            lines.doc_comment(&comments[ci]);
            ci += 1;
        }
        lines.mark(tok.start);
        if tok.kind == T::StrPart {
            // A piece of a raw string may run over several lines: each has a token in PSI.
            while lines.next < tok.end {
                lines.mark(lines.next);
            }
        }
    }
    while ci < comments.len() && comments[ci].start < to {
        lines.doc_comment(&comments[ci]);
        ci += 1;
    }
    lines.count
}

/// Counts distinct lines from offsets given in increasing order.
struct Lines<'a> {
    starts: &'a [u32],
    count: i64,
    /// Where the line after the last counted one starts: an offset before it is on a line
    /// already counted. So one comparison per token, and a search per line.
    next: u32,
}

impl Lines<'_> {
    #[inline]
    fn mark(&mut self, off: u32) {
        if off >= self.next {
            self.count += 1;
            let line = self.starts.partition_point(|&s| s <= off);
            self.next = self.starts.get(line).copied().unwrap_or(u32::MAX);
        }
    }

    fn doc_comment(&mut self, c: &crate::kotlin::Comment) {
        if c.kind == CommentKind::KDoc {
            self.mark(c.start);
            self.mark(c.end.saturating_sub(2).max(c.start));
        }
    }
}

/// The outermost node of the compiler's element for the function `n`: the function itself, or
/// the annotated expression lintel's parser wraps it in.
///
/// In an expression, `@Ann fun() {}` is a function declaration whose modifier list holds the
/// annotation (the compiler tries a local declaration before an annotated expression); lintel's
/// tree has `Annotated > Fun` there. With a label in between (`@Ann l@ fun() {}`) it is an
/// annotated expression in both.
fn fun_element(f: &KtFile, n: u32) -> u32 {
    let tree = f.tree;
    let mut top = n;
    while let Some(p) = tree.parent_of(top) {
        if tree.k(p) != K::Annotated || tree.last_child(p) != Some(top) {
            break;
        }
        top = p;
    }
    top
}

/// Where the compiler's element for the function `n` starts: at its annotations (see
/// `fun_element`), or at the comments bound to it.
///
/// Comments are bound to a declaration only out of the gap the declaration is the first thing
/// after. When an enclosing element begins at the function's own first token (a value argument
/// without a name, the left side of a binary, qualified, call or `as` expression, an unbraced
/// branch or loop body, a loop range, a `when` condition), that element owns the gap, starts
/// after it as every element does by default, and the function cannot reach back over it:
/// `foo(/** doc */ fun() {})` leaves the comment in the argument list. The body of a lambda is
/// the exception: it takes the comments in, so its first statement can still bind them.
fn fun_start(f: &KtFile, n: u32) -> u32 {
    let tree = f.tree;
    let top = fun_element(f, n);
    if let Some(p) = tree.parent_of(top) {
        let lambda_body = tree.k(p) == K::Block && tree.parent_of(p).map(|g| tree.k(g)) == Some(K::FunctionLiteral);
        if tree.tok_start[p as usize] == tree.tok_start[top as usize] && tree.k(p) != K::File && !lambda_body {
            return f.span(top).0;
        }
    }
    psi_start(f, top)
}

/// `linesOfCode` of the compiler's element for the function `n`, whole.
fn whole_lines(f: &KtFile, n: u32) -> i64 {
    let top = fun_element(f, n);
    lines_of_code(f, f.tok_range(top), fun_start(f, n), f.span(top).1)
}

impl Rule {
    /// `linesOfCode` of a function's body: its block, or the expression after `=`. An expression
    /// body that is itself a function is that function's whole element.
    fn body_lines(&self, f: &KtFile, body: Option<u32>) -> i64 {
        let tree = f.tree;
        match body {
            Some(b) => {
                let mut inner = b;
                while tree.k(inner) == K::Annotated {
                    match tree.last_child(inner) {
                        Some(c) => inner = c,
                        None => break,
                    }
                }
                if tree.k(inner) == K::Fun && fun_element(f, inner) == b {
                    return whole_lines(f, inner);
                }
                let (from, to) = f.span(b);
                lines_of_code(f, f.tok_range(b), from, to)
            }
            None => 0,
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_lines = cfg.int("allowedLines", 60);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // `bodyBlockExpression ?: bodyExpression`.
        let body = body_expression(f, n);
        // A body cannot have more lines of code than lines: most functions stop here.
        if body.map_or(0, |b| line_span(f, b) as i64) <= self.allowed_lines {
            return;
        }
        let mut lines = self.body_lines(f, body);
        if lines <= self.allowed_lines {
            return;
        }
        if tree.ancestor(n, &[K::Fun]).is_none() {
            // Not nested: take off the functions directly nested in it, each measured whole,
            // from its annotations and the comments the compiler binds to it (a doc comment's
            // ends count) to its end.
            let end = tree.end[n as usize];
            let mut i = n + 1;
            while i < end {
                if tree.k(i) != K::Fun {
                    i += 1;
                    continue;
                }
                lines -= whole_lines(f, i);
                i = tree.end[i as usize];
            }
            if lines <= self.allowed_lines {
                return;
            }
        }
        // `nameAsSafeName`: an anonymous function has the compiler's special name.
        let name = f.name(n).map_or(std::borrow::Cow::Borrowed("<no name provided>"), String::from_utf8_lossy);
        let msg = format!("The function {} is too long ({}). The maximum length is {}.", name, lines, self.allowed_lines);
        // `Entity.atName`: the name, or the whole function (from its annotations or bound
        // comments) without one.
        match f.name_node(n) {
            Some(name_node) => out.at(n, f.span(name_node).0, msg),
            None => out.at(n, fun_start(f, n), msg),
        }
    }
}
