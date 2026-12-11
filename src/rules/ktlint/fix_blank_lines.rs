//! Blank-line autofixers for ktlint 1.8.0:
//! - `standard:no-blank-lines-in-chained-method-calls`
//! - `standard:blank-line-before-declaration`
//! - `standard:blank-line-between-when-conditions`
//! - `standard:spacing-between-declarations-with-annotations`
//! - `standard:spacing-between-declarations-with-comments`

use super::enum_wrapping::indent20;
use super::fix::{upsert_ws_before, Edit};
use super::spacing_between_declarations_with_annotations::is_declaration;
use super::tree_util::{own_toks, prev_code_sibling, Elem};
use super::util::*;
use super::{EcView, Suppressions};
use crate::editorconfig::Props;
use crate::kotlin::{KtFile, K, T};
use crate::rules::psi::psi_start;

pub(super) fn fix_no_blank_lines_in_chained_method_calls(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let n_toks = tok_count(f);
    for t in 1..n_toks {
        if f.tok(t).kind != T::Dot || owner_kind(f, t) != K::DotQualified {
            continue;
        }
        let pairs = [
            (f.tok(t - 1).end, f.tok(t).start),
            if t + 1 < n_toks { (f.tok(t).end, f.tok(t + 1).start) } else { (0, 0) },
        ];
        for (from, to) in pairs {
            if from >= to {
                continue;
            }
            each_gap_leaf(f, from, to, |l| {
                if let Leaf::Ws(s, e) = l {
                    let ws = l.text(f);
                    if ws.windows(2).any(|w| w == b"\n\n")
                        && !supp.suppressed(s + 1, "standard:no-blank-lines-in-chained-method-calls")
                    {
                        let last_nl = ws.iter().rposition(|&b| b == b'\n').unwrap();
                        if let Ok(tail) = std::str::from_utf8(&ws[last_nl + 1..]) {
                            edits.push(Edit {
                                start: s as usize,
                                end: e as usize,
                                replacement: format!("\n{tail}"),
                            });
                        }
                    }
                }
            });
        }
    }
}

fn property_related(k: K) -> bool {
    matches!(k, K::Property | K::PropertyAccessor)
}

fn first_in_body(f: &KtFile, n: u32, parent: u32) -> bool {
    let tree = f.tree;
    let ps = tree.tok_start[parent as usize];
    match tree.k(parent) {
        K::ClassBody | K::Block if f.tok(ps).kind == T::LBrace && own_toks(f, parent).next() == Some(ps) => {
            tree.tok_start[n as usize] == ps + 1
        }
        K::Block => {
            tree.parent_of(parent).is_some_and(|g| tree.k(g) == K::FunctionLiteral)
                && tree.tok_start[n as usize] == ps
        }
        _ => false,
    }
}

pub(super) fn fix_blank_line_before_declaration(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        let k = tree.k(n);
        if !matches!(k, K::Class | K::ClassInitializer | K::Fun | K::ObjectDeclaration | K::Property) {
            continue;
        }
        let Some(parent) = tree.parent_of(n) else { continue };
        let pk = tree.k(parent);
        if first_in_body(f, n, parent) {
            continue;
        }
        let prev = prev_code_sibling(f, n);
        if k == K::Property {
            let consecutive = match prev {
                Some(Elem::Node(p)) => property_related(tree.k(p)) || property_related(pk),
                Some(Elem::Tok(_)) => property_related(pk),
                None => false,
            };
            if consecutive || pk == K::Block || pk == K::When {
                continue;
            }
        }
        if k == K::Fun {
            if let Some(Elem::Tok(t)) = prev {
                if matches!(f.tok(t).kind, T::Eq | T::Return) {
                    continue;
                }
            }
            if pk == K::ValueArgument {
                continue;
            }
        }
        if k == K::ObjectDeclaration && pk == K::ObjectLiteral {
            continue;
        }
        let start = psi_start(f, n);
        let first = tree.tok_start[n as usize];
        let gap_start = match first.checked_sub(1) {
            Some(p) => f.tok(p).end,
            None => 0,
        };
        let mut before = None;
        each_gap_leaf(f, gap_start, start, |l| before = Some(l));
        let ws_text = before.filter(|l| l.is_ws()).map(|l| {
            let t = l.text(f);
            if l.start(f) == 0 {
                t.strip_prefix(b"\xEF\xBB\xBF".as_slice()).unwrap_or(t)
            } else {
                t
            }
        });
        let nothing = first == 0 && (before.is_none() || ws_text.is_some_and(|t| t.is_empty()));
        if nothing || ws_text.is_some_and(|t| t.starts_with(b"\n\n")) {
            continue;
        }
        if supp.suppressed(start, "standard:blank-line-before-declaration") {
            continue;
        }
        let replacement = format!("\n{}", indent20(f, start));
        upsert_ws_before(f, start, replacement, edits);
    }
}

fn first_ws_after(f: &KtFile, t: u32, end: u32) -> Option<(u32, u32)> {
    let mut j = t;
    while j < end {
        let from = f.tok(j).end;
        let to = f.tok(j + 1).start;
        let mut found = None;
        each_gap_leaf(f, from, to, |l| {
            if found.is_none() {
                if let Leaf::Ws(s, e) = l {
                    found = Some((s, e));
                }
            }
        });
        if found.is_some() {
            return found;
        }
        j += 1;
    }
    None
}

pub(super) fn fix_blank_line_between_when_conditions(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    let ec = EcView { props };
    let allow_blank = ec.bool("ij_kotlin_line_break_after_multiline_when_entry", true);
    for n in 0..tree.len() {
        if tree.k(n) != K::When {
            continue;
        }
        let entries: Vec<u32> = tree.children(n).filter(|&c| tree.k(c) == K::WhenEntry && !is_empty(f, c)).collect();
        if entries.len() < 2 {
            continue;
        }
        let multiline = entries.iter().any(|&e| {
            let (s, en) = f.span(e);
            if text(f, s, en).contains(&b'\n') {
                return true;
            }
            let mut l = prev_leaf_of_tok(f, tree.tok_start[e as usize]);
            while let Some(x) = l {
                if !x.is_ws() {
                    break;
                }
                l = prev_leaf(f, x);
            }
            l.is_some_and(|x| x.is_comment())
        });
        let add = multiline && allow_blank;
        let end = tree.tok_end[n as usize];
        for &e in entries.iter().skip(1) {
            let Some(t) = tree.tok_start[e as usize].checked_sub(1) else { continue };
            let Some((ws_s, ws_e)) = first_ws_after(f, t, end) else { continue };
            let ws = text(f, ws_s, ws_e);
            let nls = ws.iter().filter(|&&c| c == b'\n').count();
            let blank = nls > 1;
            if add && !blank {
                if supp.suppressed(ws_s + 1, "standard:blank-line-between-when-conditions") {
                    continue;
                }
                let replacement = if let Some(last_nl) = ws.iter().rposition(|&b| b == b'\n') {
                    let Ok(tail) = std::str::from_utf8(&ws[last_nl + 1..]) else { continue };
                    format!("\n\n{tail}")
                } else {
                    format!("\n{}", indent20(f, f.span(e).0))
                };
                edits.push(Edit { start: ws_s as usize, end: ws_e as usize, replacement });
            } else if !add && blank {
                if supp.suppressed(ws_s + 1, "standard:blank-line-between-when-conditions") {
                    continue;
                }
                if let Some(last_nl) = ws.iter().rposition(|&b| b == b'\n') {
                    let Ok(tail) = std::str::from_utf8(&ws[last_nl + 1..]) else { continue };
                    edits.push(Edit {
                        start: ws_s as usize,
                        end: ws_e as usize,
                        replacement: format!("\n{tail}"),
                    });
                }
            }
        }
    }
}

fn is_decl_or_accessor(k: K) -> bool {
    is_declaration(k) || k == K::PropertyAccessor
}

pub(super) fn fix_spacing_between_declarations_with_annotations(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if !is_decl_or_accessor(tree.k(n)) {
            continue;
        }
        let annotated = tree
            .child(n, K::ModifierList)
            .is_some_and(|m| tree.children(m).any(|c| tree.k(c) == K::AnnotationEntry));
        if !annotated {
            continue;
        }
        let Some(Elem::Node(prev)) = prev_code_sibling(f, n) else { continue };
        if !is_decl_or_accessor(tree.k(prev)) {
            continue;
        }
        let start = psi_start(f, n);
        let first = tree.tok_start[n as usize];
        let Some(prev_tok) = first.checked_sub(1) else { continue };
        let from = f.tok(prev_tok).end;
        let mut blank = false;
        let mut first_ws = None;
        each_gap_leaf(f, from, f.tok(first).start, |l| {
            if let Leaf::Ws(s, e) = l {
                if first_ws.is_none() {
                    first_ws = Some((s, e));
                }
                if s < start && l.text(f).iter().filter(|&&c| c == b'\n').count() > 1 {
                    blank = true;
                }
            }
        });
        if blank {
            continue;
        }
        let Some((at, at_end)) = first_ws else { continue };
        if supp.suppressed(at + 1, "standard:spacing-between-declarations-with-annotations") {
            continue;
        }
        // The first white space after the code before the declaration becomes the blank line:
        // the one before a comment that is not the declaration's own, and the one that follows
        // the code on its line where a comment trails it.
        let replacement = format!("\n{}", indent20(f, start));
        edits.push(Edit { start: at as usize, end: at_end as usize, replacement });
    }
}

pub(super) fn fix_spacing_between_declarations_with_comments(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if !is_declaration(tree.k(n)) {
            continue;
        }
        let start = psi_start(f, n);
        if start >= f.span(n).0 {
            continue;
        }
        let Some(Elem::Node(prev)) = prev_code_sibling(f, n) else { continue };
        if !is_declaration(tree.k(prev)) {
            continue;
        }
        let first = tree.tok_start[n as usize];
        let Some(prev_tok) = first.checked_sub(1) else { continue };
        let gap_start = f.tok(prev_tok).end;
        let mut before = None;
        each_gap_leaf(f, gap_start, start, |l| before = Some(l));
        if let Some(l) = before {
            if l.is_ws() && l.text(f).starts_with(b"\n\n") {
                continue;
            }
        }
        if supp.suppressed(start, "standard:spacing-between-declarations-with-comments") {
            continue;
        }
        let replacement = format!("\n{}", indent20(f, start));
        upsert_ws_before(f, start, replacement, edits);
    }
}
