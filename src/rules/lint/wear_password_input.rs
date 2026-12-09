//! lint's `WearPasswordInputDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WearPasswordInputDetector.kt`.
//! Issues:
//! - WearPasswordInput: Wear: Using password input (xml-cross)
//!
//! In a Wear project (`super::wear_back_navigation::Wear`): an `inputType` attribute (any
//! namespace, `tools:` included, as lint's visitor matches attributes by local name) of an
//! `<EditText>` in a layout whose value contains a password input type, and, in Kotlin, a reference
//! to one of `android.text.InputType`'s password variations.
//!
//! lint resolves the reference (`visitReference`, `isMemberInClass(field, "android.text.InputType")`);
//! greenlight goes by the file's imports: `InputType.X` / `EditorInfo.X` (EditorInfo implements
//! InputType, and a reference through it resolves to InputType's field) with the class
//! imported or written out in full, or `X` alone, imported from either class by name or by `*`,
//! where nothing in the project declares a name `X` that could shadow the import. Java sources are
//! not parsed.
//!
//! Known gap: lint visits a reference twice, and so reports it twice, when it is (in) the value
//! assigned with `=` to a Java property through its synthetic setter (`editText.inputType =
//! InputType.TYPE_TEXT_VARIATION_PASSWORD`); whether a property is one takes resolving it, and
//! greenlight reports it once.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WEAR_PASSWORD_INPUT: RuleMeta = RuleMeta {
    id: "WearPasswordInput",
    origin: Origin::Lint,
    set: "Usability",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WEAR_PASSWORD_INPUT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest, XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-feature"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        note_watch(f, e, out, WATCH);
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["inputType"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.kind != XmlKind::Layout || f.name(e) != b"EditText" {
            return;
        }
        // `attribute.value.findAnyOf(VALUE_PASSWORD_INPUT_TYPES) != null`: anywhere in the value.
        let v = f.value(a);
        if PASSWORD_VALUES.iter().any(|t| v.windows(t.len()).any(|w| w == *t)) {
            // `context.getLocation(attribute)`.
            out.fact(FOUND, e, a.name_start, b"", b"", b"", 0);
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        // lint matches a reference by the name of the field it resolves to, so an alias
        // (`import android.text.InputType.TYPE_TEXT_VARIATION_PASSWORD as PW`) counts.
        let mut aliases: Vec<&[u8]> = Vec::new();
        for i in imports(f) {
            if let Some(alias) = i.alias {
                if !i.star && CLASSES.iter().any(|fq| is_field_path(i.path, fq.as_bytes())) {
                    aliases.push(alias);
                }
            }
        }
        for n in 0..f.tree.len() as u32 {
            if f.tree.k(n) != K::NameRef {
                continue;
            }
            let name = f.text(n);
            let field = PASSWORD_REFS.contains(&name);
            if !field && !aliases.contains(&name) {
                continue;
            }
            let Some(parent) = f.tree.parent_of(n) else { continue };
            let bare = match f.tree.k(parent) {
                K::DotQualified if f.tree.first_child(parent) != Some(n) => {
                    let Some(receiver) = f.tree.first_child(parent) else { continue };
                    if !field || !CLASSES.iter().any(|fq| is_class(f, receiver, fq)) {
                        continue;
                    }
                    false
                }
                // A safe call on a class does not resolve; `InputType::TYPE_…` names no field; a
                // named argument and a callee are no reference to one.
                K::SafeQualified | K::CallableRef | K::ValueArgumentName => continue,
                K::Call if f.tree.first_child(parent) == Some(n) => continue,
                _ => {
                    // Resolved as the compiler would: an explicit import (an alias of one of these
                    // fields, or the field by name), else a `*` import of either class.
                    let imported = aliases.contains(&name)
                        || (field && CLASSES.iter().any(|fq| refers_to(f, name, &format!("{fq}.{}", String::from_utf8_lossy(name)))));
                    if !imported {
                        continue;
                    }
                    true
                }
            };
            out.fact(FOUND, n, f.span(n).0, if bare { name } else { b"" }, b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let found = p.own(FOUND);
        if found.is_empty() {
            return;
        }
        let wear = Wear::of(p, WATCH);
        for fact in found {
            // A name alone is the imported field unless something by that name is declared
            // (a local, a member, a top-level declaration of the package) to shadow it.
            let name = p.s(fact.a);
            if !name.is_empty() && p.declares(name) {
                continue;
            }
            if wear.is_wear(p, fact.file) {
                out.report(&WEAR_PASSWORD_INPUT, fact, MESSAGE);
            }
        }
    }
}

use super::wear_back_navigation::{note_watch, Wear};

/// A Wear feature declaration (`note_watch`).
const WATCH: u16 = 1;
/// A password input: an `inputType` attribute, or a Kotlin reference (`a`: the name when it is
/// not qualified).
const FOUND: u16 = 2;

const MESSAGE: &str = "Don't ask Wear OS users for a password";

const PASSWORD_VALUES: [&[u8]; 4] = [b"numberPassword", b"textPassword", b"textVisiblePassword", b"textWebPassword"];

const PASSWORD_REFS: [&[u8]; 4] = [
    b"TYPE_TEXT_VARIATION_PASSWORD",
    b"TYPE_NUMBER_VARIATION_PASSWORD",
    b"TYPE_TEXT_VARIATION_VISIBLE_PASSWORD",
    b"TYPE_TEXT_VARIATION_WEB_PASSWORD",
];

/// The classes through which a reference resolves to a field of `android.text.InputType`.
const CLASSES: [&str; 2] = ["android.text.InputType", "android.view.inputmethod.EditorInfo"];

/// Whether an import path is a password field of the class `class` (`android.text.InputType.TYPE_…`).
fn is_field_path(path: &[u8], class: &[u8]) -> bool {
    path.len() > class.len() + 1 && path.starts_with(class) && path[class.len()] == b'.' && PASSWORD_REFS.contains(&&path[class.len() + 1..])
}

/// Whether an expression names the class `fq`: its simple name or an alias, imported (or in the
/// file's package), or its fully qualified name written out.
fn is_class(f: &KtFile, n: u32, fq: &str) -> bool {
    match f.tree.k(n) {
        K::NameRef => refers_to(f, f.text(n), fq),
        K::DotQualified => dotted_is(f, n, fq.as_bytes()),
        _ => false,
    }
}

/// Whether a chain of names joined by `.` spells `fq`.
fn dotted_is(f: &KtFile, n: u32, fq: &[u8]) -> bool {
    match f.tree.k(n) {
        K::NameRef => f.text(n) == fq,
        K::DotQualified => {
            let Some((receiver, selector)) = qualified_parts(f, n) else { return false };
            if f.tree.k(selector) != K::NameRef {
                return false;
            }
            let last = f.text(selector);
            fq.len() > last.len() + 1
                && fq.ends_with(last)
                && fq[fq.len() - last.len() - 1] == b'.'
                && dotted_is(f, receiver, &fq[..fq.len() - last.len() - 1])
        }
        _ => false,
    }
}
