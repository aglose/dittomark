//! lint's `UnsafeNativeCodeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeNativeCodeDetector.java`.
//! Issues:
//! - UnsafeDynamicallyLoadedCode: load used to dynamically load code (kotlin-syntactic)
//! - UnsafeNativeCodeLocation: Native code outside library directory (unported)
//!
//! Kotlin only (dittomark does not parse Java).
//!
//! UnsafeDynamicallyLoadedCode: a call of `load` that resolves to `java.lang.System.load` or
//! `java.lang.Runtime.load`, reported at the call (receiver included). dittomark decides the method
//! where the source spells out the class: `System.load(x)` (and `java.lang.System.load(x)`),
//! `Runtime.getRuntime().load(x)`, `r.load(x)` for a parameter or local variable declared as
//! `Runtime`, and `load(x)` imported from `java.lang.System`. `System` and `Runtime` are Kotlin's
//! default imports from `java.lang`; they are not those classes when an explicit import, a
//! declaration in the file, or a class of the same name in the file's package (or a package it
//! star-imports) comes first, which is why the finding goes through the project's classes
//! (`core::CLASS`) before it is reported. A `Runtime` whose type the source does not spell (`val
//! r = Runtime.getRuntime(); r.load(x)`) is left out.

use crate::rules::lint::chrome_os_source::{call_start, visit_count, resolve_local, type_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static UNSAFE_DYNAMICALLY_LOADED_CODE: RuleMeta = RuleMeta {
    id: "UnsafeDynamicallyLoadedCode",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSAFE_DYNAMICALLY_LOADED_CODE];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "UnsafeNativeCodeLocation",
    "reads the first bytes of every file under res/raw* and assets for the ELF magic number; dittomark's checks see no binary file contents",
)];

/// A `load` call dittomark resolved; `a` lists the classes (`pkg.System`, …) that would shadow the
/// `java.lang` class it relies on, one per line.
const CANDIDATE: u16 = 1;

const MESSAGE: &str = "Dynamically loading code using `load` is risky, please use `loadLibrary` instead when possible";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if callee_name(f, n) != Some(b"load") {
            return;
        }
        // Both `load` methods take one String.
        if value_args(f, n).count() != 1 || f.tree.child(n, K::LambdaArgument).is_some() {
            return;
        }
        let mut shadows: Vec<u8> = Vec::new();
        let ok = match f.tree.parent_of(n) {
            Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(n) => {
                let Some((recv, _)) = qualified_parts(f, p) else { return };
                receiver_ok(f, recv, &mut shadows)
            }
            Some(_) | None => {
                // `load(x)` imported from `java.lang.System` (a member or local function named
                // `load` would come first).
                refers_to(f, b"load", "java.lang.System.load") && !declares_fun_around(f, n, b"load")
            }
        };
        if !ok {
            return;
        }
        let Some(k) = visit_count(f, n) else { return };
        for _ in 0..k {
            out.fact(CANDIDATE, n, call_start(f, n), &shadows, b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(CANDIDATE);
        if facts.is_empty() {
            return;
        }
        let classes = p.core(core::CLASS);
        for fact in facts {
            let shadows = p.s(fact.a);
            let shadowed = !shadows.is_empty() && shadows.split(|&b| b == b'\n').any(|fq| classes.iter().any(|c| p.s(c.a) == fq));
            if !shadowed {
                out.report(&UNSAFE_DYNAMICALLY_LOADED_CODE, fact, MESSAGE);
            }
        }
    }
}

/// Whether the receiver of `.load(x)` is `System` or a `Runtime`.
fn receiver_ok(f: &KtFile, recv: u32, shadows: &mut Vec<u8>) -> bool {
    match f.tree.k(recv) {
        K::NameRef => {
            let name = f.text(recv);
            if name == b"System" {
                return java_lang(f, recv, b"System", shadows);
            }
            // `import java.lang.System as Sys` (an explicit import comes before anything but a
            // local declaration).
            if imported(f, name) == Some(b"java.lang.System".as_slice()) {
                return resolve_local(f, recv, name).is_none();
            }
            // A parameter or variable declared as `Runtime`.
            match resolve_local(f, recv, name) {
                Some(d) if matches!(f.tree.k(d), K::ValueParameter | K::Property) => {
                    let Some(t) = declared_type(f, d) else { return false };
                    match type_name(f, t) {
                        Some(b"java.lang.Runtime") => true,
                        Some(b"Runtime") => java_lang(f, t, b"Runtime", shadows),
                        _ => false,
                    }
                }
                _ => false,
            }
        }
        K::DotQualified => {
            if f.text(recv) == b"java.lang.System" {
                return true;
            }
            // `Runtime.getRuntime()`
            let Some((r, sel)) = qualified_parts(f, recv) else { return false };
            if f.tree.k(sel) != K::Call || callee_name(f, sel) != Some(b"getRuntime") || f.tree.child(sel, K::ValueArgumentList).map_or(true, |l| f.tree.first_child(l).is_some()) {
                return false;
            }
            match f.tree.k(r) {
                K::NameRef if f.text(r) == b"Runtime" => java_lang(f, r, b"Runtime", shadows),
                K::DotQualified => f.text(r) == b"java.lang.Runtime",
                _ => false,
            }
        }
        // `getRuntime().load(x)` with `getRuntime` imported from `java.lang.Runtime`.
        K::Call => {
            callee_name(f, recv) == Some(b"getRuntime")
                && f.tree.child(recv, K::ValueArgumentList).map_or(false, |l| f.tree.first_child(l).is_none())
                && f.tree.child(recv, K::LambdaArgument).is_none()
                && refers_to(f, b"getRuntime", "java.lang.Runtime.getRuntime")
                && !declares_fun_around(f, recv, b"getRuntime")
        }
        _ => false,
    }
}

/// Whether a simple class name used at `at` is the default import `java.lang.<name>`: no explicit
/// import gives it another meaning, nothing in the file declares it, and (left to `finish`) no
/// class of that name in the file's package or a star-imported package. Fills `shadows` with
/// those class names.
fn java_lang(f: &KtFile, at: u32, name: &[u8], shadows: &mut Vec<u8>) -> bool {
    for i in imports(f) {
        if !i.star && i.local_name() == name {
            return i.path.len() == 10 + name.len() && i.path.starts_with(b"java.lang.");
        }
    }
    if resolve_local(f, at, name).is_some() {
        return false;
    }
    let declared = f.tree.descendants(0).any(|d| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration | K::TypeAlias) && f.name(d) == Some(name));
    if declared {
        return false;
    }
    let mut push = |pkg: &[u8]| {
        if !shadows.is_empty() {
            shadows.push(b'\n');
        }
        if !pkg.is_empty() {
            shadows.extend_from_slice(pkg);
            shadows.push(b'.');
        }
        shadows.extend_from_slice(name);
    };
    push(package_name(f));
    for i in imports(f) {
        if i.star && i.path != b"java.lang" {
            push(i.path);
        }
    }
    true
}

/// Whether a function of this name is declared in the file around `at` (a local function or a
/// member of an enclosing class), which Kotlin prefers to an imported one.
fn declares_fun_around(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let mut cur = at;
    while let Some(p) = f.tree.parent_of(cur) {
        if matches!(f.tree.k(p), K::Block | K::ClassBody) && f.tree.children(p).any(|c| f.tree.k(c) == K::Fun && f.name(c) == Some(name)) {
            return true;
        }
        cur = p;
    }
    false
}
