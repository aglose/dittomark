//! Wrapping, annotation, enum, statement, and string-template autofixers for ktlint 1.8.0:
//! - `standard:chain-wrapping`
//! - `standard:enum-wrapping`
//! - `standard:statement-wrapping`
//! - `standard:annotation`
//! - `standard:string-template-indent`
//! - `standard:property-wrapping`
//! - `standard:parameter-wrapping`
//! - `standard:context-receiver-wrapping`
//! - `standard:context-receiver-list-wrapping`
//! - `standard:binary-expression-wrapping`
//! - `standard:multiline-expression-wrapping`

use super::context_receiver_wrapping::{indent_len, is_parameter_function_type};
use super::enum_wrapping::{indent20, indent_unit};
use super::fix::{has_comment_between, upsert_ws_after, upsert_ws_before, Edit};
use super::line_util as line;
use super::multiline_expression_wrapping::body_expression_wrapping;
use super::spacing2_util::{psi_range, u16_len};
use super::tree_util::{child_of, first_own, last_own, own_toks, prev_code_sibling, Elem};
use super::util::*;
use super::{CodeStyle, EcView, Suppressions};
use crate::editorconfig::Props;
use crate::kotlin::token::CommentKind;
use crate::kotlin::{KtFile, Soft, K, T};
use crate::rules::psi::psi_start;

fn max_line_length_for(props: &Props) -> i32 {
    super::wrapping_max_line_length(props)
}

// ---------------------------------------------------------------------------------------------
// standard:chain-wrapping

fn is_operation(k: T) -> bool {
    matches!(
        k,
        T::As
            | T::AsSafe
            | T::Is
            | T::In
            | T::Dot
            | T::PlusPlus
            | T::MinusMinus
            | T::ExclExcl
            | T::Mul
            | T::Plus
            | T::Minus
            | T::Excl
            | T::Div
            | T::Perc
            | T::Lt
            | T::Gt
            | T::LtEq
            | T::GtEq
            | T::EqEqEq
            | T::ExclEqEq
            | T::EqEq
            | T::ExclEq
            | T::AndAnd
            | T::OrOr
            | T::SafeAccess
            | T::Elvis
            | T::Range
            | T::RangeUntil
            | T::Eq
            | T::MulEq
            | T::DivEq
            | T::PercEq
            | T::PlusEq
            | T::MinusEq
            | T::NotIn
            | T::NotIs
            | T::Ident
    )
}

pub(super) fn fix_chain_wrapping(
    f: &KtFile,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let n_toks = tok_count(f);
    for t in 1..n_toks {
        let k = f.tok(t).kind;
        if matches!(k, T::Dot | T::SafeAccess | T::Elvis) {
            if t + 1 >= n_toks {
                continue;
            }
            let Some(ws_after_tok @ Leaf::Ws(ws_s, ws_e)) = prev_leaf_of_tok(f, t + 1) else {
                continue;
            };
            if !ws_after_tok.is_ws_with_newline(f) {
                continue;
            }
            if k == T::Elvis
                && next_leaf_of_tok(f, t)
                    .is_some_and(|l| l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n')))
            {
                continue;
            }
            let prev_end = f.tok(t - 1).end;
            let next_start = f.tok(t + 1).start;
            if has_comment_between(f, prev_end, next_start) {
                continue;
            }
            if supp.suppressed(f.tok(t).start, "standard:chain-wrapping") {
                continue;
            }
            let Ok(ws_str) = std::str::from_utf8(text(f, ws_s, ws_e)) else { continue };
            let Ok(tok_str) = std::str::from_utf8(f.tok_text(t)) else { continue };
            let trailing = if k == T::Elvis { " " } else { "" };
            edits.push(Edit {
                start: prev_end as usize,
                end: next_start as usize,
                replacement: format!("{ws_str}{tok_str}{trailing}"),
            });
            continue;
        }
        if !matches!(k, T::Mul | T::Div | T::Perc | T::AndAnd | T::OrOr | T::Plus | T::Minus) {
            continue;
        }
        if k == T::Mul {
            let p = f.tok(t - 1).kind;
            if matches!(p, T::LPar | T::Comma | T::LBrace | T::Else) || is_operation(p) {
                continue;
            }
        }
        if matches!(k, T::Plus | T::Minus) {
            let o = owner(f, t);
            if f.tree.k(o) == K::OperationRef && f.tree.parent_of(o).is_some_and(|p| f.tree.k(p) == K::Prefix) {
                continue;
            }
        }
        let Some(ws_before_tok @ Leaf::Ws(ws_s, ws_e)) = prev_leaf_of_tok(f, t) else {
            continue;
        };
        if !ws_before_tok.is_ws_with_newline(f) || t + 1 >= n_toks {
            continue;
        }
        let prev_end = f.tok(t - 1).end;
        let next_start = f.tok(t + 1).start;
        if has_comment_between(f, prev_end, next_start) {
            continue;
        }
        if supp.suppressed(f.tok(t).start, "standard:chain-wrapping") {
            continue;
        }
        let Ok(ws_str) = std::str::from_utf8(text(f, ws_s, ws_e)) else { continue };
        let Ok(tok_str) = std::str::from_utf8(f.tok_text(t)) else { continue };
        edits.push(Edit {
            start: prev_end as usize,
            end: next_start as usize,
            replacement: format!(" {tok_str}{ws_str}"),
        });
    }
}

// ---------------------------------------------------------------------------------------------
// standard:enum-wrapping

pub(super) fn fix_enum_wrapping(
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
    for class in 0..tree.len() {
        if tree.k(class) != K::Class || !crate::rules::psi::is_enum(f, class) {
            continue;
        }
        let Some(body) = tree.child(class, K::ClassBody) else { continue };
        let Some(lbrace) = first_tok(f, body) else { continue };
        let body_start = f.tok(lbrace).start;
        let child_indent = indent20(f, body_start) + &unit;
        let class_indent = indent20(f, psi_start(f, class));
        let entries: Vec<u32> = tree.children(body).filter(|&c| tree.k(c) == K::EnumEntry).collect();

        let mut comment_before = false;
        if let Some(&first) = entries.first() {
            let stop = psi_start(f, first);
            let mut cur = next_leaf_of_tok(f, lbrace);
            while let Some(l) = cur {
                if l.start(f) >= stop {
                    break;
                }
                if l.is_comment() {
                    if prev_leaf(f, l).is_none_or(|p| p.text(f) != child_indent.as_bytes()) {
                        if !supp.suppressed(body_start, "standard:enum-wrapping") {
                            upsert_ws_before(f, l.start(f), child_indent.clone(), edits);
                        }
                        comment_before = true;
                    }
                    break;
                }
                cur = next_leaf(f, l);
            }
        }
        let (bs, be) = f.span(body);
        let multiline = text(f, bs, be).contains(&b'\n');
        let annotated = entries
            .iter()
            .any(|&e| tree.child(e, K::ModifierList).is_some_and(|m| tree.children(m).any(|a| tree.k(a) == K::AnnotationEntry)));
        let commented = tree.children(body).any(|c| {
            let (s, e) = psi_range(f, c);
            leaves::comments_in(f, s, e).any(|i| super::comment_util::comment_parent_bound(f, i) == c)
        });
        if comment_before || multiline || annotated || commented {
            for &e in &entries {
                let s = psi_start(f, e);
                let mut cur = line::leaf_at(f, s).and_then(|l| prev_leaf(f, l));
                while let Some(l) = cur {
                    if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
                        break;
                    }
                    cur = prev_leaf(f, l);
                }
                if cur.is_some_and(|l| !l.is_ws_with_newline(f)) && !supp.suppressed(s, "standard:enum-wrapping") {
                    upsert_ws_before(f, s, child_indent.clone(), edits);
                }
            }
            if let Some(rbrace) = last_own(f, body, T::RBrace) {
                if prev_leaf_of_tok(f, rbrace).is_none_or(|l| l.text(f) != class_indent.as_bytes())
                    && !supp.suppressed(f.tok(rbrace).start, "standard:enum-wrapping")
                {
                    upsert_ws_before(f, f.tok(rbrace).start, class_indent.clone(), edits);
                }
            }
        }
        if let Some(&last) = entries.last() {
            let end = psi_range(f, last).1;
            let mut cur = line::leaf_at(f, end);
            while let Some(l) = cur {
                if !l.is_comment() {
                    break;
                }
                cur = next_leaf(f, l);
            }
            if let Some(l) = cur {
                let next_code = match l {
                    Leaf::Tok(t) => Some(t),
                    _ => {
                        let mut x = next_leaf(f, l);
                        while let Some(y) = x {
                            if let Leaf::Tok(_) = y {
                                break;
                            }
                            x = next_leaf(f, y);
                        }
                        match x {
                            Some(Leaf::Tok(t)) => Some(t),
                            _ => None,
                        }
                    }
                };
                let is_rbrace = |t: u32| f.tok(t).kind == T::RBrace && is_own(f, body, t);
                let next_is_rbrace = match l {
                    Leaf::Tok(t) => {
                        let after = match child_of(f, body, t) {
                            Elem::Node(c) => tree.tok_end[c as usize],
                            Elem::Tok(t) => t + 1,
                        };
                        (after as usize) < f.lexed.toks.len() && is_rbrace(after)
                    }
                    _ => next_code.is_some_and(is_rbrace),
                };
                if !next_is_rbrace {
                    let expected = format!("\n{class_indent}{unit}");
                    let cur_text = match l {
                        Leaf::Ws(s, e) => text(f, s, e),
                        _ => b"",
                    };
                    if cur_text != expected.as_bytes() && !supp.suppressed(l.start(f) + 1, "standard:enum-wrapping") {
                        match l {
                            Leaf::Ws(s, e) => {
                                edits.push(Edit { start: s as usize, end: e as usize, replacement: expected });
                            }
                            _ => {
                                edits.push(Edit { start: l.start(f) as usize, end: l.start(f) as usize, replacement: expected });
                            }
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:statement-wrapping

fn closed_range_has_nl(f: &KtFile, a: u32, b: u32) -> bool {
    text(f, f.tok(a).start, f.tok(b).end).contains(&b'\n')
}

fn lambda_block_elements(f: &KtFile, fl: u32) -> usize {
    let tree = f.tree;
    let Some(b) = tree.child(fl, K::Block) else { return 0 };
    let mut n = tree.children(b).count() + own_toks(f, b).count();
    let after = first_own(f, fl, T::Arrow).or_else(|| first_own(f, fl, T::LBrace));
    let rbrace = last_own(f, fl, T::RBrace);
    if let (Some(a), Some(r)) = (after, rbrace) {
        let (from, to) = (f.tok(a).end, f.tok(r).start);
        for c in leaves::comments_in(f, from, to) {
            let cm = f.lexed.comments[c as usize];
            let inside = tree.children(b).any(|s| {
                let (ss, se) = f.span(s);
                cm.start >= ss && cm.end <= se
            });
            if !inside {
                n += 1;
            }
        }
    }
    n
}

fn enum_on_one_line(f: &KtFile, class: u32) -> bool {
    let tree = f.tree;
    let Some(m) = tree.child(class, K::ModifierList) else { return false };
    let (ms, me) = f.span(m);
    let mut start = None;
    let mut cur = line::leaf_at(f, ms);
    while let Some(l) = cur {
        if l.start(f) >= me {
            break;
        }
        match l {
            Leaf::Ws(..) => {}
            Leaf::Comment(_) => {
                start = Some(l.start(f));
                break;
            }
            Leaf::Tok(t) => match child_of(f, m, t) {
                Elem::Node(c) if tree.k(c) == K::AnnotationEntry => {
                    cur = next_leaf_of_tok(f, tree.tok_end[c as usize] - 1);
                    continue;
                }
                _ => {
                    start = Some(l.start(f));
                    break;
                }
            },
        }
        cur = next_leaf(f, l);
    }
    let Some(s) = start else { return false };
    let e = psi_range(f, class).1;
    !text(f, s, e).contains(&b'\n')
}

pub(super) fn fix_statement_wrapping(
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
    for raw_n in 0..tree.len() {
        if !matches!(tree.k(raw_n), K::Block | K::ClassBody | K::When) {
            continue;
        }
        let n = match tree.parent_of(raw_n) {
            Some(p) if tree.k(raw_n) == K::Block && tree.k(p) == K::FunctionLiteral => p,
            _ => raw_n,
        };
        let Some(lbrace) = first_own(f, n, T::LBrace) else { continue };
        if lbrace + 1 >= tok_count(f) || f.tok(lbrace + 1).kind == T::RBrace {
            continue;
        }
        if tree.k(n) == K::FunctionLiteral {
            let (s, e) = f.span(n);
            if !text(f, s, e).contains(&b'\n') && lambda_block_elements(f, n) <= 1 {
                continue;
            }
        }
        if let Some(class) = tree.parent_of(n).filter(|&p| tree.k(p) == K::Class && crate::rules::psi::is_enum(f, p)) {
            if enum_on_one_line(f, class) {
                continue;
            }
        }
        let lbrace_or_arrow = if tree.k(n) == K::FunctionLiteral && tree.child(n, K::ValueParameterList).is_some() {
            match first_own(f, n, T::Arrow) {
                Some(a) => a,
                None => continue,
            }
        } else {
            lbrace
        };
        let base_ind = indent20(f, f.tok(lbrace).start);
        let child_ind = format!("{base_ind}{unit}");
        if lbrace_or_arrow + 1 < tok_count(f) {
            let next = lbrace_or_arrow + 1;
            if !closed_range_has_nl(f, lbrace_or_arrow, next)
                && !supp.suppressed(f.tok(next).start, "standard:statement-wrapping")
            {
                upsert_ws_before(f, f.tok(next).start, child_ind.clone(), edits);
            }
        }
        if let Some(rbrace) = last_own(f, n, T::RBrace) {
            if rbrace > 0
                && !closed_range_has_nl(f, rbrace - 1, rbrace)
                && !supp.suppressed(f.tok(rbrace).start, "standard:statement-wrapping")
            {
                upsert_ws_before(f, f.tok(rbrace).start, base_ind, edits);
            }
        }
    }
    let n_toks = tok_count(f);
    for t in 1..n_toks.saturating_sub(1) {
        if f.tok(t).kind != T::Semi {
            continue;
        }
        let prev = t - 1;
        let next = t + 1;
        let o = owner(f, prev);
        let o = if tree.k(o) == K::Name { tree.parent_of(o).unwrap_or(o) } else { o };
        if tree.k(o) == K::EnumEntry && f.tok(next).kind == T::RBrace {
            continue;
        }
        // If this `;` sits on the same line as its enclosing block/body `{`, let the `{` wrap first
        // so the next pass sees the true indented line of the statement.
        let semi_owner = owner(f, t);
        if matches!(tree.k(semi_owner), K::Block | K::ClassBody | K::When) {
            if let Some(lb) = first_own(f, semi_owner, T::LBrace) {
                if !closed_range_has_nl(f, lb, t) {
                    continue;
                }
            }
        }
        if !closed_range_has_nl(f, prev, next) && !supp.suppressed(f.tok(t).start + 1, "standard:statement-wrapping") {
            let ind = indent20(f, f.tok(t).start);
            upsert_ws_before(f, f.tok(next).start, ind, edits);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:annotation

const ANN_PROP: &str = "ktlint_annotation_handle_annotations_with_parameters_same_as_annotations_without_parameters";

struct AnnCfg {
    official: bool,
    all: bool,
    names: Vec<String>,
}

fn ann_cfg(props: &Props) -> AnnCfg {
    let p = EcView { props };
    let official = p.code_style() == CodeStyle::KtlintOfficial;
    let mut names: Vec<String> = p
        .get(ANN_PROP)
        .map(|v| v.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
        .unwrap_or_default();
    if names.is_empty() {
        names.push("unset".to_string());
    }
    AnnCfg { official, all: names.iter().any(|n| n == "*"), names }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnnItem {
    Ws(u32, u32),
    Comment,
    Node(u32),
    Tok(u32),
}

fn ann_items(f: &KtFile, p: u32) -> Vec<AnnItem> {
    let tree = f.tree;
    let mut out = Vec::new();
    let (start, end) = (tree.tok_start[p as usize], tree.tok_end[p as usize]);
    let mut kids = tree.children(p).filter(|&c| !is_empty(f, c)).peekable();
    let mut t = start;
    while t < end {
        if t > start {
            each_gap_leaf(f, f.tok(t - 1).end, f.tok(t).start, |l| {
                out.push(match l {
                    Leaf::Ws(s, e) => AnnItem::Ws(s, e),
                    _ => AnnItem::Comment,
                });
            });
        }
        match kids.peek() {
            Some(&c) if tree.tok_start[c as usize] <= t => {
                kids.next();
                out.push(AnnItem::Node(c));
                t = t.max(tree.tok_end[c as usize]);
            }
            _ => {
                out.push(AnnItem::Tok(t));
                t += 1;
            }
        }
    }
    out
}

impl AnnItem {
    fn ws_newline(self, f: &KtFile) -> bool {
        matches!(self, AnnItem::Ws(s, e) if text(f, s, e).contains(&b'\n'))
    }
    fn entry(self, f: &KtFile) -> Option<u32> {
        match self {
            AnnItem::Node(n) if f.tree.k(n) == K::AnnotationEntry => Some(n),
            _ => None,
        }
    }
}

fn ann_identifier<'a>(f: &KtFile<'a>, e: u32) -> Option<&'a [u8]> {
    let tree = f.tree;
    let ty = tree.child(e, K::TypeReference)?;
    let user = tree.child(ty, K::UserType)?;
    let name = tree.child(user, K::NameRef)?;
    Some(f.text(name))
}

fn ann_should_be_wrapped(f: &KtFile, c: &AnnCfg, n: u32) -> bool {
    if c.all {
        return false;
    }
    let tree = f.tree;
    if tree.k(n) != K::AnnotationEntry || tree.child(n, K::ValueArgumentList).is_none() {
        return false;
    }
    let id = ann_identifier(f, n).map(|b| String::from_utf8_lossy(b).into_owned());
    !id.is_some_and(|id| c.names.iter().any(|x| *x == id))
}

fn ann_receiver_target(f: &KtFile, e: u32) -> bool {
    let mut toks = own_toks(f, e);
    let (Some(a), Some(b), Some(c)) = (toks.next(), toks.next(), toks.next()) else { return false };
    f.tok(a).kind == T::At && f.tok_text(b) == b"receiver" && f.tok(c).kind == T::Colon
}

fn ann_in_param_or_arg(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let gp = tree.parent_of(n).and_then(|p| tree.parent_of(p)).map(|g| tree.k(g));
    matches!(gp, Some(K::ValueParameter | K::ValueArgument))
}

fn ann_preceded_on_same_line(f: &KtFile, before: &[AnnItem]) -> bool {
    before.iter().take_while(|x| !x.ws_newline(f)).any(|x| x.entry(f).is_some())
}

fn ann_preceded_by_plain_on_same_line(f: &KtFile, c: &AnnCfg, before: &[AnnItem]) -> bool {
    let wrapped = |x: &AnnItem| matches!(x, AnnItem::Node(n) if ann_should_be_wrapped(f, c, *n));
    before.iter().take_while(|x| !x.ws_newline(f) && !wrapped(x)).any(|x| x.entry(f).is_some() && !wrapped(x))
}

fn ann_should_wrap(f: &KtFile, c: &AnnCfg, list: u32) -> bool {
    let tree = f.tree;
    let kids = ann_items(f, list);
    let entries: Vec<u32> = kids.iter().filter_map(|x| x.entry(f)).collect();
    if entries.iter().any(|&e| ann_should_be_wrapped(f, c, e) && !ann_in_param_or_arg(f, e) && !ann_receiver_target(f, e)) {
        return true;
    }
    if let Some(&last) = entries.last() {
        if !ann_in_param_or_arg(f, last) {
            let i = kids.iter().position(|&x| x == AnnItem::Node(last)).unwrap_or(0);
            let before: Vec<AnnItem> = kids[..i].iter().rev().copied().collect();
            if ann_preceded_on_same_line(f, &before) {
                return true;
            }
        }
    }
    if c.official && !entries.is_empty() {
        if let Some(p) = tree.parent_of(list) {
            let after = tree.tok_end[list as usize];
            if after < tree.tok_end[p as usize] {
                if let Elem::Tok(t) = child_of(f, p, after) {
                    if f.tok(t).soft() == Soft::Constructor {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn ann_after_class_param_list(f: &KtFile, prev: Option<Leaf>) -> bool {
    let tree = f.tree;
    let Some(Leaf::Ws(s, _)) = prev else { return false };
    let t = f.lexed.toks.partition_point(|x| x.start < s) as u32;
    let Some(a) = t.checked_sub(1) else { return false };
    let parent = super::tree_util::common_parent(f, a, t);
    if tree.k(parent) != K::Class {
        return false;
    }
    if f.tok(a).kind != T::Colon || child_of(f, parent, a) != Elem::Tok(a) {
        return false;
    }
    let Some(rpar) = a.checked_sub(1) else { return false };
    if f.tok(rpar).kind != T::RPar {
        return false;
    }
    prev_leaf_of_tok(f, rpar).is_some_and(|l| l.is_ws_with_newline(f))
}

pub(super) fn fix_annotation(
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
    let c = ann_cfg(props);
    let tree = f.tree;
    for n in 0..tree.len() {
        match tree.k(n) {
            K::FileAnnotationList | K::ModifierList | K::Annotated => {
                if !is_empty(f, n) && ann_should_wrap(f, &c, n) {
                    let list_ind = indent20(f, psi_start(f, n));
                    let kids = ann_items(f, n);
                    let mut index = 0usize;
                    for (i, x) in kids.iter().enumerate() {
                        let Some(e) = x.entry(f) else { continue };
                        let before: Vec<AnnItem> = kids[..i].iter().rev().copied().collect();
                        if !(ann_should_be_wrapped(f, &c, e) || !ann_preceded_by_plain_on_same_line(f, &c, &before)) {
                            continue;
                        }
                        let first = index == 0;
                        index += 1;
                        let prev = prev_leaf_of_tok(f, tree.tok_start[e as usize]);
                        let Some(p) = prev else { continue };
                        if first && c.official && ann_after_class_param_list(f, prev) {
                            continue;
                        }
                        if !p.is_ws_with_newline(f) && !supp.suppressed(p.start(f), "standard:annotation") {
                            upsert_ws_before(f, f.span(e).0, list_ind.clone(), edits);
                        }
                    }
                    if let Some(last) = kids.iter().rev().find_map(|x| x.entry(f)) {
                        let next = tree.tok_end[last as usize];
                        if next < tok_count(f) {
                            if let Some(p) = prev_leaf_of_tok(f, next) {
                                if !p.is_ws_with_newline(f) && !supp.suppressed(p.start(f), "standard:annotation") {
                                    upsert_ws_before(f, f.tok(next).start, list_ind.clone(), edits);
                                }
                            }
                        }
                    }
                    if tree.k(n) == K::Annotated {
                        let end = tree.tok_end[n as usize];
                        let parent = tree.parent_of(n);
                        let op_next = parent.is_some_and(|p| {
                            end < tree.tok_end[p as usize]
                                && matches!(child_of(f, p, end), Elem::Node(x) if tree.k(x) == K::OperationRef)
                        });
                        if !op_next && end < tok_count(f) {
                            if let Some(p) = prev_leaf_of_tok(f, end) {
                                if !p.is_ws_with_newline(f) && !supp.suppressed(p.start(f), "standard:annotation") {
                                    upsert_ws_before(f, f.tok(end).start, list_ind, edits);
                                }
                            }
                        }
                    }
                }
                if tree.k(n) == K::FileAnnotationList {
                    let next = tree.tok_end[n as usize];
                    if !is_empty(f, n) && next < tok_count(f) {
                        let mut ws = None;
                        each_gap_leaf(f, f.tok(next - 1).end, f.tok(next).start, |l| {
                            if l.is_ws() {
                                ws = Some(l);
                            }
                        });
                        if !ws.is_some_and(|l| l.text(f) == b"\n\n")
                            && !supp.suppressed(f.tok(next).start, "standard:annotation")
                        {
                            upsert_ws_before(f, f.tok(next).start, "\n\n".to_string(), edits);
                        }
                    }
                }
            }
            K::AnnotationEntry => {
                let Some(p) = tree.parent_of(n) else { continue };
                let kids = ann_items(f, p);
                let Some(me) = kids.iter().position(|&x| x == AnnItem::Node(n)) else { continue };
                let before: Vec<AnnItem> = kids[..me].iter().rev().copied().collect();
                if !ann_preceded_on_same_line(f, &before) {
                    continue;
                }
                let Some(first) = kids.iter().position(|x| x.entry(f).is_some()) else { continue };
                if first < me
                    && kids[first + 1..me].iter().any(|x| x.ws_newline(f))
                    && !supp.suppressed(f.span(n).0, "standard:annotation")
                {
                    upsert_ws_before(f, f.span(n).0, indent20(f, psi_start(f, p)), edits);
                }
            }
            K::TypeArgumentList => {
                let wrap = tree
                    .children(n)
                    .filter(|&p| tree.k(p) == K::TypeProjection)
                    .filter_map(|p| tree.child(p, K::TypeReference))
                    .filter_map(|r| tree.child(r, K::ModifierList))
                    .any(|m| ann_should_wrap(f, &c, m));
                if !wrap {
                    continue;
                }
                let base_ind = indent20(f, f.span(n).0);
                let child_ind = format!("{base_ind}{unit}");
                for p in tree.children(n).filter(|&p| tree.k(p) == K::TypeProjection) {
                    let Some(s) = first_tok(f, p) else { continue };
                    let bad = !prev_leaf_of_tok(f, s).is_some_and(|l| l.is_ws_with_newline(f));
                    if bad && !supp.suppressed(f.tok(s).start.saturating_sub(1), "standard:annotation") {
                        upsert_ws_before(f, f.tok(s).start, child_ind.clone(), edits);
                    }
                }
                if let Some(gt) = own_toks(f, n).find(|&t| f.tok(t).kind == T::Gt) {
                    let bad = !prev_leaf_of_tok(f, gt).is_some_and(|l| l.is_ws_with_newline(f));
                    if bad && !supp.suppressed(f.tok(gt).start, "standard:annotation") {
                        upsert_ws_before(f, f.tok(gt).start, base_ind, edits);
                    }
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:string-template-indent

fn is_blank_str(s: &str) -> bool {
    s.chars().all(kt_whitespace)
}

fn indent_len_str(s: &str) -> usize {
    s.chars().position(|c| !kt_whitespace(c)).unwrap_or(s.chars().count())
}

fn split_indent_at_str(s: &str, index: usize) -> (String, String) {
    let first_non_ws = indent_len_str(s);
    let at = first_non_ws.min(index);
    let indent: String = s.chars().take(at).collect();
    let rest: String = s.chars().skip(at).collect();
    (indent, rest)
}

fn leaf_parent_node(f: &KtFile, l: Leaf) -> Option<u32> {
    match l {
        Leaf::Tok(t) => {
            let o = owner(f, t);
            Some(if f.tree.k(o) == K::Name { f.tree.parent_of(o).unwrap_or(o) } else { o })
        }
        Leaf::Comment(c) => Some(super::comment_util::comment_parent_bound(f, c)),
        Leaf::Ws(s, e) => {
            let t = f.lexed.toks.partition_point(|x| x.start < e) as u32;
            if t == 0 || t >= tok_count(f) || s == 0 {
                return Some(0);
            }
            Some(super::tree_util::common_parent(f, t - 1, t))
        }
    }
}

pub(super) fn fix_string_template_indent(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    let indent_size = ec.indent_size();
    if indent_size <= 0 {
        return;
    }
    let tab = ec.get("indent_style").is_some_and(|v| v.eq_ignore_ascii_case("tab"));
    let next_indent = if tab { "\t".to_string() } else { " ".repeat(indent_size as usize) };
    let wrong_char = if tab { ' ' } else { '\t' };
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) != K::StringTemplate {
            continue;
        }
        if !tree.children(n).any(|c| tree.k(c) == K::LiteralStringEntry && f.text(c) == b"\n") {
            continue;
        }
        let (Some(first), Some(close)) = (first_tok(f, n), last_tok(f, n)) else { continue };
        if f.tok(close).kind != T::CloseQuote {
            continue;
        }
        let Some(p) = tree.parent_of(n) else { continue };
        if tree.k(p) != K::DotQualified || tree.first_child(p) != Some(n) {
            continue;
        }
        let dot = close + 1;
        if dot >= tok_count(f) || f.tok(dot).kind != T::Dot || f.tok(close).end != f.tok(dot).start {
            continue;
        }
        let Some(sel) = tree.children(p).find(|&c| tree.tok_start[c as usize] > dot) else { continue };
        if tree.tok_start[sel as usize] != dot + 1
            || f.tok(dot).end != f.tok(dot + 1).start
            || tree.k(sel) != K::Call
            || f.text(sel) != b"trimIndent()"
        {
            continue;
        }
        let start = f.tok(first).start;
        let full = String::from_utf8_lossy(text(f, start, f.tok(close).end)).into_owned();
        let non_blank: Vec<&str> = full
            .split('\n')
            .map(|l| l.strip_prefix("\"\"\"").unwrap_or(l))
            .map(|l| l.strip_suffix("\"\"\"").unwrap_or(l))
            .filter(|l| !is_blank_str(l))
            .collect();
        let prefix = non_blank.iter().map(|l| indent_len_str(l)).min().unwrap_or(0);
        let mut chars: Vec<char> = non_blank
            .iter()
            .flat_map(|l| split_indent_at_str(l, prefix).0.chars().collect::<Vec<_>>())
            .collect();
        chars.sort();
        chars.dedup();
        if chars.len() > 1 {
            continue;
        }
        let prev = prev_leaf_of_tok(f, first);
        let mut ws_line = prev;
        while let Some(l) = ws_line {
            if l.is_ws_with_newline(f) {
                break;
            }
            ws_line = prev_leaf(f, l);
        }
        let base = ws_line.map(|l| {
            let t = String::from_utf8_lossy(l.text(f)).into_owned();
            t.rsplit('\n').next().unwrap_or("").to_string()
        });
        let new_indent = if ws_line.is_some() && ws_line == prev {
            base.clone().unwrap_or_default()
        } else {
            base.clone().unwrap_or_default() + &next_indent
        };

        let after_return = first > 0 && f.tok(first - 1).kind == T::Return;
        let fun_body_on_same_line = first > 1
            && f.tok(first - 1).kind == T::Eq
            && owner_kind(f, first - 1) == K::Fun
            && f.tok(first - 2).kind == T::RPar
            && prev_leaf_of_tok(f, first - 2).is_some_and(|l| l.is_ws_with_newline(f));
        if !prev.is_some_and(|l| l.is_ws_with_newline(f))
            && !after_return
            && !fun_body_on_same_line
            && !supp.suppressed(start, "standard:string-template-indent")
        {
            upsert_ws_before(f, start, format!("\n{new_indent}"), edits);
        }

        let last_of_parent = tree.tok_end[p as usize] - 1;
        if let Some(l) = next_leaf_of_tok(f, last_of_parent) {
            let skip = l.is_ws_with_newline(f)
                || matches!(l, Leaf::Tok(t) if f.tok(t).kind == T::Comma)
                || leaf_parent_node(f, l).is_some_and(|q| tree.k(q) == K::DotQualified)
                || (leaf_parent_node(f, l).is_some_and(|q| tree.k(q) == K::Binary)
                    && next_leaf(f, l).is_some_and(|x| matches!(x, Leaf::Tok(t) if owner_kind(f, t) == K::OperationRef)));
            if !skip && !supp.suppressed(l.start(f), "standard:string-template-indent") {
                upsert_ws_before(f, l.start(f), format!("\n{}", base.unwrap_or_default()), edits);
            }
        }

        let prefix_len = full
            .split('\n')
            .filter(|l| !l.starts_with("\"\"\""))
            .map(|l| l.strip_suffix("\"\"\"").unwrap_or(l))
            .filter(|l| !is_blank_str(l))
            .map(indent_len_str)
            .min()
            .unwrap_or(0);

        if let Some(l) = next_leaf_of_tok(f, first) {
            let t = String::from_utf8_lossy(l.text(f));
            if !is_blank_str(&t) && !supp.suppressed(l.end(f), "standard:string-template-indent") {
                let open_end = f.tok(first).end as usize;
                edits.push(Edit {
                    start: open_end,
                    end: open_end,
                    replacement: format!("\n{new_indent}"),
                });
            }
        }

        let mut elems: Vec<(u32, u32)> = tree.children(n).map(|c| (tree.tok_start[c as usize], tree.tok_end[c as usize])).collect();
        elems.push((close, close + 1));
        for (i, &(s, e)) in elems.iter().enumerate() {
            if e <= s {
                continue;
            }
            let es = f.tok(s).start;
            let ee = f.tok(e - 1).end;
            let et = String::from_utf8_lossy(text(f, es, ee)).into_owned();
            if et == "\n" || s == 0 || f.tok_text(s - 1) != b"\n" {
                continue;
            }
            let before_closing = is_blank_str(&et) && elems.get(i + 1).is_some_and(|&(ns, _)| ns == close);
            let (cur_indent, _content) = if before_closing { (et.clone(), String::new()) } else { split_indent_at_str(&et, prefix_len) };
            let expected = if !before_closing && prefix_len == 0 { String::new() } else { new_indent.clone() };
            let wrong = cur_indent.contains(wrong_char) || cur_indent != expected;
            if wrong && !supp.suppressed(es, "standard:string-template-indent") {
                edits.push(Edit {
                    start: es as usize,
                    end: es as usize + cur_indent.len(),
                    replacement: expected,
                });
            }
        }

        if let Some(l) = prev_leaf_of_tok(f, close) {
            let t = String::from_utf8_lossy(l.text(f));
            if !is_blank_str(&t) && !supp.suppressed(l.end(f), "standard:string-template-indent") {
                let close_start = f.tok(close).start as usize;
                edits.push(Edit {
                    start: close_start,
                    end: close_start,
                    replacement: format!("\n{new_indent}"),
                });
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:property-wrapping & standard:parameter-wrapping

fn length_until(f: &KtFile, from: u32, through: u32) -> i32 {
    let mut n = 0;
    let mut cur = line::leaf_at(f, from);
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) || l.start(f) == through {
            break;
        }
        n += u16_len(l.text(f)) as i32;
        cur = next_leaf(f, l);
    }
    n
}

fn fix_param_or_prop_wrapping(
    f: &KtFile,
    n: u32,
    comma: bool,
    max: i32,
    unit: &str,
    rule_id: &str,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    if max == i32::MAX {
        return;
    }
    let start = psi_start(f, n);
    let base = indent_len(f, start);
    let base_ind = indent20(f, start);
    let child_ind = format!("{base_ind}{unit}");
    let from = match tree.child(n, K::Name).and_then(|nm| first_tok(f, nm)) {
        Some(id) => {
            let mut l = Leaf::Tok(id);
            loop {
                if l.start(f) <= start {
                    break l.start(f).max(start);
                }
                match prev_leaf(f, l) {
                    Some(p) if p.is_ws_with_newline(f) => break l.start(f),
                    Some(p) => l = p,
                    None => break l.start(f),
                }
            }
        }
        None => psi_range(f, n).1,
    };
    let end_or_comma = |end_tok: u32| -> u32 {
        if comma && end_tok + 1 < tok_count(f) && f.tok(end_tok + 1).kind == T::Comma {
            f.tok(end_tok + 1).end
        } else {
            f.tok(end_tok).end
        }
    };
    if let Some(colon) = first_own(f, n, T::Colon) {
        if base + length_until(f, from, f.tok(colon).end) > max {
            if !supp.suppressed(f.tok(colon).start + 1, rule_id) {
                upsert_ws_after(f, f.tok(colon).end, child_ind, edits);
            }
            return;
        }
    }
    if let Some(ty) = tree.child(n, K::TypeReference) {
        if base + length_until(f, from, end_or_comma(tree.tok_end[ty as usize] - 1)) > max {
            let s = f.span(ty).0;
            if !supp.suppressed(s.saturating_sub(1), rule_id) {
                upsert_ws_before(f, s, child_ind, edits);
            }
            return;
        }
    }
    if let Some(eq) = first_own(f, n, T::Eq) {
        if base + length_until(f, from, end_or_comma(eq)) > max {
            if !supp.suppressed(f.tok(eq).start + 1, rule_id) {
                upsert_ws_after(f, f.tok(eq).end, child_ind, edits);
            }
            return;
        }
    }
    if let Some(call) = tree.child(n, K::Call) {
        if base + length_until(f, from, end_or_comma(tree.tok_end[call as usize] - 1)) > max {
            let s = f.span(call).0;
            if !supp.suppressed(s.saturating_sub(1), rule_id) {
                upsert_ws_before(f, s, child_ind, edits);
            }
        }
    }
}

pub(super) fn fix_property_wrapping(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let max = max_line_length_for(props);
    let unit = indent_unit(&ec);
    for n in 0..f.tree.len() {
        super::fix::site_break(edits);
        if f.tree.k(n) == K::Property {
            fix_param_or_prop_wrapping(f, n, false, max, &unit, "standard:property-wrapping", supp, edits);
        }
    }
}

pub(super) fn fix_parameter_wrapping(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let max = max_line_length_for(props);
    let unit = indent_unit(&ec);
    for n in 0..f.tree.len() {
        super::fix::site_break(edits);
        if f.tree.k(n) == K::ValueParameter {
            fix_param_or_prop_wrapping(f, n, true, max, &unit, "standard:parameter-wrapping", supp, edits);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:context-receiver-wrapping & standard:context-receiver-list-wrapping

fn fix_context_list(
    f: &KtFile,
    list: u32,
    element: K,
    excluded: bool,
    max: i32,
    unit: &str,
    rule_id: &str,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    let Some(last) = last_tok(f, list) else { return };
    let base_ind = indent20(f, f.span(list).0);
    let child_ind = format!("{base_ind}{unit}");
    if !excluded {
        let mut cur = next_leaf_of_tok(f, last);
        while let Some(l) = cur {
            if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
                break;
            }
            cur = next_leaf(f, l);
        }
        if let Some(l) = cur {
            if !l.is_ws_with_newline(f) && !supp.suppressed(l.start(f), rule_id) {
                upsert_ws_before(f, l.start(f), base_ind.clone(), edits);
            }
        }
    }
    let (s, e) = f.span(list);
    let t = text(f, s, e);
    if !t.contains(&b'\n') && indent_len(f, s) + u16_len(t) as i32 > max {
        for c in tree.children(list) {
            if tree.k(c) == element {
                let cs = f.span(c).0;
                if !supp.suppressed(cs, rule_id) {
                    upsert_ws_before(f, cs, child_ind.clone(), edits);
                }
            }
        }
        if let Some(r) = last_own(f, list, T::RPar) {
            let rs = f.tok(r).start;
            if !supp.suppressed(rs, rule_id) {
                upsert_ws_before(f, rs, base_ind, edits);
            }
        }
    }
}

fn fix_context_type_args(
    f: &KtFile,
    tal: u32,
    max: i32,
    unit: &str,
    rule_id: &str,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let tree = f.tree;
    let Some(p) = tree.parent_of(tal) else { return };
    let (ps, pe) = f.span(p);
    let pt = text(f, ps, pe);
    if pt.contains(&b'\n') || indent_len(f, f.span(tal).0) + u16_len(pt) as i32 <= max {
        return;
    }
    let base_ind = indent20(f, f.span(tal).0);
    let child_ind = format!("{base_ind}{unit}");
    for c in tree.children(tal) {
        if tree.k(c) == K::TypeProjection {
            let cs = f.span(c).0;
            if !supp.suppressed(cs, rule_id) {
                upsert_ws_before(f, cs, child_ind.clone(), edits);
            }
        }
    }
    if let Some(gt) = last_own(f, tal, T::Gt) {
        let gs = f.tok(gt).start;
        if !supp.suppressed(gs, rule_id) {
            upsert_ws_before(f, gs, base_ind, edits);
        }
    }
}

pub(super) fn fix_context_receiver_wrapping(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let max = max_line_length_for(props);
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) == K::ContextReceiverList {
            if tree.children(n).any(|c| tree.k(c) == K::TypeReference) {
                let excluded = is_parameter_function_type(f, n, &[]);
                fix_context_list(f, n, K::TypeReference, excluded, max, &unit, "standard:context-receiver-wrapping", supp, edits);
            }
        } else if tree.k(n) == K::TypeArgumentList {
            let mut x = n;
            while let Some(p) = tree.parent_of(x) {
                if tree.k(p) == K::ContextReceiverList {
                    if tree.k(x) == K::TypeReference {
                        fix_context_type_args(f, n, max, &unit, "standard:context-receiver-wrapping", supp, edits);
                    }
                    break;
                }
                x = p;
            }
        }
    }
}

pub(super) fn fix_context_receiver_list_wrapping(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let max = max_line_length_for(props);
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        if tree.k(n) == K::ContextReceiverList {
            if !tree.children(n).any(|c| tree.k(c) == K::TypeReference) {
                let excluded = is_parameter_function_type(f, n, &[K::Fun]);
                fix_context_list(f, n, K::ValueParameter, excluded, max, &unit, "standard:context-receiver-list-wrapping", supp, edits);
            }
        } else if tree.k(n) == K::TypeArgumentList && tree.ancestor(n, &[K::ContextReceiverList]).is_some() {
            fix_context_type_args(f, n, max, &unit, "standard:context-receiver-list-wrapping", supp, edits);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:binary-expression-wrapping

fn causes_max(f: &KtFile, n: u32, max: i32) -> bool {
    let (s, e) = f.span(n);
    let ln = line::take_through(line::drop_trailing_eol_comment(f, line::on_line_of_node(f, s, e)), e);
    line::length(f, ln) > max
}

fn part_of_condition_exceeding(f: &KtFile, n: u32, max: i32) -> bool {
    let tree = f.tree;
    let Some(c) = tree.parent_of(n).filter(|&p| tree.k(p) == K::Condition) else { return false };
    let Some(last) = last_tok(f, c) else { return false };
    let mut cur = next_leaf_of_tok(f, last);
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            break;
        }
        cur = next_leaf(f, l);
    }
    let Some(nl) = cur else { return false };
    let Some(before) = prev_leaf(f, nl) else { return false };
    let ln = line::take_through(line::drop_trailing_eol_comment(f, line::on_line_of_leaf(f, before)), before.end(f));
    line::length(f, ln) > max
}

pub(super) fn fix_binary_expression_wrapping(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let max = max_line_length_for(props);
    if max == i32::MAX {
        return;
    }
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        if tree.k(n) != K::Binary {
            continue;
        }
        let Some(first) = first_tok(f, n) else { continue };
        let (ns, ne) = f.span(n);
        let parent = tree.parent_of(n);
        if let Some(p) = parent.filter(|&p| matches!(tree.k(p), K::Property | K::Fun)) {
            let eq = (tree.tok_start[p as usize]..first)
                .rev()
                .find(|&t| f.tok(t).kind == T::Eq && is_own(f, p, t));
            if let Some(eq) = eq {
                if !text(f, f.tok(eq).start, f.tok(first).end).contains(&b'\n') {
                    let ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, ns, ne));
                    if line::length(f, ln) > max
                        && !supp.suppressed(ns, "standard:binary-expression-wrapping")
                    {
                        let child_ind = format!("{}{unit}", indent20(f, psi_start(f, p)));
                        upsert_ws_before(f, ns, child_ind, edits);
                    }
                }
            }
        }
        if let Some(p) = parent.filter(|&p| tree.k(p) == K::ValueArgument) {
            if !prev_leaf_of_tok(f, first).is_some_and(|l| l.is_ws_with_newline(f))
                && causes_max(f, n, max)
                && !supp.suppressed(ns, "standard:binary-expression-wrapping")
            {
                let child_ind = format!("{}{unit}", indent20(f, f.span(p).0));
                upsert_ws_before(f, ns, child_ind, edits);
            }
        }
        // ktlint goes on with the same node on the file as the correction before left it: what
        // follows is a site of its own, left for the next round when it shares a line with that
        // correction.
        super::fix::site_break(edits);
        if let Some(left) = tree.first_child(n) {
            if tree.k(left) == K::Call && causes_max(f, left, max) {
                if let Some(fl) = tree
                    .child(left, K::LambdaArgument)
                    .and_then(|a| tree.child(a, K::Lambda))
                    .and_then(|l| tree.child(l, K::FunctionLiteral))
                {
                    let base_ind = indent20(f, f.span(left).0);
                    let child_ind = format!("{base_ind}{unit}");
                    if let Some(lb) = first_own(f, fl, T::LBrace) {
                        if !supp.suppressed(f.tok(lb).start + 1, "standard:binary-expression-wrapping") {
                            upsert_ws_after(f, f.tok(lb).end, child_ind, edits);
                        }
                    }
                    if let Some(rb) = last_own(f, fl, T::RBrace) {
                        if !supp.suppressed(f.tok(rb).start, "standard:binary-expression-wrapping") {
                            upsert_ws_before(f, f.tok(rb).start, base_ind, edits);
                        }
                    }
                }
            }
        }
        super::fix::site_break(edits);
        let Some(right) = tree.children(n).last() else { continue };
        if !(causes_max(f, right, max) || part_of_condition_exceeding(f, n, max)) {
            continue;
        }
        let Some(op) = tree.child(n, K::OperationRef) else { continue };
        let (os, oe) = f.span(op);
        let op_last = tree.tok_end[op as usize] - 1;
        if next_leaf_of_tok(f, op_last).is_some_and(|l| l.is_ws_with_newline(f)) {
            continue;
        }
        if tree.ancestor(n, &[K::LongTemplateEntry]).is_some() {
            continue;
        }
        let op_first = tree.tok_start[op as usize];
        // Indent for continuation line of binary expression: same as existing wrapped line, or +1 unit.
        let line_ind = indent20(f, os);
        let cont_ind = if tree.parent_of(n).is_some_and(|p| tree.k(p) == K::Binary)
            && prev_leaf_of_tok(f, first).is_some_and(|l| l.is_ws_with_newline(f))
        {
            line_ind
        } else {
            format!("{line_ind}{unit}")
        };
        if f.tok(op_first).kind == T::Elvis {
            let mut cur = prev_leaf_of_tok(f, op_first);
            while let Some(l) = cur {
                if l.is_ws() {
                    break;
                }
                cur = prev_leaf(f, l);
            }
            if !cur.is_some_and(|l| l.is_ws_with_newline(f))
                && !supp.suppressed(os, "standard:binary-expression-wrapping")
            {
                upsert_ws_before(f, os, cont_ind, edits);
            }
        } else if let Some(next) = next_leaf_of_tok(f, op_last) {
            if !supp.suppressed(next.start(f), "standard:binary-expression-wrapping") {
                upsert_ws_after(f, oe, cont_ind, edits);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:multiline-expression-wrapping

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

fn expr_contains_newline(f: &KtFile, n: u32) -> bool {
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

fn expr_needs_wrap(f: &KtFile, n: u32, ec: &EcView) -> bool {
    let tree = f.tree;
    if let Some(prev) = prev_code_sibling(f, n) {
        let op = match prev {
            Elem::Tok(t) if f.tok(t).kind == T::Eq => Some(prev),
            Elem::Node(p) if tree.k(p) == K::OperationRef => Some(prev),
            _ => None,
        };
        if let Some(op) = op {
            let parent = tree.parent_of(n);
            let in_fun = parent.is_some_and(|p| tree.k(p) == K::Fun) && matches!(op, Elem::Tok(_));
            let excluded_fun = in_fun && body_expression_wrapping(ec) == "default";
            let elvis = matches!(op, Elem::Node(p) if first_tok(f, p).is_some_and(|t| f.tok(t).kind == T::Elvis));
            if !excluded_fun && !elvis {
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
    if let Some(b) = parent.filter(|&p| tree.k(p) == K::Block) {
        let fl = tree.parent_of(b).filter(|&p| tree.k(p) == K::FunctionLiteral);
        if let Some(fl) = fl {
            if tree.parent_of(fl).is_some_and(|l| tree.k(l) == K::Lambda) && tree.first_child(b) == Some(n) {
                let first = tree.tok_start[n as usize];
                if first > 0 {
                    let (gs, ge) = (f.tok(first - 1).end, f.tok(first).start);
                    if leaves::comments_in(f, gs, ge).next().is_none() {
                        return true;
                    }
                }
            }
        }
    }
    if parent.is_some_and(|p| tree.k(p) == K::ValueArgument) {
        return true;
    }
    let first = tree.tok_start[n as usize];
    first > 0 && f.tok(first - 1).kind == T::Arrow
}

pub(super) fn fix_multiline_expression_wrapping(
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
        super::fix::site_break(edits);
        let k = tree.k(n);
        if !chainable(k) && k != K::Binary {
            continue;
        }
        let Some(first) = first_tok(f, n) else { continue };
        let parent = tree.parent_of(n).map(|p| tree.k(p));
        if k == K::Binary {
            if parent == Some(K::Binary) {
                continue;
            }
        } else {
            if first > 0 && f.tok(first - 1).kind == T::Mul && parent == Some(K::ValueArgument) {
                continue;
            }
            if parent.is_some_and(chainable) {
                continue;
            }
        }
        if !expr_contains_newline(f, n) || !expr_needs_wrap(f, n, &ec) {
            continue;
        }
        let mut prev = prev_leaf_of_tok(f, first);
        while let Some(l) = prev {
            if !l.is_comment() {
                break;
            }
            prev = prev_leaf(f, l);
        }
        if prev.is_some_and(|l| l.is_ws_with_newline(f)) {
            continue;
        }
        let (ns, _) = f.span(n);
        if supp.suppressed(ns, "standard:multiline-expression-wrapping") {
            continue;
        }
        // Indent one level past the line this expression currently starts on.
        let line_ind = indent20(f, ns);
        let child_ind = format!("{line_ind}{unit}");
        upsert_ws_before(f, ns, child_ind.clone(), edits);
        // What follows the expression on its last line goes to a line of its own: after the
        // comma of an argument or parameter list, before anything else but an operator. The
        // indent rule gives those lines (and the expression's own) their final indentation.
        let Some(last) = last_tok(f, n) else { continue };
        let mut after = next_leaf_of_tok(f, last);
        while let Some(l) = after {
            if l.is_comment() || (l.is_ws() && !l.is_ws_with_newline(f)) {
                after = next_leaf(f, l);
            } else {
                break;
            }
        }
        let Some(Leaf::Tok(t)) = after else { continue };
        if f.tok(t).kind == T::Eof {
            continue;
        }
        // One level past the line the expression's parent starts on (as it is once the
        // expression has moved).
        let after_ind = match tree.parent_of(n).map(|p| f.span(p).0) {
            Some(ps) if ps != ns => format!("{}{unit}", indent20(f, ps)),
            _ => format!("{child_ind}{unit}"),
        };
        let ok = owner_kind(f, t);
        if ok == K::OperationRef {
            continue;
        }
        if f.tok(t).kind == T::Comma && matches!(ok, K::ValueArgumentList | K::ValueParameterList) {
            match next_leaf_of_tok(f, t) {
                Some(l) if l.is_ws_with_newline(f) => {}
                Some(Leaf::Ws(s, e)) => edits.push(Edit { start: s as usize, end: e as usize, replacement: after_ind }),
                Some(_) => {
                    let at = f.tok(t).end as usize;
                    edits.push(Edit { start: at, end: at, replacement: after_ind });
                }
                None => {}
            }
        } else {
            upsert_ws_before(f, f.tok(t).start, after_ind, edits);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:wrapping

pub(super) fn fix_wrapping(f: &KtFile, props: &Props, supp: &Suppressions, edits: &mut Vec<Edit>) {
    use super::wrapping::{collect_fixes, WrapFix};
    let max_line = max_line_length_for(props);
    let ec = EcView { props };
    let unit = indent_unit(&ec);
    let fixes = collect_fixes(f, max_line);
    if fixes.is_empty() {
        return;
    }
    let mut seen_after = Vec::new();
    let mut seen_before = Vec::new();
    let mut seen_off = Vec::new();
    for fix in fixes {
        match fix {
            WrapFix::Site => super::fix::site_break(edits),
            WrapFix::After(t) => {
                if supp.suppressed(f.tok(t).start + 1, "standard:wrapping") || seen_after.contains(&t) {
                    continue;
                }
                seen_after.push(t);
                let line_ind = indent20(f, f.tok(t).start);
                let repl = if f.tok(t).kind == T::Comma {
                    line_ind
                } else {
                    format!("{line_ind}{unit}")
                };
                upsert_ws_after(f, f.tok(t).end, repl, edits);
            }
            WrapFix::Before(t) => {
                if supp.suppressed(f.tok(t).start - 1, "standard:wrapping") || seen_before.contains(&t) {
                    continue;
                }
                seen_before.push(t);
                upsert_ws_before(f, f.tok(t).start, indent20(f, f.tok(t).start), edits);
            }
            WrapFix::BeforeIndentOf(t, at) => {
                if supp.suppressed(f.tok(t).start - 1, "standard:wrapping") || seen_before.contains(&t) {
                    continue;
                }
                seen_before.push(t);
                upsert_ws_before(f, f.tok(t).start, indent20(f, at), edits);
            }
            WrapFix::BeforeOffset(off) => {
                if supp.suppressed(off, "standard:wrapping") || seen_off.contains(&off) {
                    continue;
                }
                seen_off.push(off);
                upsert_ws_before(f, off, indent20(f, off), edits);
            }
            WrapFix::RawClose(close, s) => {
                let off = f.tok(close).start;
                if supp.suppressed(off, "standard:wrapping") || seen_off.contains(&off) {
                    continue;
                }
                seen_off.push(off);
                edits.push(Edit {
                    start: off as usize,
                    end: off as usize,
                    replacement: indent20(f, f.span(s).0),
                });
            }
        }
    }
}
