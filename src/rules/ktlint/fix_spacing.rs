//! Spacing autofixers for ktlint 1.8.0:
//! - `standard:function-return-type-spacing`
//! - `standard:function-type-modifier-spacing`
//! - `standard:function-type-reference-spacing`
//! - `standard:modifier-list-spacing`

use super::enum_wrapping::indent20;
use super::fix::{upsert_ws_after, upsert_ws_before, Edit};
use super::spacing2_util::length_until_newline;
use super::util::*;
use super::{EcView, Suppressions};
use crate::editorconfig::Props;
use crate::kotlin::{KtFile, K, T};
use crate::rules::psi::psi_start;

fn max_line_length_for(props: &Props) -> i32 {
    let ec = EcView { props };
    if ec.get("ktlint_standard_max-line-length").is_some_and(|v| v.eq_ignore_ascii_case("disabled")) {
        return i32::MAX;
    }
    ec.max_line_length()
}

pub(super) fn fix_function_return_type_spacing(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    let max = max_line_length_for(props);
    for n in 0..tree.len() {
        if tree.k(n) != K::Fun {
            continue;
        }
        let Some(colon) = f.own_token(n, T::Colon) else { continue };
        if let Some((s, e)) = ws_before(f, colon) {
            if !supp.suppressed(s, "standard:function-return-type-spacing") {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
            }
        }
        let after = ws_after(f, colon);
        if after.is_some_and(|(s, e)| text(f, s, e) == b" ") {
            continue;
        }
        let back = length_until_newline(f, Leaf::Tok(colon), false);
        let fwd = after.map_or(0, |(s, e)| length_until_newline(f, Leaf::Ws(s, e), true));
        let len = back as i64 + 1 + 1 + fwd as i64;
        if len <= max as i64 && !supp.suppressed(f.tok(colon).start, "standard:function-return-type-spacing") {
            match after {
                Some((s, e)) => {
                    edits.push(Edit { start: s as usize, end: e as usize, replacement: " ".to_string() });
                }
                None => {
                    let end = f.tok(colon).end as usize;
                    edits.push(Edit { start: end, end, replacement: " ".to_string() });
                }
            }
        }
    }
}

pub(super) fn fix_function_type_modifier_spacing(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::FunctionType {
            continue;
        }
        let Some(p) = tree.parent_of(n) else { continue };
        let Some(list) = tree.children(p).take_while(|&c| c != n).last() else { continue };
        if tree.k(list) != K::ModifierList {
            continue;
        }
        let Some(first) = first_tok(f, n) else { continue };
        if tree.tok_end[list as usize] != first {
            continue;
        }
        let prev = prev_leaf_of_tok(f, first);
        let single = matches!(prev, Some(l @ Leaf::Ws(..)) if l.text(f) == b" ");
        if !single && !supp.suppressed(f.tok(first).start, "standard:function-type-modifier-spacing") {
            upsert_ws_before(f, f.tok(first).start, " ".to_string(), edits);
        }
    }
}

pub(super) fn fix_function_type_reference_spacing(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::Fun {
            continue;
        }
        let mut receiver = None;
        let mut params = None;
        for c in tree.children(n) {
            match tree.k(c) {
                K::ValueParameterList => {
                    params = Some(c);
                    break;
                }
                K::TypeReference if receiver.is_none() => receiver = Some(c),
                _ => {}
            }
        }
        let (Some(r), Some(p)) = (receiver, params) else { continue };
        let mut found = Vec::new();
        if let Some(nt) = tree.first_child(r).filter(|&c| tree.k(c) == K::NullableType) {
            if first_tok(f, nt).is_some() && first_tok(f, nt) == first_tok(f, r) {
                let (s, e) = (tree.tok_start[nt as usize], tree.tok_end[nt as usize]);
                let kids: Vec<(u32, u32)> = tree.children(nt).map(|c| (tree.tok_start[c as usize], tree.tok_end[c as usize])).collect();
                for t in s + 1..e {
                    if kids.iter().any(|&(a, b)| a < t && t < b) {
                        continue;
                    }
                    leaves::gap_leaves(f, t, &mut found);
                }
            }
        }
        let (Some(last), Some(first)) = (last_tok(f, r), first_tok(f, p)) else { continue };
        for t in last + 1..=first {
            leaves::gap_leaves(f, t, &mut found);
        }
        for l in found {
            if let Leaf::Ws(s, e) = l {
                if !supp.suppressed(s, "standard:function-type-reference-spacing") {
                    edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ModWhat {
    Annotation,
    ContextReceivers,
    Other,
}

fn select_ws(f: &KtFile, mut l: Option<Leaf>) -> Option<(u32, u32)> {
    while let Some(x) = l {
        match x {
            Leaf::Tok(_) => return None,
            Leaf::Ws(s, e) => {
                if !next_leaf(f, x).is_some_and(|y| y.is_comment()) {
                    return Some((s, e));
                }
            }
            Leaf::Comment(_) => {}
        }
        l = next_leaf(f, x);
    }
    None
}

fn mod_what(k: K) -> ModWhat {
    match k {
        K::AnnotationEntry | K::Annotation => ModWhat::Annotation,
        K::ContextReceiverList => ModWhat::ContextReceivers,
        _ => ModWhat::Other,
    }
}

fn fix_mod_gap(
    f: &KtFile,
    list_node: u32,
    first: Option<Leaf>,
    what: ModWhat,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let Some((s, e)) = select_ws(f, first) else { return };
    let ws = text(f, s, e);
    let nl = ws.contains(&b'\n');
    if nl && prev_leaf(f, Leaf::Ws(s, e)).is_some_and(|p| p.is_comment()) {
        return;
    }
    if supp.suppressed(s, "standard:modifier-list-spacing") {
        return;
    }
    match what {
        ModWhat::Annotation => {
            if ws.windows(2).any(|w| w == b"\n\n") {
                let last_nl = ws.iter().rposition(|&b| b == b'\n').unwrap();
                let Ok(tail) = std::str::from_utf8(&ws[last_nl + 1..]) else { return };
                edits.push(Edit { start: s as usize, end: e as usize, replacement: format!("\n{tail}") });
            } else if !nl && ws != b" " {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: " ".to_string() });
            }
        }
        ModWhat::ContextReceivers => {
            if !nl {
                let ind = indent20(f, psi_start(f, list_node));
                edits.push(Edit { start: s as usize, end: e as usize, replacement: ind });
            }
        }
        ModWhat::Other => {
            if ws != b" " {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: " ".to_string() });
            }
        }
    }
}

pub(super) fn fix_modifier_list_spacing(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::ModifierList {
            continue;
        }
        let (start, end) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
        if end <= start {
            continue;
        }
        let mut elems: Vec<(u32, ModWhat)> = Vec::new();
        let mut kids = tree.children(n).peekable();
        let mut t = start;
        while t < end {
            if let Some(&c) = kids.peek() {
                if tree.tok_start[c as usize] <= t {
                    kids.next();
                    let ce = tree.tok_end[c as usize];
                    if ce > t {
                        elems.push((ce - 1, mod_what(tree.k(c))));
                        t = ce;
                    }
                    continue;
                }
            }
            elems.push((t, ModWhat::Other));
            t += 1;
        }
        let last_what = elems.last().map(|e| e.1).unwrap_or(ModWhat::Other);
        for (i, &(last, w)) in elems.iter().enumerate() {
            if i + 1 == elems.len() {
                break;
            }
            fix_mod_gap(f, n, next_leaf_of_tok(f, last), w, supp, edits);
            let next = last + 1;
            let (from, to) = leaves::gap_before(f, next);
            for c in leaves::comments_in(f, from, to) {
                fix_mod_gap(f, n, next_leaf(f, Leaf::Comment(c)), ModWhat::Other, supp, edits);
            }
        }
        let Some(p) = tree.parent_of(n) else { continue };
        if end < tree.tok_end[p as usize] {
            // If there is no whitespace between an annotation/context-receiver and the next token
            // (e.g. `@Ann()class Foo`), ensure a space/newline after `end - 1` when select_ws finds one.
            let next = next_leaf_of_tok(f, end - 1);
            if matches!(next, Some(Leaf::Tok(_))) && last_what == ModWhat::ContextReceivers {
                if !supp.suppressed(f.tok(end - 1).end, "standard:modifier-list-spacing") {
                    upsert_ws_after(f, f.tok(end - 1).end, indent20(f, psi_start(f, n)), edits);
                }
            } else {
                fix_mod_gap(f, n, next, last_what, supp, edits);
            }
        }
    }
}
