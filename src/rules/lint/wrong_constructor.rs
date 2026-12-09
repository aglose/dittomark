//! lint's `WrongConstructorDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongConstructorDetector.kt`.
//! Issues:
//! - NotConstructor: Not a Constructor (kotlin-syntactic)
//!
//! Ported for Kotlin (greenlight does not parse Java). lint visits every `UMethod` whose UAST parent
//! is a class (not an object, not the file facade of top-level functions) and reports one whose
//! name starts with an upper-case letter and equals the class's name. The method's name is its
//! JVM name, as the light class gives it:
//! - a function's own name, or the one `@JvmName("…")` gives; an `internal` function without
//!   `@PublishedApi` is mangled (`Foo$module`) and never matches;
//! - a property accessor (of a member property or a `val`/`var` constructor parameter) is named
//!   `getX` / `isX` / `setX` unless `@get:JvmName` / `@set:JvmName` (or `@JvmName` on the accessor)
//!   names it, so only those can match.
//!
//! The class is a class, interface or enum entry (named objects and companions are
//! `KtObjectDeclaration`s and skipped; anonymous objects have no name). lint reports at the
//! method's whole range: a function or property from its doc comment (plain comments as the
//! Kotlin parser binds them), an explicit accessor from its own start, a constructor parameter
//! from its start.

use crate::rules::lint::hardware_id::const_string;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NOT_CONSTRUCTOR: RuleMeta = RuleMeta {
    id: "NotConstructor",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOT_CONSTRUCTOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::Property, K::ValueParameter]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Fun => {
                let Some(class) = owning_class(f, n) else { return };
                match jvm_name(f, n, None) {
                    Some(name) => check(f, class, n, psi_start(f, n), name.as_bytes(), out),
                    None => {
                        // `internal` names are mangled with the module name.
                        if f.has_modifier(n, Soft::Internal) && !f.has_annotation(n, &[b"PublishedApi"]) {
                            return;
                        }
                        if let Some(name) = f.name(n) {
                            check(f, class, n, psi_start(f, n), name, out);
                        }
                    }
                }
            }
            K::Property => {
                if f.tree.child(n, K::ModifierList).is_none() && f.tree.child(n, K::PropertyAccessor).is_none() {
                    return;
                }
                let Some(class) = owning_class(f, n) else { return };
                for target in [b"get".as_slice(), b"set"] {
                    let acc = accessor(f, n, target);
                    let name = acc.and_then(|a| jvm_name(f, a, None)).or_else(|| jvm_name(f, n, Some(target)));
                    if let Some(name) = name {
                        let at = match acc {
                            Some(a) => psi_start(f, a),
                            None => psi_start(f, n),
                        };
                        check(f, class, n, at, name.as_bytes(), out);
                    }
                }
            }
            K::ValueParameter => {
                if f.tree.child(n, K::ModifierList).is_none() || (f.own_token(n, T::Val).is_none() && f.own_token(n, T::Var).is_none()) {
                    return;
                }
                let Some(ctor) = f.tree.parent_of(n).and_then(|l| f.tree.parent_of(l)).filter(|&c| f.tree.k(c) == K::PrimaryConstructor) else { return };
                let Some(class) = f.tree.parent_of(ctor).filter(|&c| f.tree.k(c) == K::Class) else { return };
                for target in [b"get".as_slice(), b"set"] {
                    if let Some(name) = jvm_name(f, n, Some(target)) {
                        check(f, class, n, f.span(n).0, name.as_bytes(), out);
                    }
                }
            }
            _ => {}
        }
    }
}

fn check(f: &KtFile, class: u32, n: u32, at: u32, name: &[u8], out: &mut Sink) {
    // `methodName[0].isUpperCase()`: a UTF-16 unit, so a character outside the BMP never is.
    let Some(first) = std::str::from_utf8(name).ok().and_then(|s| s.chars().next()) else { return };
    if (first as u32) > 0xFFFF || !java::is_upper_case(first) {
        return;
    }
    if f.name(class) == Some(name) {
        out.report(&NOT_CONSTRUCTOR, n, at, format!("Method {} looks like a constructor but is a normal method", String::from_utf8_lossy(name)));
    }
}

/// The class whose member `decl` is (`node.uastParent as? UClass`, not an object): a class,
/// interface or enum entry.
fn owning_class(f: &KtFile, decl: u32) -> Option<u32> {
    let body = f.tree.parent_of(decl).filter(|&b| f.tree.k(b) == K::ClassBody)?;
    f.tree.parent_of(body).filter(|&c| matches!(f.tree.k(c), K::Class | K::EnumEntry))
}

/// The property's explicit `get` / `set` accessor.
fn accessor(f: &KtFile, prop: u32, which: &[u8]) -> Option<u32> {
    f.tree.children(prop).find(|&c| {
        if f.tree.k(c) != K::PropertyAccessor {
            return false;
        }
        let t = match f.tree.child(c, K::ModifierList) {
            Some(m) => f.tree.tok_end[m as usize],
            None => f.tree.tok_start[c as usize],
        };
        t < f.tree.tok_end[c as usize] && f.tok_text(t) == which
    })
}

/// The name `@JvmName` gives the declaration (with use-site target `target`, as in
/// `@get:JvmName`), if it has one whose argument is a constant string.
pub(super) fn jvm_name(f: &KtFile, decl: u32, target: Option<&[u8]>) -> Option<String> {
    let list = f.tree.child(decl, K::ModifierList)?;
    for entry in f.tree.children(list) {
        if f.tree.k(entry) != K::AnnotationEntry || f.annotation_name(entry) != b"JvmName" {
            continue;
        }
        if use_site(f, entry) != target {
            continue;
        }
        let arg = value_args(f, entry).next().and_then(|a| arg_expression(f, a))?;
        return const_string(f, arg);
    }
    None
}

/// The use-site target of an annotation entry (`get` in `@get:JvmName`).
fn use_site<'a>(f: &KtFile<'a>, entry: u32) -> Option<&'a [u8]> {
    let t = f.tree.tok_start[entry as usize];
    let ty = f.tree.child(entry, K::TypeReference)?;
    let ty_tok = f.tree.tok_start[ty as usize];
    // `@` `target` `:` `Type`.
    (ty_tok == t + 3 && f.tok(t + 2).kind == T::Colon).then(|| f.tok_text(t + 1))
}
