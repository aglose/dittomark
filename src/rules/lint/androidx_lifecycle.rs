//! Androidx lifecycle lint (lifecycle-runtime, livedata, viewmodel-compose, runtime-compose): the checks that ship inside the library's AAR.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/lifecycle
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
