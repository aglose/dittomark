//! lint's `PrivateResourceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PrivateResourceDetector.kt`.
//! Issues: none ported. PrivateResource is in `UNPORTED`.
//!
//! The detector flags a reference to (`@string/x`, `R.string.x`) or an override of (a `values`
//! item or a file with the name of) a resource that a *library* marked private. Every branch asks
//! `context.project.getResourceVisibility().isPrivate(type, name)`, and lint answers that from
//! the dependencies of the build model: for each `LintModelAndroidLibrary`, the `public.txt` and
//! the symbol file (`R.txt`) unpacked from its AAR. A resource is private when a library declares
//! it and its `public.txt` leaves it out. None of that is in the project's sources: the AARs are
//! in Gradle's caches, and which ones a module resolves is the build's knowledge. Without a
//! build model lint itself uses `ResourceVisibilityLookup.NONE` and the detector reports nothing
//! (the command-line `lint` on a plain folder never reports PrivateResource).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "PrivateResource",
    "needs the dependencies' AARs: which resources a library keeps private is in its public.txt and R.txt, not in the project's sources",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
