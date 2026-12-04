//! lint's `PictureInPictureDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/PictureInPictureDetector.kt`.
//! Issues: none ported. PictureInPictureIssue is in `UNPORTED`.
//!
//! The detector reports the merged manifest's `<application>` of an app targeting 31 or more with a
//! picture-in-picture activity when the code calls `setPictureInPictureParams` or
//! `enterPictureInPictureMode` (members of `android.app.Activity` or a subclass) but not both
//! `setAutoEnterEnabled` and `setSourceRectHint` (members of
//! `android.app.PictureInPictureParams.Builder` or a subclass; any `trackPipAnimationHintView`
//! that resolves counts as the latter). Which calls count is decided by resolving each one to its
//! method and checking the method's class and supertypes (`extendsClass`): the receiver is usually
//! an implicit `this` inside an activity whose supertypes come from libraries
//! (`AppCompatActivity`), or a builder whose type is inferred. dittomark cannot tell, and a guess
//! either way reports apps that use the new approach or misses the ones that do not. The merged
//! manifest of a Gradle app also includes its libraries' (AARs') activities.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "PictureInPictureIssue",
    "needs resolved calls: whether setPictureInPictureParams/enterPictureInPictureMode and setAutoEnterEnabled/setSourceRectHint are members of android.app.Activity / PictureInPictureParams.Builder or their subclasses (implicit receivers in activities with library supertypes, inferred builder types); and the merged manifest with libraries' activities",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
