//! `standard:enum-wrapping` (`EnumWrappingRule`): the entries of an enum class whose body spans
//! lines (or has an annotated entry, a member with a comment of its own, or a comment before the
//! first entry not on a line of its own) go one per line, with the `}` on a line of its own at the
//! class's indent; and a blank line separates the entries from the other declarations.
//!
//! The expected white space is ktlint's indent: the indent of the line a node starts on (the text
//! after the last line break of the nearest white space before it holding one), plus one level
//! (`indent_size` spaces, or a tab) where a child goes.

use super::util::*;
use crate::rules::prelude::*;
use crate::rules::psi::psi_start;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

/// `indent20`: a line break and the indent of the line the node starting at `start` is on.
pub fn indent20(f: &KtFile, start: u32) -> String {
    let mut cur = super::line_util::leaf_at(f, start).and_then(|l| prev_leaf(f, l));
    while let Some(l) = cur {
        if l.is_ws_with_newline(f) {
            let t = l.text(f);
            let i = t.iter().rposition(|&b| b == b'\n').unwrap_or(0);
            return format!("\n{}", String::from_utf8_lossy(&t[i + 1..]));
        }
        cur = prev_leaf(f, l);
    }
    "\n".to_string()
}

/// One level of indent: `indent_size` spaces, a tab, or nothing when `indent_size` is unset.
pub fn indent_unit(ec: &super::EcView) -> String {
    let size = ec.indent_size();
    if size <= 0 {
        return String::new();
    }
    if ec.get("indent_style").is_some_and(|v| v.eq_ignore_ascii_case("tab")) {
        "\t".to_string()
    } else {
        " ".repeat(size as usize)
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:enum-wrapping")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, class: u32, out: &mut Sink) {
        let tree = f.tree;
        if !crate::rules::psi::is_enum(f, class) {
            return;
        }
        let Some(body) = tree.child(class, K::ClassBody) else { return };
        let Some(lbrace) = first_tok(f, body) else { return };
        let ec = super::props(out);
        let unit = indent_unit(&ec);
        let body_start = f.tok(lbrace).start;
        let child_indent = indent20(f, body_start) + &unit;
        let class_indent = indent20(f, psi_start(f, class));
        let entries: Vec<u32> = tree.children(body).filter(|&c| tree.k(c) == K::EnumEntry).collect();
        // A comment before the first entry.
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
                        out.ktlint(body_start, "Expected a (single) newline before comment");
                        comment_before = true;
                    }
                    break;
                }
                cur = next_leaf(f, l);
            }
        }
        let (bs, be) = f.span(body);
        let multiline = text(f, bs, be).contains(&b'\n');
        let annotated = entries.iter().any(|&e| tree.child(e, K::ModifierList).is_some_and(|m| tree.children(m).any(|a| tree.k(a) == K::AnnotationEntry)));
        let commented = tree.children(body).any(|c| {
            let (s, e) = super::spacing2_util::psi_range(f, c);
            leaves::comments_in(f, s, e).any(|i| super::comment_util::comment_parent_bound(f, i) == c)
        });
        if comment_before || multiline || annotated || commented {
            for &e in &entries {
                let s = psi_start(f, e);
                let mut cur = super::line_util::leaf_at(f, s).and_then(|l| prev_leaf(f, l));
                while let Some(l) = cur {
                    if !(l.is_comment() || (l.is_ws() && !l.text(f).contains(&b'\n'))) {
                        break;
                    }
                    cur = prev_leaf(f, l);
                }
                if cur.is_some_and(|l| !l.is_ws_with_newline(f)) {
                    out.ktlint(s, "Enum entry should start on a separate line");
                }
            }
            if let Some(rbrace) = super::tree_util::last_own(f, body, T::RBrace) {
                if prev_leaf_of_tok(f, rbrace).is_none_or(|l| l.text(f) != class_indent.as_bytes()) {
                    out.ktlint(f.tok(rbrace).start, "Expected newline before '}'");
                }
            }
        }
        // A blank line between the entries and the other declarations.
        if let Some(&last) = entries.last() {
            let end = super::spacing2_util::psi_range(f, last).1;
            let mut cur = super::line_util::leaf_at(f, end);
            while let Some(l) = cur {
                if !l.is_comment() {
                    break;
                }
                cur = next_leaf(f, l);
            }
            if let Some(l) = cur {
                // The next code sibling of that element is not the `}`.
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
                        // A node: its next code sibling.
                        let after = match super::tree_util::child_of(f, body, t) {
                            super::tree_util::Elem::Node(c) => tree.tok_end[c as usize],
                            super::tree_util::Elem::Tok(t) => t + 1,
                        };
                        (after as usize) < f.lexed.toks.len() && is_rbrace(after)
                    }
                    _ => next_code.is_some_and(is_rbrace),
                };
                if !next_is_rbrace {
                    let expected = format!("\n{}{}", class_indent, unit);
                    let text = match l {
                        Leaf::Tok(t) => match super::tree_util::child_of(f, body, t) {
                            super::tree_util::Elem::Node(c) => {
                                let (s, e) = super::spacing2_util::psi_range(f, c);
                                text(f, s, e).to_vec()
                            }
                            super::tree_util::Elem::Tok(t) => f.tok_text(t).to_vec(),
                        },
                        _ => l.text(f).to_vec(),
                    };
                    if text != expected.as_bytes() {
                        out.ktlint(l.start(f) + 1, "Expected blank line between enum entries and other declaration(s)");
                    }
                }
            }
        }
    }
}
