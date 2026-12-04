//! lint's `ViewTypeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ViewTypeDetector.kt`.
//! Issues: none ported; both are in `UNPORTED`.
//!
//! - WrongViewCast compares the type a `findViewById` / `requireViewById` /
//!   `findFragmentByTag` result is cast or assigned to with the view tags the id has in the
//!   layouts. The comparison is by class hierarchy: `sdkInfo.isSubViewOf` (the SDK's view
//!   hierarchy) and `PsiClass.isInheritor` for custom views, and an implicit cast is the type of
//!   the variable or of the assignment's target, which in Kotlin is usually inferred.
//! - FindViewByIdCast asks whether the call is an argument of a method whose parameter and
//!   return types are type parameters (resolved signature), and the module's Java language level.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("WrongViewCast", "needs resolved types: the cast's or the receiving variable's class (often inferred) and the class hierarchy of SDK and custom views"),
    ("FindViewByIdCast", "needs the resolved signature of the surrounding call (type-parameter parameter and return types) and the Java language level"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
