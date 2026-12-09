//! Coil3 lint (coil3.lint.CoilIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: https://github.com/coil-kt/coil/tree/3.6.3/coil-lint (`ErrorFunctionDetector.kt`),
//! the detector in coil-core's `lint.jar` (3.3.0 to 3.6.3 ship the same jar).
//! Issues: none ported. CoilErrorFunction is in `UNPORTED` (Coil 3 AAR is not in CI's pinned
//! lint classpath, so no real-tool oracle fixture can run against it without adding new Maven
//! dependencies).
//!
//! The detector visits calls named `error` that resolve to Kotlin's `kotlin.error()` (a member of
//! `kotlin.PreconditionsKt`, or a `kotlin.` function returning `Nothing`) and reports them when an
//! enclosing lambda (any of them, not only the nearest) is the argument of a call whose receiver
//! type contains `ImageView` (for `load`) or `ImageRequest.Builder`, or whose resolved callee
//! returns or takes an `ImageRequest.Builder`.
//!
//! Both halves are resolution. Whether `error(x)` is `kotlin.error` is overload resolution: inside
//! an `ImageRequest.Builder` receiver the builder's members `error(Image?)` and
//! `error((ImageRequest) -> Image?)`, the imported extensions `coil3.request.error(Int)` /
//! `error(Drawable?)`, and the members of every enclosing implicit receiver (inherited ones
//! included) come before `kotlin.error(Any)`, chosen by the argument's type. And the lambda is
//! recognized by its call's receiver type (`binding.image.load(url) { … }`) or by the parameter and
//! return types of the callee it resolves to. Reporting from names alone would flag calls that
//! resolve to Coil's own `error`, which is exactly what the check must not do.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "CoilErrorFunction",
    "needs resolved calls: whether error(…) is kotlin.error is overload resolution against ImageRequest.Builder's members, imported coil3.request.error extensions and inherited members of enclosing receivers by the argument's type, and the enclosing lambda is recognized by its call's receiver type (ImageView, ImageRequest.Builder) or the resolved callee's parameter and return types",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
