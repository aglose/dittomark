//! `standard:string-template-indent` (`StringTemplateIndentRule`, `ktlint_official` only, and
//! only when `indent` runs): a raw string over several lines followed directly by
//! `.trimIndent()` starts on a line of its own (unless after `return` or a function's `=` right
//! after its `)`), ends its line after `.trimIndent()`, has its opening and closing quotes on lines
//! of their own, and indents its lines one level past the line it starts on, with the indent
//! style's character only.
//!
//! Not matched: with `indent_size = unset`, ktlint fails on such a string ("Internal Error") and
//! reports nothing else in the file; greenlight reports this rule's nothing and the other rules'
//! findings as usual.

use super::util::*;
use crate::rules::prelude::*;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn is_blank(s: &str) -> bool {
    s.chars().all(kt_whitespace)
}

fn indent_length(s: &str) -> usize {
    s.chars().position(|c| !kt_whitespace(c)).unwrap_or(s.chars().count())
}

/// `splitIndentAt`: the leading white space up to `index` characters, and the rest.
fn split_indent_at(s: &str, index: usize) -> (String, String) {
    let first_non_ws = indent_length(s);
    let at = first_non_ws.min(index);
    let indent: String = s.chars().take(at).collect();
    let rest: String = s.chars().skip(at).collect();
    (indent, rest)
}

fn utf16(s: &str) -> u32 {
    s.encode_utf16().count() as u32
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:string-template-indent")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        let ec = super::props(out);
        let indent_size = ec.indent_size();
        if indent_size <= 0 {
            return;
        }
        let tab = ec.get("indent_style").is_some_and(|v| v.eq_ignore_ascii_case("tab"));
        let next_indent = if tab { "\t".to_string() } else { " ".repeat(indent_size as usize) };
        let (wrong_char, wrong_desc) = if tab { (' ', "space") } else { ('\t', "tab") };
        // A literal entry that is a line break alone.
        if !tree.children(n).any(|c| tree.k(c) == K::LiteralStringEntry && f.text(c) == b"\n") {
            return;
        }
        let Some(first) = first_tok(f, n) else { return };
        let Some(close) = last_tok(f, n) else { return };
        if f.tok(close).kind != T::CloseQuote {
            return;
        }
        // Followed (past the `.`) by `trimIndent()`.
        let Some(p) = tree.parent_of(n) else { return };
        if tree.k(p) != K::DotQualified || tree.first_child(p) != Some(n) {
            return;
        }
        let dot = close + 1;
        if f.tok(dot).kind != T::Dot || f.tok(close).end != f.tok(dot).start {
            return;
        }
        let Some(sel) = tree.children(p).find(|&c| tree.tok_start[c as usize] > dot) else { return };
        if tree.tok_start[sel as usize] != dot + 1 || f.tok(dot).end != f.tok(dot + 1).start || tree.k(sel) != K::Call || f.text(sel) != b"trimIndent()" {
            return;
        }
        let start = f.tok(first).start;
        // Expected newline before.
        let prev = prev_leaf_of_tok(f, first);
        let after_return = first > 0 && f.tok(first - 1).kind == T::Return;
        let fun_body_on_same_line = first > 1
            && f.tok(first - 1).kind == T::Eq
            && owner_kind(f, first - 1) == K::Fun
            && f.tok(first - 2).kind == T::RPar
            && prev_leaf_of_tok(f, first - 2).is_some_and(|l| l.is_ws_with_newline(f));
        if !prev.is_some_and(|l| l.is_ws_with_newline(f)) && !after_return && !fun_body_on_same_line {
            out.ktlint(start, "Expected newline before multiline string template");
        }
        // Expected newline after: the leaf after the `trimIndent()` call.
        let last_of_parent = tree.tok_end[p as usize] - 1;
        if let Some(l) = next_leaf_of_tok(f, last_of_parent) {
            let skip = l.is_ws_with_newline(f)
                || matches!(l, Leaf::Tok(t) if f.tok(t).kind == T::Comma)
                || leaf_parent(f, l).is_some_and(|q| tree.k(q) == K::DotQualified)
                || (leaf_parent(f, l).is_some_and(|q| tree.k(q) == K::Binary) && next_leaf(f, l).is_some_and(|x| matches!(x, Leaf::Tok(t) if owner_kind(f, t) == K::OperationRef)));
            if !skip {
                out.ktlint(l.start(f), "Expected newline after multiline string template");
            }
        }
        let full = String::from_utf8_lossy(text(f, start, f.tok(close).end)).into_owned();
        // Mixed indentation characters.
        let non_blank: Vec<&str> = full
            .split('\n')
            .map(|l| l.strip_prefix("\"\"\"").unwrap_or(l))
            .map(|l| l.strip_suffix("\"\"\"").unwrap_or(l))
            .filter(|l| !is_blank(l))
            .collect();
        let prefix = non_blank.iter().map(|l| indent_length(l)).min().unwrap_or(0);
        let mut chars: Vec<char> = non_blank.iter().flat_map(|l| split_indent_at(l, prefix).0.chars().collect::<Vec<_>>()).collect();
        chars.sort();
        chars.dedup();
        if chars.len() > 1 {
            out.ktlint(start, "Indentation of multiline raw string literal should not contain both tab(s) and space(s)");
            return;
        }
        // The indent: of the line the string starts on, plus one level unless it starts it.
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
        let new_indent = if ws_line.is_some() && ws_line == prev { base.unwrap_or_default() } else { base.unwrap_or_default() + &next_indent };
        // `indentStringTemplate`.
        let prefix_len = full
            .split('\n')
            .filter(|l| !l.starts_with("\"\"\""))
            .map(|l| l.strip_suffix("\"\"\"").unwrap_or(l))
            .filter(|l| !is_blank(l))
            .map(indent_length)
            .min()
            .unwrap_or(0);
        if let Some(l) = next_leaf_of_tok(f, first) {
            let t = String::from_utf8_lossy(l.text(f));
            if !is_blank(&t) {
                out.ktlint(l.end(f), "Missing newline after the opening quotes of the raw string literal");
            }
        }
        // The entries and the closing quote, each starting a line.
        let mut elems: Vec<(u32, u32)> = tree.children(n).map(|c| (tree.tok_start[c as usize], tree.tok_end[c as usize])).collect();
        elems.push((close, close + 1));
        for (i, &(s, e)) in elems.iter().enumerate() {
            if e <= s {
                continue;
            }
            let es = f.tok(s).start;
            let ee = f.tok(e - 1).end;
            let et = String::from_utf8_lossy(text(f, es, ee)).into_owned();
            if et == "\n" {
                continue;
            }
            if s == 0 || f.tok_text(s - 1) != b"\n" {
                continue;
            }
            let before_closing = is_blank(&et) && elems.get(i + 1).is_some_and(|&(ns, _)| ns == close);
            let (cur_indent, _content) = if before_closing { (et.clone(), String::new()) } else { split_indent_at(&et, prefix_len) };
            let expected = if !before_closing && prefix_len == 0 { String::new() } else { new_indent.clone() };
            if let Some(i) = cur_indent.find(wrong_char) {
                out.ktlint(es + utf16(&cur_indent[..i]), format!("Unexpected '{wrong_desc}' character(s) in margin of multiline string"));
            } else if cur_indent != expected {
                out.ktlint(es + utf16(&cur_indent), "Unexpected indent of raw string literal");
            }
        }
        if let Some(l) = prev_leaf_of_tok(f, close) {
            let t = String::from_utf8_lossy(l.text(f));
            if !is_blank(&t) {
                out.ktlint(l.end(f), "Missing newline before the closing quotes of the raw string literal");
            }
        }
    }
}

/// The node a leaf is a child of (white space and comments: the node around them).
fn leaf_parent(f: &KtFile, l: Leaf) -> Option<u32> {
    match l {
        Leaf::Tok(t) => {
            let o = owner(f, t);
            // A name is its declaration's leaf.
            Some(if f.tree.k(o) == K::Name { f.tree.parent_of(o).unwrap_or(o) } else { o })
        }
        Leaf::Comment(c) => Some(super::comment_util::comment_parent_bound(f, c)),
        Leaf::Ws(s, e) => {
            // The deepest node holding the tokens on both sides.
            let t = f.lexed.toks.partition_point(|x| x.start < e) as u32;
            if t == 0 || t >= tok_count(f) || s == 0 {
                return Some(0);
            }
            let prev_tok = f.lexed.toks.partition_point(|x| x.end <= s) as u32;
            let _ = prev_tok;
            Some(super::tree_util::common_parent(f, t - 1, t))
        }
    }
}
