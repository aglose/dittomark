//! lint's `ItemDecoratorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ItemDecoratorDetector.java`.
//! Issues:
//! - DuplicateDivider: Unnecessary Divider Copy (kotlin-syntactic)
//!
//! Ported for Kotlin (greenlight does not parse Java). lint visits the classes that extend
//! `android.support.v7.widget.RecyclerView.ItemDecoration` and reports, at the name, one named
//! `DividerItemDecoration` whose light class declares fields `HORIZONTAL_LIST` and
//! `VERTICAL_LIST` (`findFieldByName(…, false)`), unless it is
//! `android.support.v7.widget.DividerItemDecoration` itself.
//!
//! A Kotlin class has a field for a `val`/`var` constructor parameter and for a property with a
//! backing field (an initializer, `lateinit`, a default accessor, or `field` used in an
//! accessor; not abstract, delegated or an extension), its companion object's included (they are
//! static fields of the class). A named object's properties are its own fields.
//!
//! The supertype is decided as the source says it: written as that class (by import, `*` import
//! or in full; `RecyclerView.ItemDecoration` with `RecyclerView` imported), or through classes
//! declared in this file. Not decided (lint reports, greenlight does not): a superclass chain through
//! a class declared in another file.

use crate::rules::lint::web_view_client::extends_any;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DUPLICATE_DIVIDER: RuleMeta = RuleMeta {
    id: "DuplicateDivider",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DUPLICATE_DIVIDER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const ITEM_DECORATION: &str = "android.support.v7.widget.RecyclerView.ItemDecoration";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.name(n) != Some(b"DividerItemDecoration") {
            return;
        }
        if !has_field(f, n, b"HORIZONTAL_LIST") || !has_field(f, n, b"VERTICAL_LIST") {
            return;
        }
        if !extends_any(f, n, &[ITEM_DECORATION]) {
            return;
        }
        // The support library's own class.
        if is_top_level(f, n) && package_name(f) == b"android.support.v7.widget" {
            return;
        }
        let Some(name) = f.name_node(n) else { return };
        out.report(&DUPLICATE_DIVIDER, n, f.span(name).0, "Replace with `android.support.v7.widget.DividerItemDecoration`?");
    }
}

/// `findFieldByName(name, false)` on the light class of a class or object.
fn has_field(f: &KtFile, class: u32, name: &[u8]) -> bool {
    if f.tree.k(class) == K::Class {
        let ctor_params = f.tree.child(class, K::PrimaryConstructor).and_then(|c| f.tree.child(c, K::ValueParameterList));
        if let Some(list) = ctor_params {
            let field = f.tree.children(list).any(|p| {
                f.tree.k(p) == K::ValueParameter && f.name(p) == Some(name) && (f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some())
            });
            if field {
                return true;
            }
        }
    }
    // A companion's property fields are the outer class's.
    if f.tree.k(class) == K::ObjectDeclaration && f.has_modifier(class, Soft::Companion) {
        return false;
    }
    let Some(body) = f.tree.child(class, K::ClassBody) else { return false };
    for m in f.tree.children(body) {
        match f.tree.k(m) {
            K::Property if f.name(m) == Some(name) && has_backing_field(f, m) => return true,
            // The companion's properties are static fields of the class.
            K::ObjectDeclaration if f.tree.k(class) == K::Class && f.has_modifier(m, Soft::Companion) => {
                if let Some(cb) = f.tree.child(m, K::ClassBody) {
                    if f.tree.children(cb).any(|p| f.tree.k(p) == K::Property && f.name(p) == Some(name) && has_backing_field(f, p)) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

/// Whether a member property has a backing field.
fn has_backing_field(f: &KtFile, prop: u32) -> bool {
    if f.has_modifier(prop, Soft::Abstract) || f.has_modifier(prop, Soft::Expect) || f.has_modifier(prop, Soft::External) {
        return false;
    }
    if f.tree.child(prop, K::PropertyDelegate).is_some() {
        return false;
    }
    // An extension property: a receiver type before the name.
    let Some(name) = f.name_node(prop) else { return false };
    if f.tree.children(prop).take_while(|&c| c != name).any(|c| f.tree.k(c) == K::TypeReference) {
        return false;
    }
    if initializer(f, prop).is_some() || f.has_modifier(prop, Soft::Lateinit) {
        return true;
    }
    let is_var = f.own_token(prop, T::Var).is_some();
    let accessors: Vec<u32> = f.tree.children(prop).filter(|&c| f.tree.k(c) == K::PropertyAccessor).collect();
    let custom = |which: &[u8]| {
        accessors.iter().copied().find(|&a| accessor_keyword(f, a) == which).filter(|&a| body_block(f, a).is_some() || body_expression(f, a).is_some())
    };
    let getter = custom(b"get");
    let setter = if is_var { custom(b"set") } else { None };
    if getter.is_none() || (is_var && setter.is_none()) {
        return true;
    }
    accessors.iter().any(|&a| f.tree.descendants(a).any(|d| f.tree.k(d) == K::NameRef && f.text(d) == b"field"))
}

/// `get` or `set`: an accessor's keyword, after its modifiers.
fn accessor_keyword<'a>(f: &KtFile<'a>, acc: u32) -> &'a [u8] {
    let t = match f.tree.child(acc, K::ModifierList) {
        Some(m) => f.tree.tok_end[m as usize],
        None => f.tree.tok_start[acc as usize],
    };
    if t < f.tree.tok_end[acc as usize] {
        f.tok_text(t)
    } else {
        b""
    }
}
