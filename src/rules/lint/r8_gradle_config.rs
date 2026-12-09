//! lint's `R8GradleConfigDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/R8GradleConfigDetector.kt`.
//! Issues:
//! - NotShrinkingResources: Use resource shrinking to optimize your resources (gradle)
//!
//! From `checkDslPropertyAssignment` (see `wrong_gradle_method::dsl`), in a module that is not a
//! library, per build script (the detector's fields live as long as the project, which is one
//! build script):
//! - `isShrinkResources = false` is reported at the value when some `isMinifyEnabled = true` in
//!   the file has the same *parent name* (`release`, or `getByName` for every
//!   `getByName("…") { }` alike: the visitor's parent is the call's name, not its argument);
//! - when the file sets `isMinifyEnabled = true` somewhere and `isShrinkResources` nowhere (to
//!   any value), the last such `isMinifyEnabled = true` statement is reported. lint 9.6 runs in
//!   AGP 9.6: `gradleModelVersion.major` is 9, below 10, so this branch is live.
//!
//! Both are downgraded to warnings outside the IDE (`!LintClient.isStudio`), which is how
//! `./gradlew lint` runs. Kotlin scripts only: the property names are KTS's (`isMinifyEnabled`);
//! values compare as source text (`true`, `false`).
//!
//! Not a library: the module's kind from the plugins its `build.gradle.kts` applies; a module
//! whose plugins come from a convention plugin (kind unknown) is left out.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NOT_SHRINKING_RESOURCES: RuleMeta = RuleMeta {
    id: "NotShrinkingResources",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOT_SHRINKING_RESOURCES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// An `isShrinkResources` assignment, at its value: `a` the parent name, `n` 1 if the value is
/// `false`.
const SHRINK: u16 = 1;
/// An `isMinifyEnabled = true`, at the statement: `a` the parent name.
const MINIFY: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary, K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !dsl::is_lint_build_script(f.path) {
            return;
        }
        let Some(name) = dsl::assigned_name(f, n) else { return };
        if name != b"isShrinkResources" && name != b"isMinifyEnabled" {
            return;
        }
        let Some(a) = dsl::assignment(f, n) else { return };
        if a.property == b"isShrinkResources" {
            let off = f.span(a.value_node).0;
            out.fact(SHRINK, a.value_node, off, a.parent, b"", b"", (a.value == b"false") as u64);
        } else if a.property == b"isMinifyEnabled" && a.value == b"true" {
            out.fact(MINIFY, a.statement, f.span(a.statement).0, a.parent, b"", b"", 0);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let shrinks = p.own(SHRINK);
        let minifies = p.own(MINIFY);
        // Both are ordered by file, then offset: the order lint's visitor meets them.
        let mut i = 0;
        let mut j = 0;
        while i < shrinks.len() || j < minifies.len() {
            let file = match (shrinks.get(i), minifies.get(j)) {
                (Some(s), Some(m)) => s.file.min(m.file),
                (Some(s), None) => s.file,
                (None, Some(m)) => m.file,
                (None, None) => break,
            };
            let i0 = i;
            while i < shrinks.len() && shrinks[i].file == file {
                i += 1;
            }
            let j0 = j;
            while j < minifies.len() && minifies[j].file == file {
                j += 1;
            }
            if !dsl::is_application(p, file) {
                continue;
            }
            let (s, m) = (&shrinks[i0..i], &minifies[j0..j]);
            for fact in s.iter().filter(|f| f.n == 1) {
                if m.iter().any(|mf| p.s(mf.a) == p.s(fact.a)) {
                    out.report_with(&NOT_SHRINKING_RESOURCES, fact, Some(Severity::Warning), "Avoid setting isShrinkResources = false");
                }
            }
            if s.is_empty() {
                if let Some(last) = m.last() {
                    out.report_with(&NOT_SHRINKING_RESOURCES, last, Some(Severity::Warning), "If enabling minification, also set isShrinkResources = true");
                }
            }
        }
    }
}

use super::wrong_gradle_method::dsl;
