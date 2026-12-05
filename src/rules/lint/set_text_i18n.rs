//! lint's `SetTextI18nDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SetTextI18nDetector.kt`.
//! Issues:
//! - SetTextI18n: TextView Internationalization (kotlin-semantic)
//!
//! A check of the second pass (`types`): `TextView.setText(CharSequence)` calls and Kotlin
//! `textView.text = ...` property assignments whose argument is a hardcoded string literal,
//! string concatenation / string template, or locale-unaware number-to-string conversion
//! (`Integer.toString(x)`, `x.toString()` on numeric types).

use super::types::{Callee, Typed};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::ty;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static SET_TEXT_I18N: RuleMeta = RuleMeta {
    id: "SetTextI18n",
    origin: Origin::Lint,
    set: "Internationalization",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SET_TEXT_I18N];

pub static UNPORTED: &[(&str, &str)] = &[];

const MSG_LITERAL: &str = "String literal in `setText` can not be translated. Use Android resources instead.";
const MSG_CONCAT: &str = "Do not concatenate text displayed with `setText`. Use resource string with placeholders.";
const MSG_NUMBER: &str = "Number formatting does not take into account locale settings. Consider using `String.format` instead.";

#[derive(Default)]
pub struct Check;

fn strip_parens(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        if let Some(inner) = f.tree.first_child(e) {
            e = inner;
        } else {
            break;
        }
    }
    e
}

fn is_text_view(cx: &mut Typed, fq: &str) -> bool {
    if fq == "android.widget.TextView" {
        return true;
    }
    cx.sem.lin(fq).items.iter().any(|t| ty::fq_of(t) == Some("android.widget.TextView"))
}

fn is_numeric_fq(fq: &str) -> bool {
    matches!(
        fq,
        "kotlin.Int"
            | "kotlin.Long"
            | "kotlin.Float"
            | "kotlin.Double"
            | "kotlin.Short"
            | "kotlin.Byte"
            | "java.lang.Integer"
            | "java.lang.Long"
            | "java.lang.Float"
            | "java.lang.Double"
            | "java.lang.Short"
            | "java.lang.Byte"
    )
}

fn is_meaningful_literal(s: &str) -> bool {
    s.chars().count() >= 2 && s.chars().any(|c| c.is_alphanumeric())
}

fn check_literal_entries(f: &KtFile, tmpl: u32, out: &mut Vec<(u32, &'static str)>) {
    for c in f.tree.children(tmpl) {
        if f.tree.k(c) == K::LiteralStringEntry && is_meaningful_literal(f.text_str(c)) {
            out.push((c, MSG_LITERAL));
        }
    }
}

fn check_concat_operand(cx: &mut Typed, e: u32, out: &mut Vec<(u32, &'static str)>) {
    let f = cx.f;
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::Binary if f.op_kind(e) == T::Plus => {
            if let Some(lhs) = f.tree.first_child(e) {
                check_concat_operand(cx, lhs, out);
            }
            if let Some(rhs) = f.tree.last_child(e) {
                if Some(rhs) != f.tree.first_child(e) {
                    check_concat_operand(cx, rhs, out);
                }
            }
        }
        K::StringTemplate => {
            check_literal_entries(f, e, out);
        }
        _ => {}
    }
}

fn is_number_to_string(cx: &mut Typed, e: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    if tree.k(e) != K::DotQualified {
        return false;
    }
    let Some(recv) = tree.first_child(e) else { return false };
    let Some(sel) = tree.last_child(e) else { return false };
    if sel == recv || tree.k(sel) != K::Call {
        return false;
    }
    let Some(callee) = tree.first_child(sel).filter(|&c| tree.k(c) == K::NameRef) else {
        return false;
    };
    if f.text(callee) != b"toString" {
        return false;
    }
    // `Integer.toString(x)` / `Long.toString(x)` etc.
    let recv_text = f.text_str(recv).trim();
    if matches!(
        recv_text,
        "Integer"
            | "java.lang.Integer"
            | "Long"
            | "java.lang.Long"
            | "Float"
            | "java.lang.Float"
            | "Double"
            | "java.lang.Double"
            | "Short"
            | "java.lang.Short"
            | "Byte"
            | "java.lang.Byte"
    ) && psi::value_args(f, sel).next().is_some()
    {
        return true;
    }
    // `x.toString()` with 0 args on a numeric receiver.
    if psi::value_args(f, sel).next().is_none() {
        let rty = cx.sem.type_of(recv);
        if ty::fq_of(&rty).is_some_and(is_numeric_fq) {
            return true;
        }
    }
    false
}

fn check_text_expr(cx: &mut Typed, expr: u32, out: &mut Vec<(u32, &'static str)>) {
    let f = cx.f;
    let e = strip_parens(f, expr);
    match f.tree.k(e) {
        K::Binary if f.op_kind(e) == T::Plus => {
            out.push((e, MSG_CONCAT));
            check_concat_operand(cx, e, out);
        }
        K::StringTemplate => {
            let mut has_template = false;
            let mut entries = 0u32;
            for c in f.tree.children(e) {
                match f.tree.k(c) {
                    K::ShortTemplateEntry | K::LongTemplateEntry => {
                        has_template = true;
                        entries += 1;
                    }
                    K::LiteralStringEntry | K::EscapeStringEntry => {
                        entries += 1;
                    }
                    _ => {}
                }
            }
            if has_template {
                if entries >= 2 {
                    out.push((e, MSG_CONCAT));
                    check_literal_entries(f, e, out);
                }
            } else {
                check_literal_entries(f, e, out);
            }
        }
        K::DotQualified => {
            if is_number_to_string(cx, e) {
                out.push((e, MSG_NUMBER));
            }
        }
        _ => {}
    }
}

fn is_text_view_set_text(cx: &mut Typed, callee: &Callee) -> Option<bool> {
    let sig = &callee.sig;
    if sig.kind != SigKind::Fun || !sig.member || &*sig.name != "setText" {
        return Some(false);
    }
    if !is_text_view(cx, &sig.owner) {
        return Some(false);
    }
    // Only flag CharSequence overloads, not `setText(@StringRes int resid)`.
    let first = sig.params.first()?;
    let is_char_seq = matches!(
        ty::fq_of(&first.ty),
        Some("java.lang.CharSequence" | "kotlin.CharSequence" | "kotlin.String" | "java.lang.String")
    );
    Some(is_char_seq)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Binary]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let target_expr = match tree.k(node) {
            K::Call => {
                let Some(callee_node) = tree.first_child(node).filter(|&c| tree.k(c) == K::NameRef) else {
                    return;
                };
                if f.text(callee_node) != b"setText" {
                    return;
                }
                let Some(first_arg) = psi::value_args(f, node).next() else { return };
                let Some(arg_expr) = psi::arg_expression(f, first_arg) else { return };
                if cx.for_all_callees(node, is_text_view_set_text) != Some(true) {
                    return;
                }
                arg_expr
            }
            K::Binary => {
                if f.op_kind(node) != T::Eq {
                    return;
                }
                let Some(lhs) = tree.first_child(node) else { return };
                let Some(rhs) = tree.last_child(node) else { return };
                if rhs == lhs || !matches!(tree.k(lhs), K::DotQualified | K::SafeQualified) {
                    return;
                }
                let Some(recv) = tree.first_child(lhs) else { return };
                let Some(sel) = tree.last_child(lhs) else { return };
                if sel == recv || tree.k(sel) != K::NameRef || f.text(sel) != b"text" {
                    return;
                }
                let recv_ty = cx.sem.type_of(recv);
                let Some(fq) = ty::fq_of(&recv_ty) else { return };
                if !is_text_view(cx, fq) {
                    return;
                }
                rhs
            }
            _ => return,
        };

        let mut findings = Vec::new();
        check_text_expr(cx, target_expr, &mut findings);
        for (at, msg) in findings {
            out.report(&SET_TEXT_I18N, at, f.span(at).0, msg);
        }
    }
}
