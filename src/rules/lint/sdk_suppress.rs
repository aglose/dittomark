//! lint's `SdkSuppressDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SdkSuppressDetector.kt`.
//! Issues:
//! - UseSdkSuppress: Using @SdkSuppress instead of @RequiresApi (kotlin-syntactic)
//!
//! In test sources only, lint reports each `@RequiresApi` (androidx or the old support library)
//! on a public class or method that is a test: a method annotated `@org.junit.Test`, or named
//! `test…` in a class that is a `junit.framework.TestCase`; a class that is a `TestCase` or has a
//! method annotated `@Test`. It reports at the annotation, naming the annotated declaration.
//!
//! What greenlight decides from source:
//! - the annotations by the file's imports (or written in full);
//! - "public": no `private`, `protected` or `internal` modifier (lint asks the light class, where
//!   `internal` is not public);
//! - "is a `TestCase`": a supertype named `junit.framework.TestCase` by the imports, or a class of
//!   the same file that is one. A superclass declared elsewhere (another file, or a library such
//!   as `android.test.AndroidTestCase`) leaves the answer open, and then nothing is reported where
//!   it matters (a class with no `@Test` method, a `test…` method without `@Test`). A supertype
//!   entry without arguments in a class that has a primary constructor or no constructors is an
//!   interface, which cannot make it a `TestCase`.
//! - constructors and property accessors are methods to lint too, but never qualify: their names
//!   never start with `test` (except a constructor of a class so named) and `@Test` cannot be put
//!   on them; they are skipped.
//! - Test sources: lint knows them from the build; greenlight goes by the same paths it uses for
//!   `checkTestSources` (`config::LINT_TEST_SOURCES`). Note the engine runs lint checks on test
//!   sources only when `check-test-sources` is on, while lint runs this issue (its scope includes
//!   TEST_SOURCES) on them always.
//!
//! Java sources are not parsed by greenlight; this port is for Kotlin.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static USE_SDK_SUPPRESS: RuleMeta = RuleMeta {
    id: "UseSdkSuppress",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USE_SDK_SUPPRESS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const TEST: &str = "org.junit.Test";
const TEST_CASE: &str = "junit.framework.TestCase";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::AnnotationEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !(names_class(f, n, "androidx.annotation.RequiresApi") || names_class(f, n, "android.support.annotation.RequiresApi")) {
            return;
        }
        if !is_test_source(f) {
            return;
        }
        let Some(mut list) = f.tree.parent_of(n) else { return };
        if f.tree.k(list) == K::Annotation {
            let Some(l) = f.tree.parent_of(list) else { return };
            list = l;
        }
        if f.tree.k(list) != K::ModifierList {
            return;
        }
        let Some(owner) = f.tree.parent_of(list) else { return };
        if has_use_site_target(f, n) {
            return;
        }
        if f.has_modifier(owner, Soft::Private) || f.has_modifier(owner, Soft::Protected) || f.has_modifier(owner, Soft::Internal) {
            return;
        }
        let name: &[u8] = match f.tree.k(owner) {
            K::Fun => {
                let Some(name) = f.name(owner) else { return };
                // Local functions are not methods in UAST.
                if !matches!(f.tree.parent_of(owner).map(|p| f.tree.k(p)), Some(K::ClassBody) | Some(K::File)) {
                    return;
                }
                if !has_test(f, owner) {
                    if !name.starts_with(b"test") {
                        return;
                    }
                    let class = f.tree.parent_of(owner).and_then(|b| f.tree.parent_of(b)).filter(|&c| f.tree.k(c) != K::File);
                    match class {
                        Some(c) if test_case(f, c, 0) == Some(true) => {}
                        _ => return,
                    }
                }
                name
            }
            K::Class | K::ObjectDeclaration => {
                if f.tree.k(owner) == K::ObjectDeclaration && f.tree.parent_of(owner).is_some_and(|p| f.tree.k(p) == K::ObjectLiteral) {
                    return;
                }
                if !members(f, owner).any(|m| f.tree.k(m) == K::Fun && has_test(f, m)) && test_case(f, owner, 0) != Some(true) {
                    return;
                }
                f.name(owner).unwrap_or(b"Companion")
            }
            _ => return,
        };
        let msg = format!("Don't use @RequiresApi from tests; use @SdkSuppress on `{}` instead", String::from_utf8_lossy(name));
        out.report(&USE_SDK_SUPPRESS, n, f.span(n).0, msg);
    }
}

fn is_test_source(f: &KtFile) -> bool {
    crate::config::LINT_TEST_SOURCES.iter().any(|g| crate::glob::glob_match(g.as_bytes(), f.path.as_bytes()))
}

fn has_test(f: &KtFile, decl: u32) -> bool {
    f.annotations(decl).any(|a| names_class(f, a, TEST) && !has_use_site_target(f, a))
}

/// Whether a class is a `junit.framework.TestCase`: `None` when a superclass is declared
/// elsewhere.
fn test_case(f: &KtFile, class: u32, depth: u32) -> Option<bool> {
    if depth > 16 {
        return None;
    }
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return Some(false) };
    let has_primary = f.tree.child(class, K::PrimaryConstructor).is_some();
    let has_secondary = members(f, class).any(|m| f.tree.k(m) == K::SecondaryConstructor);
    let mut open = false;
    for e in f.tree.children(list) {
        let Some(ty) = f.tree.child(e, K::TypeReference) else { continue };
        let Some(user) = f.tree.child(ty, K::UserType) else { continue };
        if names_type(f, user, TEST_CASE) {
            return Some(true);
        }
        let may_be_class = match f.tree.k(e) {
            K::SuperTypeCallEntry => true,
            K::SuperTypeEntry => f.tree.k(class) == K::Class && !has_primary && has_secondary,
            _ => false,
        };
        if !may_be_class {
            continue;
        }
        // A class of this file, by its simple name.
        let local = if f.tree.child(user, K::UserType).is_none() {
            let name = f.tree.child(user, K::NameRef).map(|n| f.text(n));
            name.filter(|n| imported(f, n).is_none()).and_then(|n| f.tree.children(0).find(|&d| f.tree.k(d) == K::Class && f.name(d) == Some(n)))
        } else {
            None
        };
        match local.map(|c| test_case(f, c, depth + 1)) {
            Some(Some(true)) => return Some(true),
            Some(Some(false)) => {}
            _ => open = true,
        }
    }
    if open {
        None
    } else {
        Some(false)
    }
}

/// Whether an annotation entry has a use-site target (`@get:Test`).
fn has_use_site_target(f: &KtFile, entry: u32) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return true };
    f.tok_range(entry).take_while(|&t| t < f.tree.tok_start[ty as usize]).any(|t| f.tok(t).kind == T::Colon)
}

/// Whether an annotation entry names the class `fq`.
fn names_class(f: &KtFile, entry: u32, fq: &str) -> bool {
    let Some(ty) = f.tree.child(entry, K::TypeReference) else { return false };
    let Some(user) = f.tree.child(ty, K::UserType) else { return false };
    names_type(f, user, fq)
}

/// Whether a user type names the class `fq`: by a simple name the imports resolve to it, or
/// spelled out in full.
fn names_type(f: &KtFile, user: u32, fq: &str) -> bool {
    match f.tree.child(user, K::UserType) {
        None => f.tree.child(user, K::NameRef).is_some_and(|n| refers_to(f, f.text(n), fq)),
        Some(_) => {
            let mut parts = fq.as_bytes().rsplit(|&b| b == b'.');
            let mut t = Some(user);
            while let Some(u) = t {
                let Some(n) = f.tree.child(u, K::NameRef) else { return false };
                if parts.next() != Some(f.text(n)) {
                    return false;
                }
                t = f.tree.child(u, K::UserType);
            }
            parts.next().is_none()
        }
    }
}
