//! `standard:backing-property-naming` (`BackingPropertyNamingRule`): a property named `_name` is a
//! backing property: lower camel case after the underscore, private (or in a private companion
//! object), and next to a property `name` or a function `getName()` in the same class body (or
//! that of the class around its companion object), which must be public unless the code style is
//! `android_studio`.

use super::naming_util::*;
use super::CodeStyle;
use crate::rules::prelude::*;
use std::sync::OnceLock;

pub struct Rule;

impl Rule {
    pub fn new() -> Rule {
        Rule
    }
}

fn valid() -> &'static Regex {
    static R: OnceLock<Regex> = OnceLock::new();
    R.get_or_init(|| ktlint_regex("_[a-z][a-zA-Z0-9]*"))
}

/// The nearest class body around a node (`findParentByType(CLASS_BODY)`).
fn class_body_around(f: &KtFile, n: u32) -> Option<u32> {
    f.tree.ancestor(n, &[K::ClassBody])
}

/// `findCompanionObject`: the object declaration whose body this is, if it is a companion.
fn companion_of(f: &KtFile, body: u32) -> Option<u32> {
    let o = f.tree.parent_of(body)?;
    (f.tree.k(o) == K::ObjectDeclaration && f.has_modifier(o, Soft::Companion)).then_some(o)
}

fn property_named(f: &KtFile, body: u32, name: &str) -> Option<u32> {
    let tree = f.tree;
    tree.children(body).filter(|&c| tree.k(c) == K::Property).find(|&c| identifier(f, c).is_some_and(|(_, t)| t == name))
}

fn getter_named(f: &KtFile, body: u32, name: &str) -> Option<u32> {
    let tree = f.tree;
    tree.children(body)
        .filter(|&c| tree.k(c) == K::Fun)
        .filter(|&c| tree.child(c, K::ValueParameterList).is_some_and(|p| tree.children(p).all(|x| tree.k(x) != K::ValueParameter)))
        .find(|&c| identifier(f, c).is_some_and(|(_, t)| t == name))
}

/// Look in the class body around the property, then in the one around its companion object.
fn correlated(f: &KtFile, p: u32, find: impl Fn(u32) -> Option<u32>) -> Option<u32> {
    let body = class_body_around(f, p)?;
    if let Some(x) = find(body) {
        return Some(x);
    }
    let outer = class_body_around(f, companion_of(f, body)?)?;
    find(outer)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        crate::ktlint_meta!("standard:backing-property-naming")
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some((off, name)) = identifier(f, n) else { return };
        if !name.starts_with('_') || name.encode_utf16().count() == 1 || f.has_modifier(n, Soft::Override) {
            return;
        }
        if !valid().matches(name) {
            out.ktlint(off, "Backing property should start with underscore followed by lower camel case");
        }
        let tree = f.tree;
        let in_private_companion = tree
            .parent_of(n)
            .filter(|&b| tree.k(b) == K::ClassBody)
            .and_then(|b| companion_of(f, b))
            .is_some_and(|o| f.has_modifier(o, Soft::Private));
        if !f.has_modifier(n, Soft::Private) && !in_private_companion {
            out.ktlint(off, "Backing property not allowed when 'private' modifier is missing");
        }
        let plain = &name[1..];
        let found = correlated(f, n, |b| property_named(f, b, plain)).or_else(|| {
            let mut getter = String::from("get");
            let mut cs = plain.chars();
            if let Some(c) = cs.next() {
                getter.extend(c.to_uppercase());
                getter.push_str(cs.as_str());
            }
            correlated(f, n, |b| getter_named(f, b, &getter))
        });
        match found {
            None => out.ktlint(off, "Backing property is only allowed when a matching property or function exists"),
            Some(x) => {
                let public = !f.has_modifier(x, Soft::Private) && !f.has_modifier(x, Soft::Protected) && !f.has_modifier(x, Soft::Internal);
                if super::props(out).code_style() != CodeStyle::AndroidStudio && !public {
                    out.ktlint(off, "Backing property is only allowed when the matching property or function is public");
                }
            }
        }
    }
}
