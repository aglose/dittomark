//! detekt `SerialVersionUIDInSerializableClass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/SerialVersionUIDInSerializableClass.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SerialVersionUIDInSerializableClass",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const WRONG_SIGNATURE: &str =
    "The property `serialVersionUID` signature is not correct. `serialVersionUID` should be `private` and `constant` and its type should be `Long`";

/// `superTypeListEntries.any { it.text == "Serializable" }`: the supertype written exactly so,
/// neither qualified nor called.
fn implements_serializable(f: &KtFile, class: u32) -> bool {
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|entry| f.text(entry) == b"Serializable")
}

/// detekt's `hasLongAssignment`: the initializer is a constant or a prefix expression whose text
/// is a `Long` literal as Kotlin's `String.toLongOrNull` reads it once the `L` is cut off. That
/// accepts a sign and decimal digits only, so `1_000L` and `0x1L` are not "long assignments".
fn has_long_assignment(f: &KtFile, prop: u32) -> bool {
    let tree = f.tree;
    let mut found = None;
    for c in tree.children(prop) {
        if matches!(tree.k(c), K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null | K::Prefix) {
            if found.is_some() {
                return false;
            }
            found = Some(c);
        }
    }
    let Some(text) = found.map(|c| f.text_str(c)) else { return false };
    match text.strip_suffix('L') {
        // Rust's and Kotlin's parsers agree: an optional `+` or `-`, digits, no overflow.
        Some(number) => number.parse::<i64>().is_ok(),
        None => false,
    }
}

impl Rule {
    /// detekt's `searchSerialVersionUIDFinding`: check the `serialVersionUID` of `object` (a
    /// companion or a serializable object); `owner` is what is reported when there is none.
    fn check(&self, f: &KtFile, object: u32, owner: u32, out: &mut Sink) {
        let tree = f.tree;
        let property = members(f, object).find(|&m| tree.k(m) == K::Property && f.name(m) == Some(b"serialVersionUID"));
        let Some(property) = property else {
            return self.missing(f, owner, out);
        };
        let private = f.has_modifier(object, Soft::Private) || f.has_modifier(property, Soft::Private);
        let long = declared_type(f, property).map_or(false, |t| f.text(t) == b"Long") || has_long_assignment(f, property);
        if !(f.has_modifier(property, Soft::Const) && long && private) {
            out.name(f, property, WRONG_SIGNATURE);
        }
    }

    fn missing(&self, f: &KtFile, owner: u32, out: &mut Sink) {
        let what = if f.tree.k(owner) == K::Class { "class" } else { "object" };
        // `nameAsSafeName`: an object literal is `<no name provided>` (and reported at `object`).
        let name = f.name(owner).map_or("<no name provided>".into(), String::from_utf8_lossy);
        out.name(f, owner, format!("The {what} {name} implements the `Serializable` interface and should thus define a `serialVersionUID`."));
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        // An enum entry is a `KtClass` too, but it has no supertype list of its own.
        &[K::Class, K::ObjectDeclaration]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !implements_serializable(f, n) {
            return;
        }
        if f.tree.k(n) == K::Class {
            if is_interface(f, n) {
                return;
            }
            // `companionObject()` is `companionObjects.singleOrNull { … }`: with two companions in
            // the body (a compile error, but it parses) detekt sees none and reports the class.
            let mut companions = members(f, n).filter(|&m| f.tree.k(m) == K::ObjectDeclaration && is_companion(f, m));
            let companion = companions.next().filter(|_| companions.next().is_none());
            match companion {
                Some(companion) => self.check(f, companion, n, out),
                None => self.missing(f, n, out),
            }
        } else if !is_companion(f, n) {
            self.check(f, n, n, out);
        }
    }
}
