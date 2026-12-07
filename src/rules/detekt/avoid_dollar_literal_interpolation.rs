//! detekt `AvoidDollarLiteralInterpolation` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/AvoidDollarLiteralInterpolation.kt
//! Default options: {}

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "AvoidDollarLiteralInterpolation",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn dollar_prefix_len(text: &[u8]) -> usize {
    text.iter().take_while(|&&b| b == b'$').count()
}

fn is_raw_string(text: &[u8]) -> bool {
    let prefix = dollar_prefix_len(text);
    text[prefix..].starts_with(b"\"\"\"")
}

fn evaluates_to_dollar(f: &KtFile, tpl: u32) -> bool {
    let mut kids = f.tree.children(tpl);
    let (Some(entry), None) = (kids.next(), kids.next()) else { return false };
    match f.tree.k(entry) {
        K::LiteralStringEntry => f.text(entry) == b"$",
        K::EscapeStringEntry => matches!(f.text(entry), b"\\$" | b"\\u0024"),
        _ => false,
    }
}

fn is_final_immutable_property(f: &KtFile, prop: u32) -> bool {
    if f.tree.k(prop) != K::Property {
        return false;
    }
    if f.own_token(prop, T::Val).is_none() || f.tree.child(prop, K::PropertyAccessor).is_some() || f.tree.child(prop, K::PropertyDelegate).is_some() {
        return false;
    }
    if f.has_modifier(prop, Soft::Abstract) || f.has_modifier(prop, Soft::Open) {
        return false;
    }
    // Check containing class if member property.
    if let Some(body) = f.tree.parent_of(prop).filter(|&p| f.tree.k(p) == K::ClassBody) {
        if let Some(owner) = f.tree.parent_of(body) {
            if f.tree.k(owner) == K::Class && is_interface(f, owner) {
                return false;
            }
            if f.has_modifier(prop, Soft::Override) && !f.has_modifier(prop, Soft::Final) {
                let owner_open = f.has_modifier(owner, Soft::Open) || f.has_modifier(owner, Soft::Abstract) || f.has_modifier(owner, Soft::Sealed);
                if owner_open {
                    return false;
                }
            }
        }
    }
    true
}

fn resolve_immutable_property(cx: &mut Sem, name_ref: u32) -> Option<u32> {
    let f = cx.f;
    let name = f.text(name_ref);
    let prop = match cx.resolve_value(name_ref, name) {
        Val::Local(Local::Var(n)) | Val::NodeMember(n) => Some(n),
        Val::Member(m) => cx.node_of_sig(&m.sig),
        Val::Top(sigs) if sigs.len() == 1 => cx.node_of_sig(&sigs[0]),
        _ => None,
    }?;
    is_final_immutable_property(f, prop).then_some(prop)
}

fn is_statically_known_dollar(cx: &mut Sem, expr: u32, visited: &mut Vec<u32>) -> bool {
    let f = cx.f;
    match f.tree.k(expr) {
        K::CharConst => f.text(expr) == b"'$'",
        K::StringTemplate => evaluates_to_dollar(f, expr),
        K::NameRef => {
            let Some(prop) = resolve_immutable_property(cx, expr) else { return false };
            if visited.contains(&prop) {
                return false;
            }
            let Some(init) = initializer(f, prop) else { return false };
            visited.push(prop);
            let res = is_statically_known_dollar(cx, init, visited);
            visited.pop();
            res
        }
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::StringTemplate]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let tpl_text = f.text(n);
        let multi = dollar_prefix_len(tpl_text) > 1;
        let raw = is_raw_string(tpl_text);
        let rec = if multi {
            "Express it directly using the existing multi-dollar interpolation prefix."
        } else if raw {
            "Use multi-dollar interpolation to express it directly."
        } else {
            "Escape it or use multi-dollar interpolation to express it directly."
        };
        for entry in f.tree.children(n) {
            if !matches!(f.tree.k(entry), K::ShortTemplateEntry | K::LongTemplateEntry) {
                continue;
            }
            let mut exprs = f.tree.children(entry);
            let (Some(expr), None) = (exprs.next(), exprs.next()) else { continue };
            let mut visited = Vec::new();
            if is_statically_known_dollar(cx, expr, &mut visited) {
                out.node(f, entry, format!("Interpolation `{}` inserts a literal dollar sign. {rec}", f.text_str(entry)));
            }
        }
    }
}
