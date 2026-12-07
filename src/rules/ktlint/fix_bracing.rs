//! Bracing and expression-body autofixers for ktlint 1.8.0:
//! - `standard:function-expression-body`
//! - `standard:if-else-bracing`
//! - `standard:multiline-if-else`
//! - `standard:multiline-loop`
//! - `standard:when-entry-bracing`
//! - `standard:if-else-wrapping`

use super::enum_wrapping::{indent20, indent_unit};
use super::fix::{has_comment_between, upsert_ws_before, Edit};
use super::if_else_bracing::has_bracing;
use super::tree_util::{child_of, first_own, own_toks, Elem};
use super::util::*;
use super::{EcView, Suppressions};
use crate::editorconfig::Props;
use crate::kotlin::{KtFile, K, T};
use crate::rules::psi::psi_start;

pub(super) fn fix_function_expression_body(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Block {
            continue;
        }
        if tree.parent_of(n).is_none_or(|p| tree.k(p) != K::Fun) {
            continue;
        }
        if own_toks(f, n).any(|t| !matches!(f.tok(t).kind, T::LBrace | T::RBrace)) {
            continue;
        }
        let mut kids = tree.children(n);
        let Some(stmt) = kids.next() else { continue };
        if kids.next().is_some() {
            continue;
        }
        let kind = tree.k(stmt);
        if kind != K::Return && kind != K::Throw {
            continue;
        }
        let (ss, se) = f.span(stmt);
        let lbrace = tree.tok_start[n as usize];
        let rbrace = tree.tok_end[n as usize] - 1;
        let ts = f.tok(lbrace).end;
        let te = f.tok(rbrace).start;
        if leaves::comments_in(f, ts, te).any(|c| {
            let c = f.lexed.comments[c as usize];
            c.end <= ss || c.start >= se
        }) {
            continue;
        }
        let block_start = f.tok(lbrace).start;
        let block_end = f.tok(rbrace).end;
        if supp.suppressed(block_start, "standard:function-expression-body") {
            continue;
        }
        let replacement = if kind == K::Return {
            let (s, e) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
            if (s..e).filter(|&t| f.tok(t).kind == T::Return).count() > 1 {
                continue;
            }
            let stmt_ts = tree.tok_start[stmt as usize];
            let stmt_te = tree.tok_end[stmt as usize];
            if stmt_te <= stmt_ts + 1 {
                continue;
            }
            // Conservatively skip labeled return (`return@label x`).
            if f.tok(stmt_ts + 1).kind == T::At {
                continue;
            }
            let expr_start = f.tok(stmt_ts + 1).start as usize;
            let Ok(expr_str) = std::str::from_utf8(&f.src[expr_start..se as usize]) else {
                continue;
            };
            format!("= {expr_str}")
        } else {
            let Ok(stmt_str) = std::str::from_utf8(&f.src[ss as usize..se as usize]) else {
                continue;
            };
            format!("= {stmt_str}")
        };
        edits.push(Edit { start: block_start as usize, end: block_end as usize, replacement });
    }
}

/// Find the outermost `if` in an `if ... else if ...` chain so its line indent is used for bracing.
fn outermost_if(f: &KtFile, mut n: u32) -> u32 {
    let tree = f.tree;
    while let Some(p) = tree.parent_of(n) {
        if tree.k(p) == K::Else {
            if let Some(g) = tree.parent_of(p) {
                if tree.k(g) == K::If {
                    n = g;
                    continue;
                }
            }
        }
        break;
    }
    n
}

fn wrap_branch_in_braces(
    f: &KtFile,
    owner_node: u32,
    branch: u32,
    unit: &str,
    rule_id: &str,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let Some(first) = first_tok(f, branch) else { return };
    let (bs, be) = f.span(branch);
    if supp.suppressed(bs, rule_id) {
        return;
    }
    let Some(prev_tok) = first.checked_sub(1) else { return };
    let prev_end = f.tok(prev_tok).end;
    if has_comment_between(f, prev_end, bs) {
        return;
    }
    let Ok(body_str) = std::str::from_utf8(&f.src[bs as usize..be as usize]) else { return };
    let base_ind = indent20(f, f.span(owner_node).0);
    let child_ind = format!("{base_ind}{unit}");
    let mut end = be as usize;
    let mut suffix = String::new();
    // If this branch is followed on a new line by `else` (for `if`) or `while` (for `do`), pull
    // that keyword onto the closing brace line (`} else`, `} while`), matching ktlint.
    let last_t = f.tree.tok_end[branch as usize];
    if (last_t as usize) < f.lexed.toks.len() {
        let next_t = f.tok(last_t);
        let pull_kw = (f.tree.k(branch) == K::Then && next_t.kind == T::Else)
            || (f.tree.k(branch) == K::Body && f.tree.k(owner_node) == K::DoWhile && next_t.kind == T::While);
        if pull_kw && !has_comment_between(f, be, next_t.start) {
            end = next_t.start as usize;
            suffix.push(' ');
        }
    }
    edits.push(Edit {
        start: prev_end as usize,
        end,
        replacement: format!(" {{{child_ind}{body_str}{base_ind}}}{suffix}"),
    });
}

pub(super) fn fix_if_else_bracing(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::If {
            continue;
        }
        let Some(then) = tree.child(n, K::Then) else { continue };
        let Some(els) = tree.child(n, K::Else) else { continue };
        let (Some(_), Some(else_start)) = (first_tok(f, then), first_tok(f, els)) else { continue };
        let parent_bracing = tree
            .parent_of(n)
            .filter(|&p| tree.k(p) == K::Else)
            .and_then(|p| tree.parent_of(p))
            .is_some_and(|g| has_bracing(f, Some(g)));
        let then_b = has_bracing(f, Some(then));
        let else_b = has_bracing(f, Some(els));
        if !(parent_bracing || then_b || else_b) {
            continue;
        }
        let outer = outermost_if(f, n);
        if !then_b {
            wrap_branch_in_braces(f, outer, then, &unit, "standard:if-else-bracing", supp, edits);
        }
        if !else_b {
            let first = tree.first_child(els).filter(|&c| tree.tok_start[c as usize] == else_start);
            if first.is_none_or(|c| tree.k(c) != K::If) {
                wrap_branch_in_braces(f, outer, els, &unit, "standard:if-else-bracing", supp, edits);
            }
        }
    }
}

pub(super) fn fix_multiline_if_else(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if !matches!(tree.k(n), K::Then | K::Else) {
            continue;
        }
        let Some(first) = tree.first_child(n) else { continue };
        let Some(start) = first_tok(f, n) else { continue };
        if tree.tok_start[first as usize] != start {
            continue;
        }
        let fk = tree.k(first);
        if fk == K::Block {
            continue;
        }
        if tree.k(n) == K::Else
            && matches!(fk, K::Binary | K::DotQualified)
            && tree.first_child(first).is_some_and(|c| tree.k(c) == K::If && tree.tok_start[c as usize] == start)
        {
            continue;
        }
        let Some(prev) = prev_leaf_of_tok(f, start) else { continue };
        let Some(parent) = tree.parent_of(n) else { continue };
        if !prev.text(f).contains(&b'\n') {
            if fk == K::If {
                continue;
            }
            let (s, e) = f.span(parent);
            if !text(f, s, e).contains(&b'\n') && tree.parent_of(parent).is_none_or(|g| tree.k(g) != K::Else) {
                continue;
            }
        }
        let outer = outermost_if(f, parent);
        wrap_branch_in_braces(f, outer, n, &unit, "standard:multiline-if-else", supp, edits);
    }
}

pub(super) fn fix_multiline_loop(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Body {
            continue;
        }
        let Some(first) = tree.first_child(n) else { continue };
        let Some(start) = first_tok(f, n) else { continue };
        if tree.tok_start[first as usize] != start || tree.k(first) == K::Block {
            continue;
        }
        let Some(lp) = tree.parent_of(n) else { continue };
        let (s, e) = f.span(lp);
        if text(f, s, e).contains(&b'\n') {
            wrap_branch_in_braces(f, lp, n, &unit, "standard:multiline-loop", supp, edits);
        }
    }
}

struct WhenEntryInfo {
    arrow: u32,
    block: bool,
    multiline: bool,
}

fn when_entry_info(f: &KtFile, e: u32) -> Option<WhenEntryInfo> {
    let tree = f.tree;
    let arrow = own_toks(f, e).find(|&t| f.tok(t).kind == T::Arrow)?;
    let after: Vec<u32> = tree.children(e).filter(|&c| tree.tok_start[c as usize] > arrow && !is_empty(f, c)).collect();
    let block = after.iter().any(|&c| tree.k(c) == K::Block);
    let mut starts: Vec<u32> = after.iter().map(|&c| tree.tok_start[c as usize]).collect();
    starts.extend(own_toks(f, e).filter(|&t| t > arrow));
    let multiline = starts.iter().any(|&t| {
        let (s, en) = leaves::gap_before(f, t);
        let mut nl = false;
        each_gap_leaf(f, s, en, |l| nl |= l.is_ws_with_newline(f));
        nl
    });
    Some(WhenEntryInfo { arrow, block, multiline })
}

pub(super) fn fix_when_entry_bracing(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::When {
            continue;
        }
        let entries: Vec<(u32, Option<WhenEntryInfo>)> = tree
            .children(n)
            .filter(|&c| tree.k(c) == K::WhenEntry)
            .map(|c| (c, when_entry_info(f, c)))
            .collect();
        if !entries.iter().any(|(_, e)| e.as_ref().is_some_and(|e| e.block || e.multiline)) {
            continue;
        }
        for &(entry_node, ref info) in &entries {
            let Some(info) = info else { continue };
            if info.block {
                continue;
            }
            let Some(next) = next_leaf_of_tok(f, info.arrow) else { continue };
            let leaf = if next.is_ws() { next_leaf(f, next) } else { Some(next) };
            let Some(body_first) = leaf else { continue };
            if supp.suppressed(body_first.start(f), "standard:when-entry-bracing") {
                continue;
            }
            let arrow_end = f.tok(info.arrow).end;
            let entry_end = f.span(entry_node).1;
            let body_start = body_first.start(f);
            if body_start > entry_end {
                continue;
            }
            let Ok(body_str) = std::str::from_utf8(&f.src[body_start as usize..entry_end as usize]) else {
                continue;
            };
            let entry_ind = indent20(f, f.span(entry_node).0);
            let child_ind = format!("{entry_ind}{unit}");
            edits.push(Edit {
                start: arrow_end as usize,
                end: entry_end as usize,
                replacement: format!(" {{{child_ind}{body_str}{entry_ind}}}"),
            });
        }
    }
}

fn start_of_elem(f: &KtFile, e: Elem) -> u32 {
    match e {
        Elem::Node(n) => f.span(n).0,
        Elem::Tok(t) => f.tok(t).start,
    }
}

fn first_tok_of_elem(f: &KtFile, e: Elem) -> Option<u32> {
    match e {
        Elem::Node(n) => first_tok(f, n),
        Elem::Tok(t) => Some(t),
    }
}

fn fix_if_else_branch_wrap(
    f: &KtFile,
    outer_if: u32,
    x: Elem,
    multiline: bool,
    unit: &str,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    let Some(first) = first_tok_of_elem(f, x) else { return };
    let next_code = match x {
        Elem::Node(_) => Some(first),
        Elem::Tok(t) => (t + 1 < tok_count(f)).then_some(t + 1),
    };
    let next_kind = next_code.map(|t| f.tok(t).kind);
    let is_else = matches!(x, Elem::Tok(_)) || matches!(x, Elem::Node(n) if tree.k(n) == K::Else);
    if multiline {
        if is_else && next_kind == Some(T::If) {
            return;
        }
        if matches!(x, Elem::Tok(t) if t > 0 && f.tok(t - 1).kind == T::RBrace) {
            return;
        }
        if matches!(x, Elem::Tok(_)) && next_kind == Some(T::LBrace) {
            return;
        }
    } else if matches!(x, Elem::Node(n) if tree.k(n) == K::Else) && next_kind == Some(T::If) {
        return;
    }
    let base_ind = indent20(f, f.span(outer_if).0);
    let child_ind = format!("{base_ind}{unit}");
    let block = match x {
        Elem::Node(n) => tree.child(n, K::Block).filter(|&b| tree.tok_start[b as usize] == tree.tok_start[n as usize]),
        Elem::Tok(_) => None,
    };
    if let Some(b) = block {
        let lbrace = tree.tok_start[b as usize];
        let mut cur = next_leaf_of_tok(f, lbrace);
        while let Some(l) = cur {
            match l {
                Leaf::Comment(_) => {}
                Leaf::Ws(s, e) => {
                    let before_comment = !l.text(f).contains(&b'\n') && next_leaf(f, l).is_some_and(|n| n.is_comment());
                    if !before_comment {
                        if !l.text(f).contains(&b'\n') && !supp.suppressed(s, "standard:if-else-wrapping") {
                            edits.push(Edit { start: s as usize, end: e as usize, replacement: child_ind });
                        }
                        return;
                    }
                }
                Leaf::Tok(t) => {
                    let s = match child_of(f, b, t) {
                        Elem::Node(c) => psi_start(f, c),
                        Elem::Tok(t) => f.tok(t).start,
                    };
                    if !supp.suppressed(s, "standard:if-else-wrapping") {
                        upsert_ws_before(f, s, child_ind, edits);
                    }
                    return;
                }
            }
            cur = next_leaf(f, l);
        }
        return;
    }
    if !prev_leaf_of_tok(f, first).is_some_and(|l| l.is_ws_with_newline(f)) {
        let off = start_of_elem(f, x);
        if !supp.suppressed(off, "standard:if-else-wrapping") {
            let ind = if matches!(x, Elem::Tok(_)) { base_ind } else { child_ind };
            upsert_ws_before(f, off, ind, edits);
        }
    }
}

pub(super) fn fix_if_else_wrapping(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::If {
            continue;
        }
        let mut outer = n;
        let mut p = tree.parent_of(n);
        while let Some(q) = p {
            if !matches!(tree.k(q), K::If | K::Then | K::Else) {
                break;
            }
            outer = q;
            p = tree.parent_of(q);
        }
        let (os, oe) = f.span(outer);
        let multiline = text(f, os, oe).contains(&b'\n');
        let first_child_is_if = |k: K| {
            tree.child(outer, k)
                .and_then(|b| tree.first_child(b).filter(|&c| tree.tok_start[c as usize] == tree.tok_start[b as usize]))
                .is_some_and(|c| tree.k(c) == K::If)
        };
        let nested = first_child_is_if(K::Then) || first_child_is_if(K::Else);
        if !(multiline || nested) {
            continue;
        }
        if let Some(t) = tree.child(n, K::Then) {
            fix_if_else_branch_wrap(f, outer, Elem::Node(t), multiline, &unit, supp, edits);
        }
        if let Some(e) = first_own(f, n, T::Else) {
            fix_if_else_branch_wrap(f, outer, Elem::Tok(e), multiline, &unit, supp, edits);
        }
        if let Some(e) = tree.child(n, K::Else) {
            fix_if_else_branch_wrap(f, outer, Elem::Node(e), multiline, &unit, supp, edits);
        }
    }
}
