//! lint's `UncaughtExceptionHandlerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UncaughtExceptionHandlerDetector.kt`.
//! Issues:
//! - DefaultUncaughtExceptionDelegation: Missing default uncaught exception handler delegation (kotlin-syntactic)
//!
//! lint collects, per project (module), the calls of `Thread.setDefaultUncaughtExceptionHandler`
//! (the static method of `java.lang.Thread` taking an `UncaughtExceptionHandler`), and reports
//! them all at the end, at the call (receiver included), unless the module also calls any method
//! named `getDefaultUncaughtExceptionHandler`; then it reports none.
//!
//! Ported for Kotlin (greenlight does not parse Java), across the files of each module. The setter's
//! receiver is `Thread` or `java.lang.Thread` (or an import alias of it). `Thread` is
//! `java.lang.Thread` unless the file imports another `Thread`, imports `java.lang.Thread` under
//! an alias (which hides the name), or declares a `Thread` at its top level (Kotlin's default import of
//! `java.lang.*` comes after the file's own imports and package; a class `Thread` in the same
//! package declared in another file, or brought in by a `*` import, would shadow it, and is
//! not seen: such files would be reported wrongly, but no real code does that). A getter call is
//! any call of that name, as in lint (which also needs it to resolve).
//!
//! Not decided: a bare `setDefaultUncaughtExceptionHandler(…)` (static import, or inside a
//! subclass of `Thread`): not reported. A module with Java sources: not reported, since its
//! `getDefaultUncaughtExceptionHandler` call may be in Java code, which greenlight does not read.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{call_start, receiver};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static DEFAULT_UNCAUGHT_EXCEPTION_DELEGATION: RuleMeta = RuleMeta {
    id: "DefaultUncaughtExceptionDelegation",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEFAULT_UNCAUGHT_EXCEPTION_DELEGATION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A call of `Thread.setDefaultUncaughtExceptionHandler`; `n` is how many times UAST visits it.
const SET: u16 = 1;
/// A call of a method named `getDefaultUncaughtExceptionHandler`.
const GET: u16 = 2;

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
        match callee_name(f, n) {
            Some(b"getDefaultUncaughtExceptionHandler") => out.fact(GET, n, f.span(n).0, b"", b"", b"", 0),
            Some(b"setDefaultUncaughtExceptionHandler") => {
                let Some(recv) = receiver(f, n) else { return };
                let is_thread = match f.tree.k(recv) {
                    K::NameRef => is_java_lang_thread(f, f.text(recv)),
                    K::DotQualified => f.text(recv) == b"java.lang.Thread",
                    _ => false,
                };
                let args = value_args(f, n).count() + f.tree.children(n).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
                if is_thread && args == 1 {
                    out.fact(SET, n, call_start(f, n), b"", b"", b"", uast_visits(f, n) as u64);
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // One slot per module, and a last one for files outside any (`u32::MAX`).
        let slot = |file: u32| (p.module(file) as usize).min(p.modules.len());
        let mut has_get = vec![false; p.modules.len() + 1];
        for g in p.own(GET) {
            has_get[slot(g.file)] = true;
        }
        for s in p.own(SET) {
            if has_get[slot(s.file)] {
                continue;
            }
            // greenlight does not read Java: the module's getter call may be in Java code.
            let m = p.module(s.file);
            if if m == u32::MAX { p.has_java() } else { p.has_java_in_module(m) } {
                continue;
            }
            for _ in 0..s.n {
                out.report(
                    &DEFAULT_UNCAUGHT_EXCEPTION_DELEGATION,
                    s,
                    "Must call `getDefaultUncaughtExceptionHandler()` to get the existing handler, and call `existingHandler.uncaughtException(thread, throwable)` from your new handler",
                );
            }
        }
    }
}

/// Whether the simple name `Thread` used in this file is `java.lang.Thread`: an explicit import
/// says which class it is; an alias import of `java.lang.Thread` hides its own name; otherwise a
/// top-level `Thread` of the file shadows the default import.
fn is_java_lang_thread(f: &KtFile, name: &[u8]) -> bool {
    if let Some(path) = imported(f, name) {
        return path == b"java.lang.Thread";
    }
    if name != b"Thread" || imports(f).any(|i| i.alias.is_some() && i.path == b"java.lang.Thread") {
        return false;
    }
    !f.tree.children(0).any(|d| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration | K::TypeAlias) && f.name(d) == Some(b"Thread"))
}
