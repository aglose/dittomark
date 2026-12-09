//! lint's `IndentationDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/IndentationDetector.kt`.
//! Issues:
//! - SuspiciousIndentation: Suspicious indentation (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java). lint visits every `UBlockExpression` and compares
//! each statement's indentation with the one before it. What Kotlin UAST makes of the tree, as
//! measured against lint 9.6:
//! - the braces of a `when` entry are not a `UBlockExpression` (the entry's body is an
//!   expression list), so lint never looks inside them;
//! - in a lambda the last statement is wrapped in an implicit return with no source element,
//!   so it is skipped (it resets the previous statement and is never reported);
//! - a local class is a statement with no source element (it resets the previous statement);
//! - a statement starts where its PSI does: at a bound doc comment for a local property, at a
//!   bound doc or plain comment for a local function or class;
//! - `getExpressionType()` of a statement is null for declarations and loops, and a type
//!   (`kotlin.Unit` is not `void`) for every other statement of code that compiles. The error
//!   type of a call lint cannot resolve is not modelled: greenlight takes the code to compile.
//!
//! - an annotated expression statement (`@Suppress("X") call()`) is the expression after the
//!   annotations: that is where the statement starts;
//! - blocks UAST visits twice (a class's `init` blocks when every constructor parameter has a
//!   default, a lambda in a constructor `val`'s default value) are reported twice, and a value
//!   class's `init` blocks not at all ([`uast_times`]).
//!
//! The "indentation string differs" finding is a warning in lint (`overrideSeverity`).

use crate::rules::lint::bidirectional_text::uast_times;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SUSPICIOUS_INDENTATION: RuleMeta = RuleMeta {
    id: "SuspiciousIndentation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["SuspiciousIndentAfterControlStatement"],
};

pub static ISSUES: &[&RuleMeta] = &[&SUSPICIOUS_INDENTATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Block]
    }

    fn node(&self, f: &KtFile, block: u32, out: &mut Sink) {
        let parent = f.tree.parent_of(block).map(|p| f.tree.k(p));
        if parent == Some(K::WhenEntry) {
            return;
        }
        let lambda = parent == Some(K::FunctionLiteral);
        let mut stmts = f.tree.children(block);
        let Some(first) = stmts.next() else { return };
        if f.tree.end[first as usize] >= f.tree.end[block as usize] {
            // One statement: neither check can fire without a control statement, which the
            // first check handles below; keep going only then.
            if !matches!(f.tree.k(first), K::If | K::For | K::While | K::DoWhile) {
                return;
            }
        }
        let times = uast_times(f, block);
        if times == 0 {
            return;
        }
        let mut found = Vec::new();
        visit_block(f, block, lambda, &mut found);
        for (off, warning, msg) in found {
            let severity = if warning { Some(Severity::Warning) } else { None };
            for _ in 1..times {
                out.report_with(&SUSPICIOUS_INDENTATION, block, off, severity, msg.clone());
            }
            out.report_with(&SUSPICIOUS_INDENTATION, block, off, severity, msg);
        }
    }
}

/// The statement as UAST has it: an annotated expression is the expression it annotates.
fn unannotated(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Annotated {
        match f.tree.last_child(n) {
            Some(c) => n = c,
            None => break,
        }
    }
    n
}

/// One block's findings: (offset, is lint's severity overridden to a warning, message).
fn visit_block(f: &KtFile, block: u32, lambda: bool, found: &mut Vec<(u32, bool, String)>) {
    let src = f.src;
    let n = f.tree.children(block).count();
    let block_end = f.tree.end[block as usize];
    let mut prev_start: i64 = -1;
    let mut prev_indent: i64 = -1;
    let mut prev_stmt = u32::MAX;
    for (i, stmt) in f.tree.children(block).enumerate() {
        let stmt = unannotated(f, stmt);
        let before = prev_stmt;
        prev_stmt = stmt;
        if (lambda && i == n - 1) || matches!(f.tree.k(stmt), K::Class | K::ObjectDeclaration) {
            // The implicit return of a lambda has no source element; nor has the declaration
            // expression UAST wraps around a local class.
            prev_indent = -1;
            prev_start = -1;
            continue;
        }
        let start = stmt_start(f, stmt) as usize;
        let Some(line_start) = line_begin_backwards(src, start) else {
            prev_indent = -1;
            prev_start = -1;
            continue;
        };
        let Some(indent) = width(src, line_start, start) else { return };

        // A body that is not a block, on its own line, indented like the statement.
        if let Some(body) = control_body(f, stmt).map(|b| unannotated(f, b)) {
            let is_if = f.tree.k(stmt) == K::If;
            let jump = |s: u32| matches!(f.tree.k(s), K::Return | K::Break | K::Continue);
            // In a lambda the last statement is an implicit `return`, a jump too.
            let next_is_jump = i + 1 < n && {
                let next = f.tree.end[stmt as usize];
                (lambda && i + 1 == n - 1) || (next < block_end && jump(next))
            };
            if f.tree.k(body) != K::Block
                && !(is_if && f.tree.k(body) == K::If)
                && (!jump(body) || (i < n - 1 && !next_is_jump))
            {
                let nested_start = f.span(body).0 as usize;
                if let Some(nested_line) = line_begin_backwards(src, nested_start) {
                    if width(src, nested_line, nested_start) == Some(indent) {
                        found.push((nested_start as u32, false, "Suspicious indentation: This is conditionally executed; expected it to be indented".to_string()));
                    }
                }
            }
        }

        if prev_indent == -1 {
            prev_indent = indent;
            prev_start = line_start as i64;
            continue;
        }
        if indent > prev_indent + 1 && prev_indent != 0 {
            let prev = before;
            if !has_benign_predecessor(f, prev, stmt) && !condition_commented_out(src, line_start, prev_indent) {
                let Some(summary) = describe(f, prev) else { return };
                let nested = if is_control(f, deparenthesize_only(f, prev)) { "nested under" } else { "continuing" };
                found.push((
                    start as u32,
                    false,
                    format!("Suspicious indentation: This is indented but is not {nested} the previous expression (`{summary}`...)"),
                ));
                return;
            }
        } else if indent <= prev_indent {
            let ps = prev_start as usize;
            if let Some(delta) = (0..indent as usize).find(|&d| src[ps + d] != src[line_start + d]) {
                found.push((
                    (line_start + delta) as u32,
                    true,
                    format!(
                        "The indentation string here is different from on the previous line (`{}` vs `{}`)",
                        describe_char(src[ps + delta]),
                        describe_char(src[line_start + delta])
                    ),
                ));
                return;
            }
        }
        prev_indent = indent;
        prev_start = line_start as i64;
    }
}

/// Where the statement's PSI starts: a local property binds only a doc comment, a local
/// function or class also the plain comments directly above it.
fn stmt_start(f: &KtFile, stmt: u32) -> u32 {
    match f.tree.k(stmt) {
        K::Fun => psi_start(f, stmt),
        K::Property | K::DestructuringDeclaration => {
            let s = psi_start(f, stmt);
            let own = f.span(stmt).0;
            if s != own && f.lexed.comments.iter().any(|c| c.start == s && c.kind == CommentKind::KDoc) {
                s
            } else {
                own
            }
        }
        _ => f.span(stmt).0,
    }
}

/// `findLineBeginBackwards`: the start of the offset's line if only white space precedes it there.
fn line_begin_backwards(src: &[u8], offset: usize) -> Option<usize> {
    let mut i = offset;
    while i > 0 {
        let c = src[i - 1];
        if c == b'\n' {
            return Some(i);
        }
        if !is_ws(c) {
            return None;
        }
        i -= 1;
    }
    Some(0)
}

/// White space as `Char.isWhitespace` answers, for the bytes greenlight measures indentation in.
/// A non-ASCII byte ends it (greenlight's lexer makes such characters identifiers).
fn is_ws(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C | 0x1C..=0x1F)
}

/// The width of an indentation in characters (all ASCII, see `is_ws`).
fn width(src: &[u8], from: usize, to: usize) -> Option<i64> {
    if src[from..to].is_ascii() {
        Some((to - from) as i64)
    } else {
        None
    }
}

/// The body `visitBlockExpression` checks: an `if`'s `else` if it has one, else its `then`; a
/// loop's body.
fn control_body(f: &KtFile, stmt: u32) -> Option<u32> {
    match f.tree.k(stmt) {
        K::If => {
            let part = f.tree.child(stmt, K::Else).filter(|&e| f.tree.first_child(e).is_some()).or_else(|| f.tree.child(stmt, K::Then))?;
            f.tree.first_child(part)
        }
        K::For | K::While | K::DoWhile => f.tree.child(stmt, K::Body).and_then(|b| f.tree.first_child(b)),
        _ => None,
    }
}

/// `skipParenthesizedExprDown`.
fn deparenthesize_only(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Parenthesized {
        match f.tree.first_child(n) {
            Some(c) => n = c,
            None => break,
        }
    }
    n
}

/// `isControlExpression`: an `if`, or a loop other than `do`-`while`.
fn is_control(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::If | K::For | K::While)
}

fn closed_with_braces(f: &KtFile, n: u32) -> bool {
    f.text(n).ends_with(b"}")
}

fn is_assignment(f: &KtFile, n: u32) -> bool {
    f.tree.k(n) == K::Binary && matches!(f.op_kind(n), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq)
}

fn is_declaration(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::Property | K::DestructuringDeclaration | K::Fun | K::Class | K::ObjectDeclaration | K::TypeAlias)
}

/// `hasBenignPredecessor`.
fn has_benign_predecessor(f: &KtFile, prev: u32, curr: u32) -> bool {
    let prev = deparenthesize_only(f, prev);
    if is_control(f, prev) {
        return closed_with_braces(f, prev);
    }
    if is_declaration(f, prev) || is_assignment(f, prev) {
        if is_assignment(f, curr) || (f.tree.k(curr) == K::Prefix && matches!(f.op_kind(curr), T::PlusPlus | T::MinusMinus)) {
            return true;
        }
        // `getExpressionType()` is null for a declaration or a loop.
        let no_type = is_declaration(f, curr)
            || matches!(f.tree.k(curr), K::For | K::While | K::DoWhile)
            || (f.tree.k(curr) == K::Labeled
                && f.tree.last_child(curr).map_or(false, |c| matches!(f.tree.k(c), K::For | K::While | K::DoWhile)));
        if no_type {
            return true;
        }
        return closed_with_braces(f, prev);
    }
    // A `UBinaryExpression`: every binary operator but the elvis, which UAST makes an
    // expression list.
    if f.tree.k(prev) == K::Binary && f.op_kind(prev) != T::Elvis {
        return false;
    }
    true
}

/// `conditionCommentedOut`.
fn condition_commented_out(src: &[u8], line_start: usize, prev_indent: i64) -> bool {
    if line_start < 2 {
        return false;
    }
    let prev_line_start = src[..=line_start - 2].iter().rposition(|&b| b == b'\n').map_or(0, |p| p + 1);
    let mut content = prev_line_start;
    while content < src.len() && is_ws(src[content]) {
        content += 1;
    }
    (content - prev_line_start) as i64 == prev_indent && src[content..].starts_with(b"//")
}

/// `describeElement`: the start of the statement's text, broken after an identifier character.
fn describe(f: &KtFile, stmt: u32) -> Option<String> {
    let text: Vec<u16> = std::str::from_utf8(&f.src[stmt_start(f, stmt) as usize..f.span(stmt).1 as usize]).ok()?.encode_utf16().collect();
    let (min, max) = (10i64, 20i64);
    let mut end = max.min(text.len() as i64 - 1);
    while end < max {
        if end == min {
            break;
        }
        if end < 0 {
            // lint would fail here (index out of bounds).
            return None;
        }
        let c = text[end as usize];
        if char::from_u32(c as u32).map_or(false, java::is_java_identifier_part) {
            end += 1;
            break;
        }
        end -= 1;
    }
    let s = String::from_utf16(&text[..end.max(0) as usize]).ok()?;
    Some(s.replace('\n', " "))
}

/// `Char.describe()`.
fn describe_char(c: u8) -> String {
    match c {
        b'\t' => "\\t".to_string(),
        b'\r' => "\\r".to_string(),
        b' ' => "\" \"".to_string(),
        _ => format!("\\u{:02X}", c),
    }
}
