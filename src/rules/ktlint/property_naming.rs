//! `standard:property-naming` (`PropertyNamingRule`): a `const` property in screaming snake case
//! (or Pascal case, `ktlint_property_naming_constant_naming = pascal_case`), any other property in
//! lower camel case, except those that may hold constants (a top-level `val`, a `val` of an
//! object), those with a custom getter, and backing properties (`_name`).

use super::naming_util::*;
use crate::rules::prelude::*;
use std::sync::OnceLock;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn regexes() -> &'static [Regex; 3] {
    static R: OnceLock<[Regex; 3]> = OnceLock::new();
    R.get_or_init(|| [ktlint_regex("[a-z][a-zA-Z0-9]*"), ktlint_regex("[A-Z][_A-Z0-9]*"), ktlint_regex("[A-Z][a-zA-Z0-9]*")])
}

/// The property's own `val` keyword.
fn is_val(f: &KtFile, p: u32) -> bool {
    f.own_token(p, T::Val).is_some()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:property-naming")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some((off, name)) = identifier(f, n) else { return };
        if is_keyword_between_backticks(name) {
            return;
        }
        let tree = f.tree;
        if f.has_modifier(n, Soft::Const) {
            if name == "serialVersionUID" {
                return;
            }
            let pascal = super::props(out)
                .get("ktlint_property_naming_constant_naming")
                .is_some_and(|v| v.eq_ignore_ascii_case("pascal_case"));
            let (re, style) = if pascal { (&regexes()[2], "pascal case") } else { (&regexes()[1], "screaming snake case") };
            if !re.matches(name) {
                out.ktlint(off, format!("Property name should use the {style} notation when the value can not be changed"));
            }
            return;
        }
        // A custom getter: the first accessor is a getter.
        if let Some(acc) = tree.child(n, K::PropertyAccessor) {
            if f.own_token(acc, T::Ident).is_some_and(|t| f.tok(t).soft() == Soft::Get) {
                return;
            }
        }
        let parent = tree.parent_of(n);
        if parent.is_some_and(|p| tree.k(p) == K::File) && is_val(f, n) {
            return;
        }
        if let Some(p) = parent {
            if tree.k(p) == K::ClassBody
                && tree.parent_of(p).is_some_and(|g| tree.k(g) == K::ObjectDeclaration)
                && is_val(f, n)
                && !f.has_modifier(n, Soft::Override)
            {
                return;
            }
        }
        if !regexes()[0].matches(name) && !name.starts_with('_') {
            out.ktlint(off, "Property name should start with a lowercase letter and use camel case");
        }
    }
}
