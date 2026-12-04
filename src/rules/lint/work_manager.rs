//! lint's `WorkManagerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WorkManagerDetector.kt`.
//! Issues:
//! - EnqueueWork: WorkManager Enqueue (kotlin-syntactic)
//!
//! Not ported. lint visits `beginWith`, `beginUniqueWork`, `then` and `combine` only as members of
//! `androidx.work.WorkManager` / `WorkContinuation` (`then` and `combine` on a continuation held in
//! a variable or parameter: the receiver's type), skips methods whose return type is
//! `WorkContinuation` (inferred for an expression body), and decides "enqueued" with its
//! `DataFlowAnalyzer` (variables, lists the continuation is added to, `returnsSelf` judged from
//! resolved return types) falling back, when any call on the tracked value fails to resolve
//! (`failedResolve`, a fact about the classpath), to "any enqueue-like call in the method".

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("EnqueueWork", "needs resolved calls: the receiver's type (WorkManager/WorkContinuation), inferred return types for DataFlowAnalyzer's returnsSelf, and whether calls resolve on the classpath (its failedResolve fallback)"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
