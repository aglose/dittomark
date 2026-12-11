//! Signature, list-wrapping, lambda, chain-continuation, and expression-operand autofixers
//! for ktlint 1.8.0:
//! - `standard:expression-operand-wrapping`
//! - `standard:argument-list-wrapping`
//! - `standard:parameter-list-wrapping`
//! - `standard:chain-method-continuation`
//! - `standard:function-signature`
//! - `standard:class-signature`
//! - `standard:function-literal`

use super::enum_wrapping::{indent20, indent_unit};
use super::fix::{has_comment_between, upsert_ws_after, upsert_ws_before, Edit};
use super::line_util::{self as line, Line};
use super::multiline_expression_wrapping::body_expression_wrapping;
use super::spacing2_util::{psi_range, u16_len};
use super::tree_util::{child_of, first_own, last_own, own_toks, Elem};
use super::util::*;
use super::{CodeStyle, EcView, Suppressions};
use crate::editorconfig::Props;
use crate::kotlin::token::CommentKind;
use crate::kotlin::{KtFile, K, T};
use crate::rules::psi::psi_start;

fn max_line_length_for(props: &Props) -> i32 {
    let ec = EcView { props };
    if ec.get("ktlint_standard_max-line-length").is_some_and(|v| v.eq_ignore_ascii_case("disabled")) {
        return i32::MAX;
    }
    ec.max_line_length()
}

// ---------------------------------------------------------------------------------------------
// standard:expression-operand-wrapping (experimental)

fn expr_op_wrappable(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    tree.k(n) == K::Binary
        && tree
            .child(n, K::OperationRef)
            .and_then(|o| first_tok(f, o))
            .is_some_and(|t| matches!(f.tok(t).kind, T::AndAnd | T::OrOr | T::Plus | T::Minus | T::Mul | T::Div))
}

fn gap_ws_newline_kdoc(f: &KtFile, a: u32, b: u32) -> bool {
    let (gs, ge) = (f.tok(a).end, f.tok(b).start);
    let mut at = gs;
    for c in leaves::comments_in(f, gs, ge) {
        let cm = f.lexed.comments[c as usize];
        if text(f, at, cm.start).contains(&b'\n')
            || (cm.kind == CommentKind::KDoc && text(f, cm.start, cm.end).contains(&b'\n'))
        {
            return true;
        }
        at = cm.end;
    }
    text(f, at, ge).contains(&b'\n')
}

fn multiline_operand(f: &KtFile, n: u32) -> bool {
    let (Some(s), Some(e)) = (first_tok(f, n), last_tok(f, n)) else { return false };
    (s..e).any(|t| gap_ws_newline_kdoc(f, t, t + 1))
}

fn binary_own_ws_newline(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let kids: Vec<u32> = tree.children(n).collect();
    kids.windows(2)
        .any(|w| gap_ws_newline_kdoc(f, tree.tok_end[w[0] as usize] - 1, tree.tok_start[w[1] as usize]))
}

pub(super) fn fix_expression_operand_wrapping(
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
        if !expr_op_wrappable(f, n) {
            continue;
        }
        let left = tree.first_child(n);
        let right = tree.children(n).last();
        let mut multiline = left.is_some_and(|l| multiline_operand(f, l)) || right.is_some_and(|r| multiline_operand(f, r));
        if !multiline {
            let mut p = tree.parent_of(n);
            while let Some(q) = p {
                if !expr_op_wrappable(f, q) {
                    break;
                }
                if binary_own_ws_newline(f, q) {
                    multiline = true;
                    break;
                }
                p = tree.parent_of(q);
            }
        }
        if !multiline {
            continue;
        }
        let Some(op) = tree.child(n, K::OperationRef) else { continue };
        let op_last = tree.tok_end[op as usize] - 1;
        let next = next_leaf_of_tok(f, op_last);
        if next.is_some_and(|l| l.is_ws_with_newline(f)) {
            continue;
        }
        if let Some(l @ Leaf::Ws(..)) = next {
            if matches!(next_leaf(f, l), Some(Leaf::Comment(c)) if f.lexed.comments[c as usize].kind == CommentKind::Line) {
                continue;
            }
        }
        let ws_len = match next {
            Some(l @ Leaf::Ws(..)) => l.end(f) - l.start(f),
            _ => 0,
        };
        if supp.suppressed(f.tok(op_last).end + ws_len, "standard:expression-operand-wrapping") {
            continue;
        }
        let line_ind = indent20(f, f.tok(op_last).start);
        let first = first_tok(f, n).unwrap_or(op_last);
        let after_parent_op = tree.parent_of(n).is_some_and(|p| {
            tree.k(p) == K::Binary
                && tree.first_child(p) != Some(n)
                && prev_leaf_of_tok(f, first).is_some_and(|l| l.is_ws_with_newline(f))
        });
        let cont_ind = if after_parent_op { line_ind } else { format!("{line_ind}{unit}") };
        upsert_ws_after(f, f.tok(op_last).end, cont_ind, edits);
    }
}

// ---------------------------------------------------------------------------------------------
// standard:argument-list-wrapping

fn arg_newline_before(f: &KtFile, t: u32) -> bool {
    let mut cur = prev_leaf_of_tok(f, t);
    while let Some(l) = cur {
        match l {
            Leaf::Ws(..) => {
                if l.text(f).contains(&b'\n') {
                    return true;
                }
            }
            Leaf::Comment(_) => {}
            Leaf::Tok(_) => return false,
        }
        cur = prev_leaf(f, l);
    }
    false
}

fn gap_ws_newline_plain(f: &KtFile, a: u32, b: u32) -> bool {
    let (gs, ge) = (f.tok(a).end, f.tok(b).start);
    let mut at = gs;
    for c in leaves::comments_in(f, gs, ge) {
        let cm = f.lexed.comments[c as usize];
        if text(f, at, cm.start).contains(&b'\n') {
            return true;
        }
        at = cm.end;
    }
    text(f, at, ge).contains(&b'\n')
}

fn own_ws_newline(f: &KtFile, n: u32) -> bool {
    let tree = f.tree;
    let (s, e) = (tree.tok_start[n as usize], tree.tok_end[n as usize]);
    if e <= s + 1 {
        return false;
    }
    let mut t = s;
    loop {
        let end = match child_of(f, n, t) {
            Elem::Node(c) => tree.tok_end[c as usize] - 1,
            Elem::Tok(t) => t,
        };
        if end + 1 >= e {
            return false;
        }
        if gap_ws_newline_plain(f, end, end + 1) {
            return true;
        }
        t = end + 1;
    }
}

fn node_has_nl(f: &KtFile, n: u32) -> bool {
    let (s, e) = f.span(n);
    !is_empty(f, n) && text(f, s, e).contains(&b'\n')
}

fn contains_newline_ignoring_lambda(f: &KtFile, list: u32) -> bool {
    let tree = f.tree;
    if own_ws_newline(f, list) {
        return true;
    }
    for a in tree.children(list) {
        if tree.k(a) != K::ValueArgument {
            continue;
        }
        for c in tree.children(a) {
            if own_ws_newline(f, c) {
                return true;
            }
            if tree.children(c).any(|g| tree.k(g) == K::CollectionLiteral && node_has_nl(f, g)) {
                return true;
            }
        }
    }
    false
}

fn arg_exceeds_max(f: &KtFile, n: u32, max: i32) -> bool {
    let (s, e) = f.span(n);
    if text(f, s, e).contains(&b'\n') {
        return false;
    }
    line::length(f, line::drop_trailing_eol_comment(f, line::on_line_of_node(f, s, e))) > max
}

pub(super) fn fix_argument_list_wrapping(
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
    let max = max_line_length_for(props);
    let key = "ktlint_argument_list_wrapping_ignore_when_parameter_count_greater_or_equal_than";
    let default = if ec.code_style() == CodeStyle::KtlintOfficial { usize::MAX } else { 8 };
    let ignore = match ec.props.raw(key) {
        None => default,
        Some(v) if v.eq_ignore_ascii_case("unset") => usize::MAX,
        Some(v) => match v.parse::<i64>() {
            Ok(x) if x > 0 => x as usize,
            _ => default,
        },
    };
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        if tree.k(n) != K::ValueArgumentList {
            continue;
        }
        let (Some(lpar), Some(last)) = (first_tok(f, n), last_tok(f, n)) else { continue };
        if f.tok(lpar).kind != T::LPar {
            continue;
        }
        if last == lpar + 1 && f.tok(last).kind == T::RPar && f.tok(lpar).end == f.tok(last).start {
            continue;
        }
        let args: Vec<u32> = tree.children(n).filter(|&c| tree.k(c) == K::ValueArgument).collect();
        if args.len() > ignore {
            continue;
        }
        if !(contains_newline_ignoring_lambda(f, n) || arg_exceeds_max(f, n, max)) {
            continue;
        }
        let base_ind = indent20(f, f.tok(lpar).start);
        let child_ind = format!("{base_ind}{unit}");
        if prev_leaf_of_tok(f, lpar).is_some_and(|l| l.is_ws_with_newline(f))
            && !supp.suppressed(f.tok(lpar).start, "standard:argument-list-wrapping")
        {
            upsert_ws_before(f, f.tok(lpar).start, String::new(), edits);
        }
        for &a in &args {
            if let Some(t) = first_tok(f, a) {
                if !arg_newline_before(f, t) && !supp.suppressed(f.tok(t).start, "standard:argument-list-wrapping") {
                    upsert_ws_before(f, f.tok(t).start, child_ind.clone(), edits);
                }
            }
        }
        if f.tok(last).kind == T::RPar
            && !arg_newline_before(f, last)
            && !supp.suppressed(f.tok(last).start, "standard:argument-list-wrapping")
        {
            upsert_ws_before(f, f.tok(last).start, base_ind, edits);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:parameter-list-wrapping

fn column0(f: &KtFile, start: u32) -> i32 {
    let mut n = 0;
    let mut cur = line::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        let t = l.text(f);
        if l.is_ws_with_newline(f) {
            let i = t.iter().rposition(|&b| b == b'\n').unwrap_or(0);
            n += (t.len() - 1 - i) as i32;
            break;
        }
        n += u16_len(t) as i32;
        cur = prev_leaf(f, l);
    }
    n
}

fn vpl_list_start(f: &KtFile, vpl: u32) -> u32 {
    if is_empty(f, vpl) {
        let p = f.tree.parent_of(vpl).unwrap_or(0);
        return first_own(f, p, T::Arrow).map_or(0, |a| f.tok(a).start);
    }
    f.span(vpl).0
}

fn param_annotated(f: &KtFile, p: u32) -> bool {
    let tree = f.tree;
    tree.child(p, K::ModifierList).is_some_and(|m| tree.children(m).any(|c| tree.k(c) == K::AnnotationEntry))
}

fn has_ws_newline_between(f: &KtFile, from: u32, to: u32) -> bool {
    let mut cur = line::leaf_at(f, from);
    while let Some(l) = cur {
        if l.start(f) >= to {
            break;
        }
        if l.is_ws_with_newline(f) {
            return true;
        }
        cur = next_leaf(f, l);
    }
    false
}

fn lambda_on_line_of_call_rpar(f: &KtFile, vpl: u32) -> bool {
    let tree = f.tree;
    let Some(fl) = tree.parent_of(vpl) else { return false };
    let first = tree.tok_start[fl as usize];
    if first == 0 {
        return false;
    }
    let rpar = first - 1;
    let o = owner(f, rpar);
    if tree.k(o) != K::ValueArgumentList || tree.parent_of(o).is_none_or(|c| tree.k(c) != K::Call) {
        return false;
    }
    let to = vpl_list_start(f, vpl);
    !has_ws_newline_between(f, f.tok(rpar).end, to)
}

fn vpl_on_line_exceeding_max(f: &KtFile, vpl: u32, max: i32) -> bool {
    let start = vpl_list_start(f, vpl);
    let mut cur = line::leaf_at(f, start);
    let mut stop_end = None;
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            stop_end = next_leaf(f, l).map(|x| x.end(f));
            break;
        }
        cur = next_leaf(f, l);
    }
    let mut ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, start, start));
    if let Some(e) = stop_end {
        ln = line::take_through(ln, e);
    }
    let bom = if f.src.starts_with(&[0xEF, 0xBB, 0xBF]) { 3 } else { 0 };
    let s0 = (ln.start as usize).max(bom).min(ln.end as usize);
    let joined = &f.src[s0..ln.end as usize];
    let after = match joined.iter().position(|&b| b == b'\n') {
        Some(i) => &joined[i + 1..],
        None => joined,
    };
    let content = match after.iter().position(|&b| b == b'\n') {
        Some(i) => &after[..i],
        None => after,
    };
    u16_len(content) as i32 > max
}

fn vpl_need_to_wrap(f: &KtFile, vpl: u32, max: i32, official: bool) -> bool {
    let tree = f.tree;
    if let (Some(s), Some(e)) = (first_tok(f, vpl), last_tok(f, vpl)) {
        if f.tok(s).kind == T::LPar && e == s + 1 && f.tok(e).kind == T::RPar && f.tok(s).end == f.tok(e).start {
            return false;
        }
    }
    let in_lambda = tree.parent_of(vpl).is_some_and(|p| tree.k(p) == K::FunctionLiteral);
    if !official && in_lambda {
        return false;
    }
    if official && tree.children(vpl).any(|p| tree.k(p) == K::ValueParameter && param_annotated(f, p)) {
        return true;
    }
    if official && in_lambda && lambda_on_line_of_call_rpar(f, vpl) {
        return false;
    }
    let (s, e) = f.span(vpl);
    if !is_empty(f, vpl) && text(f, s, e).contains(&b'\n') {
        return true;
    }
    vpl_on_line_exceeding_max(f, vpl, max)
}

pub(super) fn fix_parameter_list_wrapping(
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
    let max = max_line_length_for(props);
    let official = ec.code_style() == CodeStyle::KtlintOfficial;
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        match tree.k(n) {
            K::NullableType => {
                let (s, e) = f.span(n);
                if column0(f, s) + u16_len(text(f, s, e)) as i32 <= max {
                    continue;
                }
                let Some(ft) = tree.child(n, K::FunctionType) else { continue };
                let Some(vpl) = tree.child(ft, K::ValueParameterList) else { continue };
                if tree.child(vpl, K::ValueParameter).is_none() {
                    continue;
                }
                let base_ind = indent20(f, s);
                let child_ind = format!("{base_ind}{unit}");
                if let Some(lpar) = first_own(f, n, T::LPar) {
                    if !next_leaf_of_tok(f, lpar).is_some_and(|l| l.is_ws_with_newline(f))
                        && !supp.suppressed(f.tok(lpar).start + 1, "standard:parameter-list-wrapping")
                    {
                        upsert_ws_after(f, f.tok(lpar).end, child_ind, edits);
                    }
                }
                if let Some(rpar) = first_own(f, n, T::RPar) {
                    if !prev_leaf_of_tok(f, rpar).is_some_and(|l| l.is_ws_with_newline(f))
                        && !supp.suppressed(f.tok(rpar).start, "standard:parameter-list-wrapping")
                    {
                        upsert_ws_before(f, f.tok(rpar).start, base_ind, edits);
                    }
                }
            }
            K::ValueParameterList => {
                let start = vpl_list_start(f, n);
                let mut prev = line::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
                while let Some(l) = prev {
                    if !l.is_ws() {
                        break;
                    }
                    prev = prev_leaf(f, l);
                }
                if let Some(Leaf::Comment(c)) = prev {
                    let kdoc = f.lexed.comments[c as usize].kind == CommentKind::KDoc;
                    if kdoc || prev_leaf(f, Leaf::Comment(c)).is_some_and(|l| l.is_comment()) {
                        continue;
                    }
                }
                if !vpl_need_to_wrap(f, n, max, official) {
                    continue;
                }
                let parent = tree.parent_of(n);
                let base_ind = indent20(f, start);
                let child_ind = format!("{base_ind}{unit}");
                for t in own_toks(f, n) {
                    match f.tok(t).kind {
                        T::LPar => {
                            let in_function_type = parent.is_some_and(|p| tree.k(p) == K::FunctionType);
                            if !in_function_type
                                && prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f))
                                && !supp.suppressed(f.tok(t).start, "standard:parameter-list-wrapping")
                            {
                                upsert_ws_before(f, f.tok(t).start, String::new(), edits);
                            }
                        }
                        T::RPar => {
                            if !prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f))
                                && !supp.suppressed(f.tok(t).start, "standard:parameter-list-wrapping")
                            {
                                upsert_ws_before(f, f.tok(t).start, base_ind.clone(), edits);
                            }
                        }
                        _ => {}
                    }
                }
                for p in tree.children(n) {
                    if tree.k(p) != K::ValueParameter {
                        continue;
                    }
                    let ps = psi_start(f, p);
                    let before = line::leaf_at(f, ps).and_then(|l| prev_leaf(f, l));
                    if !before.is_some_and(|l| l.is_ws_with_newline(f))
                        && !supp.suppressed(ps, "standard:parameter-list-wrapping")
                    {
                        upsert_ws_before(f, ps, child_ind.clone(), edits);
                    }
                }
            }
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:chain-method-continuation

struct ChainInfo {
    root: u32,
    ops: Vec<u32>,
    before_first: bool,
    between: bool,
    after: bool,
}

fn cmc_chainable(k: K) -> bool {
    matches!(k, K::ArrayAccess | K::Call | K::DotQualified | K::Postfix | K::Prefix | K::SafeQualified)
}

fn cmc_op_of(f: &KtFile, n: u32) -> Option<u32> {
    own_toks(f, n).find(|&t| matches!(f.tok(t).kind, T::Dot | T::SafeAccess))
}

fn to_chained(f: &KtFile, n: u32) -> Option<ChainInfo> {
    let tree = f.tree;
    match tree.k(n) {
        K::DotQualified | K::SafeQualified => {
            let op = cmc_op_of(f, n)?;
            let receiver = tree.first_child(n).filter(|&c| tree.tok_end[c as usize] <= op);
            let selector = tree.children(n).find(|&c| tree.tok_start[c as usize] > op);
            let before = receiver.and_then(|r| to_chained(f, r));
            let after = selector.and_then(|s| to_chained(f, s));
            let after_nl = after.as_ref().is_some_and(|c| c.before_first || c.between || c.after)
                || selector.is_some_and(|s| node_has_nl(f, s))
                || selector.and_then(|s| first_tok(f, s)).is_some_and(|t| gap_ws_newline_plain(f, op, t));
            let preceded_by_nl = op > 0 && receiver.is_some() && gap_ws_newline_plain(f, op - 1, op);
            let mut ops = Vec::new();
            if let Some(b) = &before {
                ops.extend_from_slice(&b.ops);
            }
            ops.push(op);
            if let Some(a) = &after {
                ops.extend_from_slice(&a.ops);
            }
            let between = before.as_ref().is_some_and(|b| b.between || b.after) || preceded_by_nl;
            let mut c = ChainInfo {
                root: n,
                ops,
                before_first: before.as_ref().is_some_and(|b| b.before_first),
                between,
                after: after_nl,
            };
            match c.ops.len() {
                1 => {
                    c.before_first = receiver.is_some_and(|r| node_has_nl(f, r)) || preceded_by_nl;
                    c.between = false;
                }
                2 => {
                    if !c.between {
                        let first = c.ops[0];
                        c.between = first > 0 && gap_ws_newline_plain(f, first - 1, first);
                    }
                }
                _ => {}
            }
            Some(c)
        }
        K::Call | K::ArrayAccess | K::Prefix | K::Postfix => {
            let mut found = None;
            for c in tree.children(n) {
                if let Some(ch) = to_chained(f, c) {
                    if found.is_some() {
                        return None;
                    }
                    found = Some(ch);
                }
            }
            found
        }
        _ => None,
    }
}

fn prev_code_sibling_of_tok(f: &KtFile, op: u32) -> Option<Elem> {
    let tree = f.tree;
    let p = owner(f, op);
    let c = tree.children(p).filter(|&c| tree.tok_end[c as usize] <= op).last();
    match c {
        Some(c) if tree.tok_end[c as usize] == op => Some(Elem::Node(c)),
        _ => (op > tree.tok_start[p as usize]).then(|| Elem::Tok(op - 1)),
    }
}

fn cmc_exceeds_max(f: &KtFile, ce: &ChainInfo, max: i32) -> bool {
    let tree = f.tree;
    if tree.parent_of(ce.root).is_some_and(|p| tree.k(p) == K::Binary) {
        return false;
    }
    let last = *ce.ops.last().unwrap();
    let lbrace = tree
        .children(owner(f, last))
        .find(|&c| tree.tok_start[c as usize] > last)
        .filter(|&c| tree.k(c) == K::Call)
        .and_then(|c| tree.child(c, K::LambdaArgument))
        .and_then(|a| tree.child(a, K::Lambda))
        .and_then(|l| tree.child(l, K::FunctionLiteral))
        .and_then(|fl| first_own(f, fl, T::LBrace));
    let (rs, re) = f.span(ce.root);
    let mut ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, rs, re));
    let stop = match lbrace {
        Some(b) => f.tok(b).start,
        None => re,
    };
    ln = line::take_before(ln, stop);
    line::length(f, ln) > max
}

fn is_java_class_ref(f: &KtFile, op: u32) -> bool {
    let tree = f.tree;
    let p = owner(f, op);
    if tree.k(p) != K::DotQualified {
        return false;
    }
    let recv = tree.first_child(p);
    let sel = tree.children(p).find(|&c| tree.tok_start[c as usize] > op);
    recv.is_some_and(|r| tree.k(r) == K::ClassLiteral && tree.tok_end[r as usize] == op)
        && sel.is_some_and(|s| tree.k(s) == K::NameRef && f.text(s) == b"java")
}

fn is_ref_expr(f: &KtFile, op: u32) -> bool {
    let tree = f.tree;
    let p = owner(f, op);
    if tree.k(p) != K::DotQualified {
        return false;
    }
    let rhs_ref = |n: u32| match tree.k(n) {
        K::This | K::Super => tree.first_child(n).is_none(),
        _ => tree.children(n).last().is_some_and(|c| tree.k(c) == K::NameRef),
    };
    let Some(first) = tree.first_child(p) else { return false };
    (tree.k(first) == K::NameRef || rhs_ref(first)) && rhs_ref(p)
}

fn should_stay_after_closing(f: &KtFile, op: u32) -> bool {
    let mut prev = prev_leaf_of_tok(f, op);
    while let Some(l) = prev {
        if !l.is_ws() {
            break;
        }
        prev = prev_leaf(f, l);
    }
    let Some(Leaf::Tok(t)) = prev else { return false };
    let k = f.tok(t).kind;
    if !matches!(k, T::CloseQuote | T::RBrace | T::RBracket | T::RPar) {
        return false;
    }
    if prev_leaf_of_tok(f, t).is_some_and(|l| l.is_ws_with_newline(f)) {
        return true;
    }
    k == T::CloseQuote && {
        let s = owner(f, t);
        f.tree.k(s) == K::StringTemplate && f.tree.children(s).any(|c| f.text(c) == b"\n")
    }
}

fn cmc_preceded_by_comment(f: &KtFile, op: u32) -> bool {
    let tree = f.tree;
    let p = owner(f, op);
    let (s, e) = (tree.tok_start[p as usize], tree.tok_end[p as usize]);
    let mut t = s;
    while t + 1 < e {
        let c = tree.children(p).find(|&c| tree.tok_start[c as usize] <= t && t < tree.tok_end[c as usize]);
        let next = match c {
            Some(c) => tree.tok_end[c as usize] - 1,
            None => t,
        };
        if next + 1 >= e {
            break;
        }
        if leaves::comments_in(f, f.tok(next).end, f.tok(next + 1).start).next().is_some() {
            return true;
        }
        t = next + 1;
    }
    false
}

pub(super) fn fix_chain_method_continuation(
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
    let max = max_line_length_for(props);
    let key = "ktlint_chain_method_rule_force_multiline_when_chain_operator_count_greater_or_equal_than";
    let force = match ec.props.raw(key) {
        None => 4,
        Some(v) if v.eq_ignore_ascii_case("unset") => usize::MAX,
        Some(v) => match v.parse::<i64>() {
            Ok(x) if x > 0 => x as usize,
            _ => 4,
        },
    };
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        if !cmc_chainable(tree.k(n)) {
            continue;
        }
        if tree.parent_of(n).is_some_and(|p| cmc_chainable(tree.k(p))) {
            continue;
        }
        let Some(ce) = to_chained(f, n) else { continue };
        if tree.parent_of(ce.root).is_some_and(|p| tree.k(p) == K::LongTemplateEntry) {
            continue;
        }
        let on_string = prev_code_sibling_of_tok(f, ce.ops[0])
            .is_some_and(|e| matches!(e, Elem::Node(p) if tree.k(p) == K::StringTemplate));
        let wrap_before = if ce.between {
            true
        } else if on_string && !ce.after {
            false
        } else if !ce.before_first && !ce.after {
            ce.ops.len() >= force
        } else {
            false
        };
        let exceeds = cmc_exceeds_max(f, &ce, max);
        let base_ind = indent20(f, f.span(ce.root).0);
        let child_ind = format!("{base_ind}{unit}");
        for &op in &ce.ops {
            if is_java_class_ref(f, op) || is_ref_expr(f, op) {
                continue;
            }
            if should_stay_after_closing(f, op) {
                if prev_leaf_of_tok(f, op).is_some_and(|l| l.is_ws_with_newline(f))
                    && !supp.suppressed(f.tok(op).start, "standard:chain-method-continuation")
                {
                    upsert_ws_before(f, f.tok(op).start, String::new(), edits);
                }
            } else if wrap_before || exceeds || cmc_preceded_by_comment(f, op) {
                let prev = prev_leaf_of_tok(f, op);
                let needs = match prev {
                    Some(Leaf::Comment(_)) => true,
                    Some(Leaf::Ws(..)) => !prev.is_some_and(|l| l.is_ws_with_newline(f)),
                    _ => true,
                };
                if needs && !supp.suppressed(f.tok(op).start, "standard:chain-method-continuation") {
                    upsert_ws_before(f, f.tok(op).start, child_ind.clone(), edits);
                }
            }
            if let Some(Leaf::Ws(s, e)) = next_leaf_of_tok(f, op) {
                if text(f, s, e).contains(&b'\n')
                    && !supp.suppressed(s.saturating_sub(1), "standard:chain-method-continuation")
                {
                    edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:function-signature

struct FunSig {
    fun: u32,
    vpl: u32,
    params: Vec<u32>,
    sig_start: u32,
    sig_end: u32,
    eq: Option<u32>,
    child_indent: String,
    indent: String,
}

fn ws_before_param_node(f: &KtFile, p: u32) -> Option<Leaf> {
    line::leaf_at(f, psi_start(f, p)).and_then(|l| prev_leaf(f, l)).filter(|l| l.is_ws())
}

fn fun_signature_start(f: &KtFile, fun: u32) -> Option<u32> {
    let tree = f.tree;
    let Some(m) = tree.child(fun, K::ModifierList) else {
        return first_tok(f, fun).map(|t| f.tok(t).start);
    };
    let (ms, me) = f.span(m);
    let mut cur = line::leaf_at(f, ms);
    while let Some(l) = cur {
        if l.start(f) >= me {
            break;
        }
        match l {
            Leaf::Ws(..) => {}
            Leaf::Comment(_) => return Some(l.start(f)),
            Leaf::Tok(t) => match child_of(f, m, t) {
                Elem::Node(c) => match tree.k(c) {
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
                Elem::Tok(_) => return Some(l.start(f)),
            },
        }
        cur = next_leaf(f, l);
    }
    let after = tree.tok_end[m as usize];
    ((after as usize) < f.lexed.toks.len()).then(|| f.tok(after).start)
}

fn fun_sig_length(f: &KtFile, fx: &FunSig) -> i32 {
    (fx.indent.len() as i32 - 1) + u16_len(text(f, fx.sig_start, fx.sig_end)) as i32
}

fn fun_fix_params(
    f: &KtFile,
    fx: &FunSig,
    multiline: bool,
    dry: bool,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) -> i32 {
    let mut corr = 0i32;
    let Some(lpar) = first_tok(f, fx.vpl) else { return 0 };
    if fx.params.is_empty() {
        if let Some(Leaf::Ws(s, e)) = next_leaf_of_tok(f, lpar) {
            if dry {
                corr -= u16_len(text(f, s, e)) as i32;
            } else if !supp.suppressed(s, "standard:function-signature") {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
            }
        }
        return corr;
    }
    let first = fx.params[0];
    let ws = ws_before_param_node(f, first);
    if multiline {
        if ws.is_none_or(|w| w.text(f) != fx.child_indent.as_bytes()) {
            if dry {
                corr += fx.child_indent.len() as i32 - ws.map_or(0, |w| u16_len(w.text(f)) as i32);
            } else if !supp.suppressed(psi_start(f, first), "standard:function-signature") {
                upsert_ws_before(f, psi_start(f, first), fx.child_indent.clone(), edits);
            }
        }
    } else if let Some(w @ Leaf::Ws(s, e)) = ws {
        if dry {
            corr -= u16_len(w.text(f)) as i32;
        } else if !supp.suppressed(psi_start(f, first), "standard:function-signature") {
            edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
        }
    }
    for &p in &fx.params[1..] {
        let ws = ws_before_param_node(f, p);
        if multiline {
            if ws.is_none_or(|w| w.text(f) != fx.child_indent.as_bytes()) {
                if dry {
                    corr += fx.child_indent.len() as i32 - ws.map_or(0, |w| u16_len(w.text(f)) as i32);
                } else if !supp.suppressed(psi_start(f, p), "standard:function-signature") {
                    upsert_ws_before(f, psi_start(f, p), fx.child_indent.clone(), edits);
                }
            }
        } else if ws.is_none_or(|w| w.text(f) != b" ") {
            if dry {
                corr += 1 - ws.map_or(0, |w| u16_len(w.text(f)) as i32);
            } else if !supp.suppressed(psi_start(f, p), "standard:function-signature") {
                upsert_ws_before(f, psi_start(f, p), " ".to_string(), edits);
            }
        }
    }
    if let Some(r) = last_own(f, fx.vpl, T::RPar) {
        let ws = prev_leaf_of_tok(f, r).filter(|l| l.is_ws());
        if multiline {
            if ws.is_none_or(|w| w.text(f) != fx.indent.as_bytes()) {
                if dry {
                    corr += fx.indent.len() as i32 - ws.map_or(0, |w| u16_len(w.text(f)) as i32);
                } else if !supp.suppressed(f.tok(r).start, "standard:function-signature") {
                    upsert_ws_before(f, f.tok(r).start, fx.indent.clone(), edits);
                }
            }
        } else if let Some(w @ Leaf::Ws(s, e)) = ws {
            if dry {
                corr -= u16_len(w.text(f)) as i32;
            } else if !supp.suppressed(s, "standard:function-signature") {
                edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
            }
        }
    }
    corr
}

fn fun_fix_body_block(f: &KtFile, fx: &FunSig, dry: bool, supp: &Suppressions, edits: &mut Vec<Edit>) -> i32 {
    let tree = f.tree;
    let Some(b) = tree.child(fx.fun, K::Block) else { return 0 };
    let Some(lb) = first_tok(f, b).filter(|&t| f.tok(t).kind == T::LBrace) else { return 0 };
    let ws = prev_leaf_of_tok(f, lb).filter(|l| l.is_ws());
    if ws.is_none_or(|w| w.text(f) != b" ") {
        if dry {
            return 1 - ws.map_or(0, |w| u16_len(w.text(f)) as i32);
        }
        if !supp.suppressed(f.tok(lb).start, "standard:function-signature") {
            upsert_ws_before(f, f.tok(lb).start, " ".to_string(), edits);
        }
    }
    0
}

fn multiline_string_template_at(f: &KtFile, start: u32) -> bool {
    let Some(Leaf::Tok(t)) = line::leaf_at(f, start) else { return false };
    f.tok(t).kind == T::OpenQuote && t + 1 < tok_count(f) && f.tok_text(t + 1).starts_with(b"\n")
}

fn fun_fix_body_expr(
    f: &KtFile,
    fx: &FunSig,
    wrapping: &str,
    remaining: i32,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let Some(eq) = fx.eq else { return };
    let Some(after) = next_leaf_of_tok(f, eq) else { return };
    let fun_end = psi_range(f, fx.fun).1;
    let expr_start = if after.is_ws() {
        next_leaf(f, after).map_or(fun_end, |l| l.start(f))
    } else {
        after.start(f)
    };
    let expr_text = String::from_utf8_lossy(text(f, expr_start, fun_end.max(expr_start))).into_owned();
    let lines: Vec<&str> = expr_text.split('\n').collect();
    let first_len = lines.first().map_or(0, |l| l.encode_utf16().count() as i32);
    let sig = String::from_utf8_lossy(text(f, fx.sig_start, fx.sig_end));
    let last_line = sig.rsplit('\n').next().unwrap_or("");
    let multiline_without_type = last_line.trim_start_matches(|c: char| c.is_whitespace()) == ") =";
    if after.is_ws_with_newline(f) {
        let next_tok = eq + 1;
        if let Some(e) = f.tree.children(fx.fun).find(|&c| f.tree.tok_start[c as usize] == next_tok) {
            if f.tree.k(e) == K::Annotated {
                return;
            }
        }
        let merge = wrapping != "always"
            && first_len < remaining
            && ((wrapping == "default" && !multiline_string_template_at(f, expr_start))
                || (wrapping == "multiline" && lines.len() == 1)
                || multiline_without_type);
        if merge {
            if let Leaf::Ws(s, e) = after {
                if !supp.suppressed(s, "standard:function-signature") {
                    edits.push(Edit { start: s as usize, end: e as usize, replacement: " ".to_string() });
                }
            }
        }
    } else if after.is_ws() || after.is_comment() || matches!(after, Leaf::Tok(_)) {
        let ws = after.is_ws().then_some(after);
        if multiline_without_type && first_len + 1 <= remaining && wrapping != "always" {
            if ws.is_none_or(|w| w.text(f) != b" ") && !supp.suppressed(expr_start, "standard:function-signature") {
                upsert_ws_before(f, expr_start, " ".to_string(), edits);
            }
        } else if (first_len + 1 > remaining || (wrapping == "multiline" && lines.len() > 1) || wrapping == "always")
            && !supp.suppressed(expr_start, "standard:function-signature")
        {
            upsert_ws_before(f, expr_start, fx.child_indent.clone(), edits);
        }
    }
}

pub(super) fn fix_function_signature(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let official = ec.code_style() == CodeStyle::KtlintOfficial;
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
    let max = max_line_length_for(props);
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        if tree.k(n) != K::Fun {
            continue;
        }
        let Some(vpl) = tree.child(n, K::ValueParameterList) else { continue };
        let Some(sig_start) = fun_signature_start(f, n) else { continue };
        let block_lbrace = tree.child(n, K::Block).and_then(|b| first_tok(f, b)).filter(|&t| f.tok(t).kind == T::LBrace);
        let eq = first_own(f, n, T::Eq);
        let sig_end = match (block_lbrace, eq) {
            (Some(b), _) => f.tok(b).end,
            (None, Some(e)) => f.tok(e).end,
            _ => psi_range(f, n).1,
        };
        if leaves::comments_in(f, sig_start, sig_end).any(|c| f.lexed.comments[c as usize].kind != CommentKind::KDoc) {
            continue;
        }
        let params: Vec<u32> = tree.children(vpl).filter(|&c| tree.k(c) == K::ValueParameter).collect();
        let indent = indent20(f, psi_start(f, n));
        let child_indent = format!("{indent}{unit}");
        let fx = FunSig { fun: n, vpl, params, sig_start, sig_end, eq, child_indent, indent };
        let force = fx.params.len() >= force_count
            || fx.params.iter().any(|&p| {
                let (s, e) = psi_range(f, p);
                text(f, s, e).contains(&b'\n')
            })
            || (official && fx.params.iter().any(|&p| param_annotated(f, p)));
        if max != i32::MAX {
            let single = fun_sig_length(f, &fx)
                + fun_fix_params(f, &fx, false, true, supp, edits)
                + if eq.is_none() { fun_fix_body_block(f, &fx, true, supp, edits) } else { 0 };
            let rewrite = !fx.params.is_empty() && single > max;
            if !force && !rewrite {
                fun_fix_params(f, &fx, false, false, supp, edits);
                if eq.is_none() {
                    fun_fix_body_block(f, &fx, false, supp, edits);
                } else {
                    fun_fix_body_expr(f, &fx, wrapping, max - single, supp, edits);
                }
            } else {
                fun_fix_params(f, &fx, true, false, supp, edits);
                if eq.is_none() {
                    fun_fix_body_block(f, &fx, false, supp, edits);
                } else {
                    let rpar = last_own(f, vpl, T::RPar);
                    let from = rpar.map_or(fx.sig_end, |r| f.tok(r).start);
                    let last_len = (fx.indent.len() as i32 - 1) + u16_len(text(f, from, fx.sig_end.max(from))) as i32;
                    fun_fix_body_expr(f, &fx, wrapping, max - last_len, supp, edits);
                }
            }
        } else {
            let single_line = !text(f, sig_start, sig_end).contains(&b'\n');
            fun_fix_params(f, &fx, force || !single_line, false, supp, edits);
            fun_fix_body_expr(f, &fx, wrapping, i32::MAX, supp, edits);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// standard:class-signature

struct ClsSig {
    class: u32,
    vpl: Option<u32>,
    params: Vec<u32>,
}

fn cls_contains_eol_comment(f: &KtFile, c: &ClsSig) -> bool {
    let Some(vpl) = c.vpl else { return false };
    let (s, e) = f.span(vpl);
    leaves::comments_in(f, s, e).any(|i| {
        f.lexed.comments[i as usize].kind == CommentKind::Line && super::comment_util::comment_parent_bound(f, i) == vpl
    })
}

fn cls_signature_start(f: &KtFile, class: u32) -> u32 {
    let tree = f.tree;
    if let Some(m) = tree.child(class, K::ModifierList) {
        let (ms, me) = f.span(m);
        let mut cur = line::leaf_at(f, ms);
        while let Some(l) = cur {
            if l.start(f) >= me {
                break;
            }
            match l {
                Leaf::Ws(..) => {}
                Leaf::Comment(i) if f.lexed.comments[i as usize].kind == CommentKind::Line => {}
                Leaf::Tok(t) => {
                    if is_own(f, m, t) {
                        return f.tok(t).start;
                    }
                    let end = match child_of(f, m, t) {
                        Elem::Node(a) => tree.tok_end[a as usize] - 1,
                        Elem::Tok(t) => t,
                    };
                    cur = next_leaf_of_tok(f, end);
                    continue;
                }
                Leaf::Comment(_) => return l.start(f),
            }
            cur = next_leaf(f, l);
        }
        let last = tree.tok_end[m as usize];
        return f.tok(last).start;
    }
    f.tok(tree.tok_start[class as usize]).start
}

fn cls_signature_end(f: &KtFile, class: u32, exclude_super_types: bool) -> u32 {
    let tree = f.tree;
    if exclude_super_types {
        if let Some(colon) = first_own(f, class, T::Colon) {
            return f.tok(colon).end;
        }
    }
    if let Some(b) = tree.child(class, K::ClassBody).and_then(|b| first_tok(f, b)) {
        return f.tok(b).end;
    }
    psi_range(f, class).1
}

fn cls_indent_len(f: &KtFile, start: u32) -> i32 {
    let mut cur = line::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        if l.is_ws() {
            let t = l.text(f);
            if let Some(i) = t.iter().rposition(|&b| b == b'\n') {
                return (t.len() - i - 1) as i32;
            }
        }
        cur = prev_leaf(f, l);
    }
    0
}

fn cls_has_modifier(f: &KtFile, n: u32, word: &[u8]) -> bool {
    let tree = f.tree;
    tree.child(n, K::ModifierList).is_some_and(|m| own_toks(f, m).any(|t| f.tok_text(t) == word))
}

fn cls_redundant_parens(f: &KtFile, c: &ClsSig) -> Option<u32> {
    let tree = f.tree;
    let vpl = c.vpl?;
    if cls_has_modifier(f, c.class, b"expect") {
        return None;
    }
    let (s, e) = f.span(vpl);
    if leaves::comments_in(f, s, e).next().is_some() {
        return None;
    }
    let first = tree.tok_start[vpl as usize];
    if first > 0 && f.tok(first - 1).kind == T::Ident && f.tok_text(first - 1) == b"constructor" {
        return None;
    }
    let delegates = tree.child(c.class, K::ClassBody).and_then(|b| tree.child(b, K::SecondaryConstructor)).is_some();
    if delegates {
        return None;
    }
    Some(vpl)
}

fn cls_dry_run_corr(f: &KtFile, c: &ClsSig) -> i32 {
    let mut corr = 0i32;
    let Some(vpl) = c.vpl else { return 0 };
    if c.params.is_empty() {
        if let Some(v) = cls_redundant_parens(f, c) {
            let (s, e) = f.span(v);
            corr -= u16_len(text(f, s, e)) as i32;
        }
        return corr;
    }
    if let Some(ws) = ws_before_param_node(f, c.params[0]) {
        corr -= ws.text(f).len() as i32;
    }
    for &p in &c.params[1..] {
        let ws = ws_before_param_node(f, p);
        if ws.is_none_or(|w| w.text(f) != b" ") {
            corr += 1 - ws.map_or(0, |w| w.text(f).len() as i32);
        }
    }
    if let Some(rpar) = last_own(f, vpl, T::RPar) {
        if let Some(ws) = prev_leaf_of_tok(f, rpar).filter(|l| l.is_ws()) {
            corr -= ws.text(f).len() as i32;
        }
    }
    corr
}

fn cls_signature_length(f: &KtFile, c: &ClsSig, exclude_super_types: bool) -> i32 {
    let s = cls_signature_start(f, c.class);
    let e = cls_signature_end(f, c.class, exclude_super_types);
    let len = u16_len(text(f, s, e.max(s))) as i32;
    cls_indent_len(f, psi_start(f, c.class)) + len + cls_dry_run_corr(f, c)
}

fn cls_signature_multiline(f: &KtFile, c: &ClsSig) -> bool {
    let s = cls_signature_start(f, c.class);
    let e = cls_signature_end(f, c.class, true);
    let mut cur = line::leaf_at(f, s);
    while let Some(l) = cur {
        if l.start(f) >= e {
            break;
        }
        let nl = l.text(f).contains(&b'\n');
        if nl && (l.is_ws() || matches!(l, Leaf::Comment(i) if f.lexed.comments[i as usize].kind == CommentKind::KDoc)) {
            return true;
        }
        cur = next_leaf(f, l);
    }
    false
}

fn ws_without_nl_or_none(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_none_or(|l| l.is_ws() && !l.text(f).contains(&b'\n'))
}

fn is_eol_comment(f: &KtFile, l: Option<Leaf>) -> bool {
    matches!(l, Some(Leaf::Comment(i)) if f.lexed.comments[i as usize].kind == CommentKind::Line)
}

pub(super) fn fix_class_signature(
    f: &KtFile,
    props: &Props,
    supp: &Suppressions,
    edits: &mut Vec<Edit>,
) {
    let ec = EcView { props };
    if ec.indent_size() <= 0 {
        return;
    }
    let official = ec.code_style() == CodeStyle::KtlintOfficial;
    let key = "ktlint_class_signature_rule_force_multiline_when_parameter_count_greater_or_equal_than";
    let default_force = if official { 1 } else { usize::MAX };
    let force = match ec.props.raw(key) {
        None => default_force,
        Some(v) if v.eq_ignore_ascii_case("unset") => usize::MAX,
        Some(v) => match v.parse::<i64>() {
            Ok(x) if x > 0 => x as usize,
            _ => default_force,
        },
    };
    let max = max_line_length_for(props);
    let max_set = max != i32::MAX;
    let unit = indent_unit(&ec);
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        if tree.k(n) != K::Class {
            continue;
        }
        let vpl = tree.child(n, K::PrimaryConstructor).and_then(|pc| tree.child(pc, K::ValueParameterList));
        let params: Vec<u32> = vpl
            .map(|v| tree.children(v).filter(|&c| tree.k(c) == K::ValueParameter).collect())
            .unwrap_or_default();
        let c = ClsSig { class: n, vpl, params };
        let wrap = c.params.len() >= force
            || c.params.iter().any(|&p| {
                let (s, e) = psi_range(f, p);
                text(f, s, e).contains(&b'\n')
            })
            || (official && c.params.iter().any(|&p| param_annotated(f, p)))
            || (max_set && cls_signature_length(f, &c, true) > max)
            || (!max_set && cls_signature_multiline(f, &c))
            || cls_contains_eol_comment(f, &c);
        let base_ind = indent20(f, psi_start(f, n));
        let child_ind = format!("{base_ind}{unit}");

        if let Some(vpl) = c.vpl {
            if c.params.is_empty() {
                if let Some(v) = cls_redundant_parens(f, &c) {
                    let (vs, ve) = f.span(v);
                    if !supp.suppressed(vs, "standard:class-signature") {
                        edits.push(Edit { start: vs as usize, end: ve as usize, replacement: String::new() });
                    }
                }
            } else {
                let first = c.params[0];
                let ws = ws_before_param_node(f, first);
                if wrap {
                    if ws_without_nl_or_none(f, ws) && !supp.suppressed(psi_start(f, first), "standard:class-signature") {
                        upsert_ws_before(f, psi_start(f, first), child_ind.clone(), edits);
                    }
                } else if let Some(Leaf::Ws(s, e)) = ws {
                    if !supp.suppressed(psi_start(f, first), "standard:class-signature") {
                        edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
                    }
                }
                for &p in &c.params[1..] {
                    let ws = ws_before_param_node(f, p);
                    if wrap {
                        if ws_without_nl_or_none(f, ws) && !supp.suppressed(psi_start(f, p), "standard:class-signature") {
                            upsert_ws_before(f, psi_start(f, p), child_ind.clone(), edits);
                        }
                    } else if ws.is_none_or(|w| w.text(f) != b" ")
                        && !supp.suppressed(psi_start(f, p), "standard:class-signature")
                    {
                        upsert_ws_before(f, psi_start(f, p), " ".to_string(), edits);
                    }
                }
                let rpar = last_own(f, vpl, T::RPar);
                let ws = rpar.and_then(|r| prev_leaf_of_tok(f, r)).filter(|l| l.is_ws());
                if wrap {
                    if let Some(r) = rpar {
                        if ws_without_nl_or_none(f, ws) && !supp.suppressed(f.tok(r).start, "standard:class-signature") {
                            upsert_ws_before(f, f.tok(r).start, base_ind.clone(), edits);
                        }
                    }
                } else if let Some(Leaf::Ws(s, e)) = ws {
                    if !supp.suppressed(s, "standard:class-signature") {
                        edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
                    }
                }
            }
        }

        if let Some(list) = tree.child(n, K::SuperTypeList) {
            let types: Vec<u32> = tree.children(list).collect();
            if let Some(&first) = types.first() {
                let ws_before = |t: u32| -> Option<Leaf> {
                    prev_leaf_of_tok(f, tree.tok_start[t as usize]).filter(|l| l.is_ws())
                };
                // After the parameters' white space is corrected the constructor is multiline when
                // its parameters are wrapped.
                let multiline_after = if c.params.is_empty() { None } else { Some(wrap) };
                let moved = cls_move_super_type_call(f, supp, &c, list, &types, multiline_after, &child_ind, edits);
                if moved {
                    // The super types' white space is corrected with the move.
                } else if types.len() == 1 {
                    let start = f.span(first).0;
                    if wrap {
                        if let Some(w) = ws_before(first) {
                            if w.text(f).contains(&b'\n')
                                && !is_eol_comment(f, prev_leaf(f, w))
                                && w.text(f) != b" "
                                && !supp.suppressed(start, "standard:class-signature")
                            {
                                upsert_ws_before(f, start, " ".to_string(), edits);
                            }
                        }
                    } else {
                        let ws = ws_before(first);
                        if !node_has_nl(f, list) && !(cls_signature_length(f, &c, false) > max) {
                            if ws.is_none_or(|w| w.text(f) != b" ") && !supp.suppressed(start, "standard:class-signature") {
                                upsert_ws_before(f, start, " ".to_string(), edits);
                            }
                        } else if ws_without_nl_or_none(f, ws) && !supp.suppressed(start, "standard:class-signature") {
                            upsert_ws_before(f, start, child_ind.clone(), edits);
                        }
                    }
                } else {
                    let multiline_constructor = c.vpl.and_then(|v| last_own(f, v, T::RPar)).is_some_and(|r| {
                        let mut p = prev_leaf_of_tok(f, r);
                        while let Some(l) = p {
                            if !l.is_comment() {
                                break;
                            }
                            p = prev_leaf(f, l);
                        }
                        p.is_some_and(|l| l.is_ws_with_newline(f))
                    });
                    for (i, &t) in types.iter().enumerate() {
                        let ws = ws_before(t);
                        let start = f.span(t).0;
                        if i == 0 && multiline_constructor {
                            let after_eol = ws.is_some_and(|w| is_eol_comment(f, prev_leaf(f, w)));
                            if !after_eol
                                && ws.is_none_or(|w| w.text(f) != b" ")
                                && !supp.suppressed(start, "standard:class-signature")
                            {
                                upsert_ws_before(f, start, " ".to_string(), edits);
                            }
                        } else if ws_without_nl_or_none(f, ws) && !supp.suppressed(start, "standard:class-signature") {
                            upsert_ws_before(f, start, child_ind.clone(), edits);
                        }
                    }
                }
                if !moved {
                    cls_super_type_call_ws(f, supp, &types, edits);
                }
            }
        }

        if let Some(body) = tree.child(n, K::ClassBody) {
            if let Some(b) = first_tok(f, body) {
                if prev_leaf_of_tok(f, b).is_none_or(|l| l.text(f) != b" ")
                    && !supp.suppressed(f.tok(b).start, "standard:class-signature")
                {
                    upsert_ws_before(f, f.tok(b).start, " ".to_string(), edits);
                }
            }
        }
    }
}

/// "No whitespace expected": the white space between a super type call's type and its arguments.
fn cls_super_type_call_ws(f: &KtFile, supp: &Suppressions, types: &[u32], edits: &mut Vec<Edit>) {
    let tree = f.tree;
    for &t in types {
        if tree.k(t) != K::SuperTypeCallEntry {
            continue;
        }
        let Some(args) = tree.child(t, K::ValueArgumentList) else { continue };
        let a = tree.tok_start[args as usize];
        if a == 0 {
            continue;
        }
        let (gs, ge) = (f.tok(a - 1).end, f.tok(a).start);
        let mut cur = line::leaf_at(f, gs);
        while let Some(l) = cur {
            if l.start(f) >= ge {
                break;
            }
            if let Leaf::Ws(s, e) = l {
                if !supp.suppressed(s, "standard:class-signature") {
                    edits.push(Edit { start: s as usize, end: e as usize, replacement: String::new() });
                }
                break;
            }
            cur = next_leaf(f, l);
        }
    }
}

/// "Super type call must be first super type": ktlint moves the first super type call of a list
/// that does not start with one before the first super type, without the white space before it,
/// and the comma before the call between the two. It then corrects the white space of the super
/// types in the order they had: the one that was first as the first (a single space after a
/// multiline constructor, else a line of its own), the call as one of the others. `true` when
/// the list is rewritten here (or left alone, where ktlint's move breaks the file).
#[allow(clippy::too_many_arguments)]
fn cls_move_super_type_call(
    f: &KtFile,
    supp: &Suppressions,
    c: &ClsSig,
    list: u32,
    types: &[u32],
    multiline_after: Option<bool>,
    child_ind: &str,
    edits: &mut Vec<Edit>,
) -> bool {
    const ID: &str = "standard:class-signature";
    let tree = f.tree;
    let Some(&first) = types.first() else { return false };
    if tree.k(first) == K::SuperTypeCallEntry {
        return false;
    }
    let Some(&call) = types.iter().find(|&&t| tree.k(t) == K::SuperTypeCallEntry) else { return false };
    let (cs, ce) = f.span(call);
    if supp.suppressed(cs, ID) {
        return false;
    }
    let (fs, _) = f.span(first);
    let (_, le) = f.span(list);
    // The comma before the call: the nearest of the list's own.
    let Some(comma) = own_toks(f, list).filter(|&t| f.tok(t).kind == T::Comma && f.tok(t).start < cs).last() else { return false };
    let (ks, ke) = (f.tok(comma).start, f.tok(comma).end);
    // The white space right before the call goes.
    let call_leaf = line::leaf_at(f, cs);
    let ws_start = match call_leaf.and_then(|l| prev_leaf(f, l)) {
        Some(Leaf::Ws(s, e)) if e == cs => s,
        _ => cs,
    };
    // A line comment between the comma and the call would then comment out what follows the
    // call (docs/KNOWN-GAPS.md): the list is left as it is.
    if f.lexed.comments.iter().any(|cm| cm.end == ws_start && cm.start >= ke && cm.kind == CommentKind::Line) {
        return true;
    }
    let ws_before = |t: u32| -> Option<Leaf> { prev_leaf_of_tok(f, tree.tok_start[t as usize]).filter(|l| l.is_ws()) };
    // The corrections inside the pieces that move: the other super types' white space, and the
    // white space inside the calls.
    let mut inner: Vec<Edit> = Vec::new();
    for &t in types {
        if t == first || t == call {
            continue;
        }
        let start = f.span(t).0;
        if ws_without_nl_or_none(f, ws_before(t)) && !supp.suppressed(start, ID) {
            upsert_ws_before(f, start, child_ind.to_string(), &mut inner);
        }
    }
    cls_super_type_call_ws(f, supp, types, &mut inner);
    inner.sort_by_key(|e| (e.start, e.end));
    let render = |a: u32, b: u32| -> String {
        let (a, b) = (a as usize, b as usize);
        let mut out = String::new();
        let mut at = a;
        for e in inner.iter().filter(|e| e.start >= a && e.end <= b) {
            if e.start < at {
                continue;
            }
            out.push_str(&String::from_utf8_lossy(&f.src[at..e.start]));
            out.push_str(&e.replacement);
            at = e.end;
        }
        out.push_str(&String::from_utf8_lossy(&f.src[at..b]));
        out
    };
    // The white space before the list: now the call's, which is not the first of the super
    // types as ktlint goes through them.
    let list_ws = ws_before(first);
    let region_start = list_ws.map_or(fs, |w| w.start(f));
    let mut new = String::new();
    if ws_without_nl_or_none(f, list_ws) {
        new.push_str(child_ind);
    } else if let Some(w) = list_ws {
        new.push_str(&String::from_utf8_lossy(w.text(f)));
    }
    new.push_str(&render(cs, ce));
    new.push(',');
    // The super type that was first: no white space before it after the move.
    let multiline = multiline_after.unwrap_or_else(|| {
        c.vpl.and_then(|v| last_own(f, v, T::RPar)).is_some_and(|r| {
            let mut p = prev_leaf_of_tok(f, r);
            while let Some(l) = p {
                if !l.is_comment() {
                    break;
                }
                p = prev_leaf(f, l);
            }
            p.is_some_and(|l| l.is_ws_with_newline(f))
        })
    });
    if !supp.suppressed(fs, ID) {
        new.push_str(if multiline { " " } else { child_ind });
    }
    new.push_str(&render(fs, ks));
    new.push_str(&render(ke, ws_start));
    new.push_str(&render(ce, le));
    edits.push(Edit { start: region_start as usize, end: le as usize, replacement: new });
    true
}

// ---------------------------------------------------------------------------------------------
// standard:function-literal

struct FlCtx {
    lbrace: u32,
    rbrace: u32,
    arrow: Option<u32>,
    block: (u32, u32),
    max: i32,
    base_ind: String,
    child_ind: String,
}

fn fl_block_extent(f: &KtFile, after: u32, rbrace: u32) -> (u32, u32) {
    let mut start = None;
    let mut end = 0;
    let mut cur = next_leaf_of_tok(f, after);
    while let Some(l) = cur {
        if l == Leaf::Tok(rbrace) {
            break;
        }
        if !l.is_ws() {
            if start.is_none() {
                start = Some(l.start(f));
            }
            end = l.end(f);
        }
        cur = next_leaf(f, l);
    }
    match start {
        Some(s) => (s, end),
        None => {
            let r = f.tok(rbrace).start;
            (r, r)
        }
    }
}

fn fl_ws_without_nl(f: &KtFile, l: Option<Leaf>) -> bool {
    l.is_some_and(|l| l.is_ws() && !l.text(f).contains(&b'\n'))
}

fn fl_wrap_first_param(f: &KtFile, cx: &FlCtx, fl: u32, vpl: u32, params: &[u32]) -> bool {
    let tree = f.tree;
    let Some(&first) = params.first() else { return false };
    let Some(lambda) = tree.parent_of(fl) else { return false };
    if tree.k(lambda) != K::Lambda || tree.parent_of(lambda).is_none_or(|p| tree.k(p) != K::LambdaArgument) {
        return false;
    }
    let Some(last) = last_tok(f, first) else { return false };
    let mut stop = next_leaf_of_tok(f, last);
    while let Some(l) = stop {
        if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
            break;
        }
        stop = next_leaf(f, l);
    }
    let (vs, _) = f.span(vpl);
    let mut ln = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, vs, vs));
    if let Some(s) = stop {
        ln = line::take_through(ln, s.end(f));
    }
    line::length(f, ln) > cx.max
}

fn fl_does_not_fit(f: &KtFile, cx: &FlCtx, vpl: u32) -> bool {
    let lb = Leaf::Tok(cx.lbrace);
    let ln = line::take_through(line::drop_trailing_eol_comment(f, line::on_line_of_leaf(f, lb)), f.tok(cx.lbrace).end);
    let lbrace_len = line::length(f, ln);
    let mut single = 0i32;
    if let (Some(s), Some(e)) = (first_tok(f, vpl), last_tok(f, vpl)) {
        let mut cur = Some(Leaf::Tok(s));
        while let Some(l) = cur {
            single += if l.is_ws() { 1 } else { u16_len(l.text(f)) as i32 };
            if l == Leaf::Tok(e) {
                break;
            }
            cur = next_leaf(f, l);
        }
    }
    lbrace_len + 1 + single + 3 > cx.max
}

fn fl_wrap_after_arrow(f: &KtFile, cx: &FlCtx, arrow: u32, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let next = next_leaf_of_tok(f, arrow);
    if next.is_some_and(|l| l.is_ws_with_newline(f)) {
        return;
    }
    if !supp.suppressed(f.tok(arrow).end, "standard:function-literal") {
        upsert_ws_after(f, f.tok(arrow).end, cx.child_ind.clone(), edits);
    }
}

fn fl_wrap_before_rbrace(f: &KtFile, cx: &FlCtx, supp: &Suppressions, edits: &mut Vec<Edit>) {
    if !prev_leaf_of_tok(f, cx.rbrace).is_some_and(|l| l.is_ws_with_newline(f))
        && !supp.suppressed(f.tok(cx.rbrace).start, "standard:function-literal")
    {
        upsert_ws_before(f, f.tok(cx.rbrace).start, cx.base_ind.clone(), edits);
    }
}

pub(super) fn fix_function_literal(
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
    let max = max_line_length_for(props);
    let tree = f.tree;
    for n in 0..tree.len() {
        super::fix::site_break(edits);
        if tree.k(n) != K::FunctionLiteral {
            continue;
        }
        let Some(lbrace) = first_own(f, n, T::LBrace) else { continue };
        let Some(rbrace) = last_own(f, n, T::RBrace) else { continue };
        let arrow = first_own(f, n, T::Arrow);
        let after = arrow.unwrap_or(lbrace);
        let block = fl_block_extent(f, after, rbrace);
        let base_ind = indent20(f, f.tok(lbrace).start);
        let child_ind = format!("{base_ind}{unit}");
        let cx = FlCtx { lbrace, rbrace, arrow, block, max, base_ind, child_ind };

        if let Some(vpl) = tree.child(n, K::ValueParameterList) {
            let params: Vec<u32> = tree.children(vpl).filter(|&c| tree.k(c) == K::ValueParameter).collect();
            let (vs, ve) = f.span(vpl);
            let multiline = !is_empty(f, vpl) && text(f, vs, ve).contains(&b'\n');
            if params.len() <= 1 && !fl_wrap_first_param(f, &cx, n, vpl, &params) {
                if !multiline {
                    fl_single_line(f, &cx, vpl, supp, edits);
                }
            } else if !multiline && !fl_does_not_fit(f, &cx, vpl) {
                fl_single_line(f, &cx, vpl, supp, edits);
            } else {
                for &p in &params {
                    let Some(t) = first_tok(f, p) else { continue };
                    if fl_ws_without_nl(f, prev_leaf_of_tok(f, t))
                        && !supp.suppressed(f.tok(t).start, "standard:function-literal")
                    {
                        upsert_ws_before(f, f.tok(t).start, cx.child_ind.clone(), edits);
                    }
                }
                if let Some(a) = cx.arrow {
                    if fl_ws_without_nl(f, prev_leaf_of_tok(f, a))
                        && !supp.suppressed(f.tok(a).start, "standard:function-literal")
                    {
                        upsert_ws_before(f, f.tok(a).start, cx.child_ind.clone(), edits);
                    }
                    fl_wrap_after_arrow(f, &cx, a, supp, edits);
                }
                fl_wrap_before_rbrace(f, &cx, supp, edits);
            }
        }

        if let Some(a) = arrow {
            if let Some(vpl) = tree.child(n, K::ValueParameterList) {
                let no_params = !tree.children(vpl).any(|c| tree.k(c) == K::ValueParameter);
                let in_when_or_if = tree
                    .ancestor(n, &[K::Lambda])
                    .and_then(|l| tree.parent_of(l))
                    .is_some_and(|p| matches!(tree.k(p), K::WhenEntry | K::Then | K::Else));
                if no_params && !in_when_or_if && cx.block.0 != cx.block.1 {
                    let a_tok = f.tok(a);
                    if !has_comment_between(f, f.tok(lbrace).end, a_tok.end)
                        && !supp.suppressed(a_tok.start, "standard:function-literal")
                    {
                        let mut end = a_tok.end as usize;
                        while end < f.src.len() && f.src[end] == b' ' {
                            end += 1;
                        }
                        edits.push(Edit { start: a_tok.start as usize, end, replacement: String::new() });
                    }
                }
            }
        }

        let (bs, be) = cx.block;
        let exceeds = || {
            let ln: Line = line::drop_trailing_eol_comment(f, line::on_line_of_node(f, bs, be));
            cx.max < line::length(f, ln)
        };
        if text(f, bs, be).contains(&b'\n') || exceeds() {
            match cx.arrow {
                Some(a) => fl_wrap_after_arrow(f, &cx, a, supp, edits),
                None => {
                    let next = next_leaf_of_tok(f, cx.lbrace);
                    let ws = next.filter(|l| l.is_ws());
                    if ws.is_none_or(|l| !l.text(f).contains(&b'\n'))
                        && !supp.suppressed(f.tok(cx.lbrace).start, "standard:function-literal")
                    {
                        upsert_ws_after(f, f.tok(cx.lbrace).end, cx.child_ind.clone(), edits);
                    }
                }
            }
            fl_wrap_before_rbrace(f, &cx, supp, edits);
        }
    }
}

fn fl_single_line(f: &KtFile, cx: &FlCtx, vpl: u32, supp: &Suppressions, edits: &mut Vec<Edit>) {
    let lb_end = f.tok(cx.lbrace).end;
    let (vs, ve) = if is_empty(f, vpl) {
        let a = f.tok(cx.arrow.unwrap_or(cx.lbrace)).start;
        (a, a)
    } else {
        f.span(vpl)
    };
    let preceded_by_comment = leaves::comments_in(f, lb_end, vs).next().is_some();
    if !preceded_by_comment
        && text(f, lb_end, vs).contains(&b'\n')
        && !supp.suppressed(vs, "standard:function-literal")
    {
        upsert_ws_before(f, vs, " ".to_string(), edits);
    }
    let mut cur = line::leaf_at(f, ve);
    while let Some(l) = cur {
        if l == Leaf::Tok(cx.rbrace) {
            break;
        }
        let s = l.start(f);
        let inside_block = cx.block.0 < cx.block.1 && s >= cx.block.0 && s < cx.block.1;
        if let Leaf::Ws(ws_s, ws_e) = l {
            if !inside_block {
                if l.text(f).contains(&b'\n') && !supp.suppressed(ve, "standard:function-literal") {
                    edits.push(Edit { start: ws_s as usize, end: ws_e as usize, replacement: " ".to_string() });
                }
                break;
            }
        }
        cur = next_leaf(f, l);
    }
}
