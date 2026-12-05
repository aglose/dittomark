//! `standard:function-signature` (`FunctionSignatureRule`): a function's signature on one line
//! when it fits, else its parameters one per line; a single space before its body block; and its
//! expression body on the signature's line or the next as `ktlint_function_signature_body_expression_wrapping`
//! says.
//!
//! The parameters go one per line, each at one indent past the function's and the `)` at the
//! function's, when there are `ktlint_function_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than`
//! of them (2 for `ktlint_official`, no limit otherwise), when one spans lines or (for
//! `ktlint_official`) is annotated, or when the signature put on one line would be longer than
//! `max_line_length` (with no limit: when it already spans lines). A signature with a comment is
//! left alone. The signature runs from its first modifier keyword (after a `context(…)` on a line
//! of its own) to the `{` or `=`; its length is ktlint's, with the indent of its line.

use super::enum_wrapping::{indent20, indent_unit};
use super::multiline_expression_wrapping::body_expression_wrapping;
use super::util::*;
use crate::kotlin::token::CommentKind;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

struct Fun {
    fun: u32,
    vpl: u32,
    params: Vec<u32>,
    sig_start: u32,
    sig_end: u32,
    eq: Option<u32>,
    child_indent: String,
    indent: String,
}

fn u16(t: &[u8]) -> i32 {
    super::spacing2_util::u16_len(t) as i32
}

fn ws_before_param(f: &KtFile, p: u32) -> Option<Leaf> {
    super::line_util::leaf_at(f, psi_start(f, p)).and_then(|l| prev_leaf(f, l)).filter(|l| l.is_ws())
}

/// The first leaf of the signature (`getFirstCodeChild`).
fn signature_start(f: &KtFile, fun: u32) -> Option<u32> {
    let tree = f.tree;
    let Some(m) = tree.child(fun, K::ModifierList) else {
        return first_tok(f, fun).map(|t| f.tok(t).start);
    };
    let (ms, me) = f.span(m);
    let mut cur = super::line_util::leaf_at(f, ms);
    while let Some(l) = cur {
        if l.start(f) >= me {
            break;
        }
        match l {
            Leaf::Ws(..) => {}
            Leaf::Comment(_) => return Some(l.start(f)),
            Leaf::Tok(t) => match super::tree_util::child_of(f, m, t) {
                super::tree_util::Elem::Node(c) => match tree.k(c) {
                    K::ContextReceiverList => {
                        let last = tree.tok_end[c as usize] - 1;
                        let after = next_leaf_of_tok(f, last);
                        return match after {
                            Some(a) if a.is_ws_with_newline(f) => next_leaf(f, a).map(|x| x.start(f)),
                            _ => Some(f.span(c).0),
                        };
                    }
                    K::AnnotationEntry | K::Annotation => {
                        cur = next_leaf_of_tok(f, tree.tok_end[c as usize] - 1);
                        continue;
                    }
                    _ => return Some(l.start(f)),
                },
                super::tree_util::Elem::Tok(_) => return Some(l.start(f)),
            },
        }
        cur = next_leaf(f, l);
    }
    let after = tree.tok_end[m as usize];
    ((after as usize) < f.lexed.toks.len()).then(|| f.tok(after).start)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:function-signature")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let ec = super::props(out);
        let Some(vpl) = tree.child(n, K::ValueParameterList) else { return };
        let Some(sig_start) = signature_start(f, n) else { return };
        let block_lbrace = tree.child(n, K::Block).and_then(|b| first_tok(f, b)).filter(|&t| f.tok(t).kind == T::LBrace);
        let eq = super::tree_util::first_own(f, n, T::Eq);
        let sig_end = match (block_lbrace, eq) {
            (Some(b), _) => f.tok(b).end,
            (None, Some(e)) => f.tok(e).end,
            _ => super::spacing2_util::psi_range(f, n).1,
        };
        // A comment in the signature leaves it alone.
        if leaves::comments_in(f, sig_start, sig_end).any(|c| f.lexed.comments[c as usize].kind != CommentKind::KDoc) {
            return;
        }
        let official = ec.code_style() == super::CodeStyle::KtlintOfficial;
        let key = "ktlint_function_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than";
        let default_force = if official { 2 } else { usize::MAX };
        let force_count = match ec.props.raw(key) {
            None => default_force,
            Some(v) if v.eq_ignore_ascii_case("unset") => usize::MAX,
            Some(v) => match v.parse::<i64>() {
                Ok(x) if x > 0 => x as usize,
                _ => default_force,
            },
        };
        let wrapping = body_expression_wrapping(&ec);
        let max = super::spacing2_util::max_line_length(out);
        let params: Vec<u32> = tree.children(vpl).filter(|&c| tree.k(c) == K::ValueParameter).collect();
        let indent = indent20(f, psi_start(f, n));
        let child_indent = format!("{indent}{}", indent_unit(&ec));
        let fx = Fun { fun: n, vpl, params, sig_start, sig_end, eq, child_indent, indent };
        let force = fx.params.len() >= force_count
            || fx.params.iter().any(|&p| {
                let (s, e) = super::spacing2_util::psi_range(f, p);
                text(f, s, e).contains(&b'\n')
            })
            || (official
                && fx.params.iter().any(|&p| tree.child(p, K::ModifierList).is_some_and(|m| tree.children(m).any(|a| tree.k(a) == K::AnnotationEntry))));
        if max != i32::MAX {
            let single = signature_length(f, &fx) + fix_parameters(f, &fx, false, true, out) + if eq.is_none() { fix_body_block(f, &fx, true, out) } else { 0 };
            let rewrite = !fx.params.is_empty() && single > max;
            if !force && !rewrite {
                fix_parameters(f, &fx, false, false, out);
                if eq.is_none() {
                    fix_body_block(f, &fx, false, out);
                } else {
                    fix_body_expression(f, &fx, wrapping, max - single, out);
                }
            } else {
                fix_parameters(f, &fx, true, false, out);
                if eq.is_none() {
                    fix_body_block(f, &fx, false, out);
                } else {
                    // The length of the signature's last line: from the `)` on.
                    let rpar = super::tree_util::last_own(f, vpl, T::RPar);
                    let from = rpar.map_or(fx.sig_end, |r| f.tok(r).start);
                    let last_len = (fx.indent.len() as i32 - 1) + u16(text(f, from, fx.sig_end.max(from)));
                    fix_body_expression(f, &fx, wrapping, max - last_len, out);
                }
            }
        } else {
            let single_line = !text(f, sig_start, sig_end).contains(&b'\n');
            fix_parameters(f, &fx, force || !single_line, false, out);
            fix_body_expression(f, &fx, wrapping, i32::MAX, out);
        }
    }
}

fn signature_length(f: &KtFile, fx: &Fun) -> i32 {
    (fx.indent.len() as i32 - 1) + u16(text(f, fx.sig_start, fx.sig_end))
}

/// `fixWhiteSpacesInValueParameterList`: reports (or, `dry`, the change in length on one line).
fn fix_parameters(f: &KtFile, fx: &Fun, multiline: bool, dry: bool, out: &mut Sink) -> i32 {
    let mut corr = 0i32;
    let Some(lpar) = first_tok(f, fx.vpl) else { return 0 };
    if fx.params.is_empty() {
        // White space in an empty list.
        if let Some(l) = next_leaf_of_tok(f, lpar).filter(|l| l.is_ws()) {
            if dry {
                corr -= u16(l.text(f));
            } else {
                out.ktlint(l.start(f), "No whitespace expected in empty parameter list");
            }
        }
        return corr;
    }
    let first = fx.params[0];
    let ws = ws_before_param(f, first);
    if multiline {
        if ws.is_none_or(|w| w.text(f) != fx.child_indent.as_bytes()) {
            if dry {
                corr += fx.child_indent.len() as i32 - ws.map_or(0, |w| u16(w.text(f)));
            } else {
                out.ktlint(psi_start(f, first), "Newline expected after opening parenthesis");
            }
        }
    } else if let Some(w) = ws {
        if dry {
            corr -= u16(w.text(f));
        } else {
            out.ktlint(psi_start(f, first), "No whitespace expected between opening parenthesis and first parameter name");
        }
    }
    for &p in &fx.params[1..] {
        let ws = ws_before_param(f, p);
        if multiline {
            if ws.is_none_or(|w| w.text(f) != fx.child_indent.as_bytes()) {
                if dry {
                    corr += fx.child_indent.len() as i32 - ws.map_or(0, |w| u16(w.text(f)));
                } else {
                    out.ktlint(psi_start(f, p), "Parameter should start on a newline");
                }
            }
        } else if ws.is_none_or(|w| w.text(f) != b" ") {
            if dry {
                corr += 1 - ws.map_or(0, |w| u16(w.text(f)));
            } else {
                out.ktlint(psi_start(f, p), "Single whitespace expected before parameter");
            }
        }
    }
    let rpar = super::tree_util::last_own(f, fx.vpl, T::RPar);
    if let Some(r) = rpar {
        let ws = prev_leaf_of_tok(f, r).filter(|l| l.is_ws());
        if multiline {
            if ws.is_none_or(|w| w.text(f) != fx.indent.as_bytes()) {
                if dry {
                    corr += fx.indent.len() as i32 - ws.map_or(0, |w| u16(w.text(f)));
                } else {
                    out.ktlint(f.tok(r).start, "Newline expected before closing parenthesis");
                }
            }
        } else if let Some(w) = ws {
            if dry {
                corr -= u16(w.text(f));
            } else {
                out.ktlint(w.start(f), "No whitespace expected between last parameter and closing parenthesis");
            }
        }
    }
    corr
}

fn fix_body_block(f: &KtFile, fx: &Fun, dry: bool, out: &mut Sink) -> i32 {
    let tree = f.tree;
    let Some(b) = tree.child(fx.fun, K::Block) else { return 0 };
    let Some(lb) = first_tok(f, b).filter(|&t| f.tok(t).kind == T::LBrace) else { return 0 };
    let ws = prev_leaf_of_tok(f, lb).filter(|l| l.is_ws());
    if ws.is_none_or(|w| w.text(f) != b" ") {
        if dry {
            return 1 - ws.map_or(0, |w| u16(w.text(f)));
        }
        out.ktlint(f.tok(lb).start, "Expected a single space before body block");
    }
    0
}

fn fix_body_expression(f: &KtFile, fx: &Fun, wrapping: &str, remaining: i32, out: &mut Sink) {
    let Some(eq) = fx.eq else { return };
    let Some(after) = next_leaf_of_tok(f, eq) else { return };
    let fun_end = super::spacing2_util::psi_range(f, fx.fun).1;
    // The expression's leaves: from the first that is not white space to the function's end.
    let expr_start = if after.is_ws() { next_leaf(f, after).map_or(fun_end, |l| l.start(f)) } else { after.start(f) };
    let expr_text = String::from_utf8_lossy(text(f, expr_start, fun_end.max(expr_start))).into_owned();
    let lines: Vec<&str> = expr_text.split('\n').collect();
    let first_len = lines.first().map_or(0, |l| l.encode_utf16().count() as i32);
    // The signature's last line is `) =` alone.
    let sig = String::from_utf8_lossy(text(f, fx.sig_start, fx.sig_end));
    let last_line = sig.rsplit('\n').next().unwrap_or("");
    let multiline_without_type = {
        let t = last_line.trim_start_matches(|c: char| c.is_whitespace());
        t == ") ="
    };
    if after.is_ws_with_newline(f) {
        // An annotated expression after the line break is left alone.
        let next_tok = eq + 1;
        if let Some(e) = f.tree.children(fx.fun).find(|&c| f.tree.tok_start[c as usize] == next_tok) {
            if f.tree.k(e) == K::Annotated {
                return;
            }
        }
        let merge = wrapping != "always"
            && first_len < remaining
            && ((wrapping == "default" && !multiline_string_template(f, expr_start)) || (wrapping == "multiline" && lines.len() == 1) || multiline_without_type);
        if merge {
            out.ktlint(after.start(f), "First line of body expression fits on same line as function signature");
        }
    } else if after.is_ws() || after.is_comment() || matches!(after, Leaf::Tok(_)) {
        let ws = after.is_ws().then_some(after);
        if multiline_without_type && first_len + 1 <= remaining && wrapping != "always" {
            if ws.is_none_or(|w| w.text(f) != b" ") {
                out.ktlint(expr_start, "Single whitespace expected before expression body");
            }
        } else if first_len + 1 > remaining || (wrapping == "multiline" && lines.len() > 1) || wrapping == "always" {
            out.ktlint(expr_start, "Newline expected before expression body");
        }
    }
}

/// The expression starts with a raw string whose first line is empty.
fn multiline_string_template(f: &KtFile, start: u32) -> bool {
    let Some(Leaf::Tok(t)) = super::line_util::leaf_at(f, start) else { return false };
    f.tok(t).kind == T::OpenQuote && t + 1 < tok_count(f) && f.tok_text(t + 1).starts_with(b"\n")
}
