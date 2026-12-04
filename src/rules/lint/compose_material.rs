//! Androidx compose material and material3 lint: the checks that ship inside the library's AAR.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/compose/material3/material3-lint/src/main/java/androidx/compose/material3/lint
//! Issues: to be listed here by the port.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = false;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
