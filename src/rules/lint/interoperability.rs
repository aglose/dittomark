//! lint's `InteroperabilityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/InteroperabilityDetector.kt`.
//! Issues: none ported; all four are in `UNPORTED`.
//!
//! On a Kotlin file the detector's `createUastHandler` returns its `KotlinVisitor` (only when
//! UnknownNullness is enabled) and nothing else: "The remaining checks apply only to Java code".
//! So NoHardKeywords, LambdaLast and KotlinPropertyAccess never report on Kotlin (lint 9.6 on a
//! Kotlin file with a method named `` `when` ``, a property `` `in` ``, `setFoo`/`hasFoo` and
//! `run(r: Runnable, x: Int)` reports none of them), and dittomark does not parse Java.
//! UnknownNullness on Kotlin reports a public function or property without a declared type
//! whose inferred type is a flexible (platform) type or has one among its type arguments, and
//! puts that type in the message: that is the compiler's type inference.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("KotlinPropertyAccess", "reports only on Java sources (lint's Kotlin visitor does not check it), which dittomark does not parse"),
    ("LambdaLast", "reports only on Java sources (lint's Kotlin visitor does not check it), which dittomark does not parse"),
    ("NoHardKeywords", "reports only on Java sources (lint's Kotlin visitor does not check it), which dittomark does not parse"),
    ("UnknownNullness", "on Kotlin it needs the inferred type of a declaration without a declared type (whether it is a platform type); on Java, dittomark does not parse Java"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
