//! lint's `TraceSectionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TraceSectionDetector.kt`.
//! Issues:
//! - UnclosedTrace: Incorrect trace section usage (kotlin-syntactic)
//!
//! Not ported. The detector builds lint's control-flow graph of the enclosing method and follows
//! every path from `beginSection()`: a path reaching the exit (a return, or an exception the graph
//! lets out) or a suspend call before the matching end call is reported. Which edges exist depends
//! on resolving every call in between: whether it can throw (declared `throws`, lint's table of
//! pure methods, `isEnabled()` assumed true), and whether it is a `suspend` function. Neither can
//! be decided from source without types, and the begin/end calls themselves are recognised by the
//! class they resolve to.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("UnclosedTrace", "needs a control-flow graph over resolved calls: whether each call between begin and end can throw (declared throws, lint's pure-method table) or is a suspend function"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
