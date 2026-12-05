//! `standard:multiline-expression-wrapping` (`MultilineExpressionWrappingRule`, `ktlint_official`
//! only): an expression over several lines that is the value of an assignment (`=` or an
//! operator), a value argument, the first statement of a lambda, or what follows an `->`, starts
//! on a new line.
//!
//! The expressions are calls, qualified expressions, references, `if`, `when`, `try`, object
//! literals, prefix and postfix expressions, `as`, `is`, array access and binary expressions,
//! each outermost of its kind (a binary expression inside another is not visited; a chainable
//! one inside another chainable one is not either). "Several lines" is a line break in the white
//! space between its first and last leaf, or a raw string part starting with one. Not the value
//! of a function's `=` when `ktlint_function_signature_body_expression_wrapping` is `default`, nor
//! of a `?:`, nor of a function's `=` after a `)` on a line of its own.

use super::tree_util::{prev_code_sibling, Elem};
use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn chainable(k: K) -> bool {
    matches!(
        k,
        K::ArrayAccess
            | K::BinaryWithType
            | K::Call
            | K::DotQualified
            | K::If
            | K::IsExpr
            | K::ObjectLiteral
            | K::Prefix
            | K::Postfix
            | K::NameRef
            | K::SafeQualified
            | K::Try
            | K::When
    )
}

/// `ktlint_function_signature_body_expression_wrapping`: `default`, `multiline` or `always`;
/// unset or not one of those, `multiline` for `ktlint_official` and `default` otherwise.
pub fn body_expression_wrapping(ec: &super::EcView) -> &'static str {
    match ec.get("ktlint_function_signature_body_expression_wrapping").map(|v| v.to_ascii_lowercase()).as_deref() {
        Some("default") => "default",
        Some("multiline") => "multiline",
        Some("always") => "always",
        _ => {
            if ec.code_style() == super::CodeStyle::KtlintOfficial {
                "multiline"
            } else {
                "default"
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:multiline-expression-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[
            K::ArrayAccess,
            K::BinaryWithType,
            K::Call,
            K::DotQualified,
            K::If,
            K::IsExpr,
            K::ObjectLiteral,
            K::Prefix,
            K::Postfix,
            K::NameRef,
            K::SafeQualified,
            K::Try,
            K::When,
            K::Binary,
        ]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let Some(first) = first_tok(f, n) else { return };
        let parent = tree.parent_of(n).map(|p| tree.k(p));
        let k = tree.k(n);
        if k == K::Binary {
            if parent == Some(K::Binary) {
                return;
            }
        } else {
            // A spread argument (`*array`) is left alone.
            if first > 0 && f.tok(first - 1).kind == T::Mul && parent == Some(K::ValueArgument) {
                return;
            }
            if parent.is_some_and(chainable) {
                return;
            }
        }
        if !contains_newline(f, n) || !need_to_wrap(f, n, out) {
            return;
        }
        // The leaf before the expression, comments aside, is not a line break.
        let mut prev = prev_leaf_of_tok(f, first);
        while let Some(l) = prev {
            if !l.is_comment() {
                break;
            }
            prev = prev_leaf(f, l);
        }
        if prev.is_some_and(|l| l.is_ws_with_newline(f)) {
            return;
        }
        out.ktlint(f.tok(first).start, "A multiline expression should start on a new line");
    }
}

/// White space with a line break between the expression's first and last leaf, or a string part
/// that starts with one. A doc comment's line breaks are white space of its own in ktlint's tree.
fn contains_newline(f: &KtFile, n: u32) -> bool {
    let (Some(s), Some(e)) = (first_tok(f, n), last_tok(f, n)) else { return false };
    for t in s..e {
        if f.tok(t).kind == T::StrPart && f.tok_text(t).starts_with(b"\n") {
            return true;
        }
        let (gs, ge) = leaves::gap_before(f, t + 1);
        if gs == ge {
            continue;
        }
        let mut at = gs;
        for c in leaves::comments_in(f, gs, ge) {
            let cm = f.lexed.comments[c as usize];
            if text(f, at, cm.start).contains(&b'\n') {
                return true;
            }
            if cm.kind == CommentKind::KDoc && text(f, cm.start, cm.end).contains(&b'\n') {
                return true;
            }
            at = cm.end;
        }
        if text(f, at, ge).contains(&b'\n') {
            return true;
        }
    }
    false
}

fn need_to_wrap(f: &KtFile, n: u32, out: &Sink) -> bool {
    let tree = f.tree;
    // `isValueInAnAssignment`.
    if let Some(prev) = prev_code_sibling(f, n) {
        let op = match prev {
            Elem::Tok(t) if f.tok(t).kind == T::Eq => Some(prev),
            Elem::Node(p) if tree.k(p) == K::OperationRef => Some(prev),
            _ => None,
        };
        if let Some(op) = op {
            let parent = tree.parent_of(n);
            let in_fun = parent.is_some_and(|p| tree.k(p) == K::Fun) && matches!(op, Elem::Tok(_));
            let ec = super::props(out);
            let excluded_fun = in_fun && body_expression_wrapping(&ec) == "default";
            let elvis = matches!(op, Elem::Node(p) if first_tok(f, p).is_some_and(|t| f.tok(t).kind == T::Elvis));
            if !excluded_fun && !elvis {
                // A function's `=` right after its `)`, which is on a line of its own.
                let rpar_on_own_line = match op {
                    Elem::Tok(eq) if in_fun && eq > 0 && f.tok(eq - 1).kind == T::RPar => {
                        prev_leaf_of_tok(f, eq - 1).is_some_and(|l| l.is_ws_with_newline(f))
                    }
                    _ => false,
                };
                if !rpar_on_own_line {
                    return true;
                }
            }
        }
    }
    let parent = tree.parent_of(n);
    // `isLambdaExpression`: the first child of a lambda's block.
    if let Some(b) = parent.filter(|&p| tree.k(p) == K::Block) {
        let fl = tree.parent_of(b).filter(|&p| tree.k(p) == K::FunctionLiteral);
        if let Some(fl) = fl {
            if tree.parent_of(fl).is_some_and(|l| tree.k(l) == K::Lambda) && tree.first_child(b) == Some(n) {
                // Nothing (a comment) before it in the block.
                let first = tree.tok_start[n as usize];
                let after = first - 1;
                let (gs, ge) = (f.tok(after).end, f.tok(first).start);
                if leaves::comments_in(f, gs, ge).next().is_none() {
                    return true;
                }
            }
        }
    }
    if parent.is_some_and(|p| tree.k(p) == K::ValueArgument) {
        return true;
    }
    // `isAfterArrow`.
    let first = tree.tok_start[n as usize];
    first > 0 && f.tok(first - 1).kind == T::Arrow
}
