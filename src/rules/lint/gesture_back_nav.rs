//! lint's `GestureBackNavDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GestureBackNavDetector.kt`.
//! Issues: none ported. GestureBackNavigation is in `UNPORTED`.
//!
//! Both of the detector's reports hang on resolved types:
//!
//! - `KeyEvent.KEYCODE_BACK` in an `if` or `switch` condition is reported only inside a
//!   non-static method of a subclass of `android.app.Activity`, `android.app.Dialog` or
//!   `DialogInterface.OnKeyListener` (`isMemberInSubClassOf`, through every supertype), and only
//!   when the reference resolves to the field of `android.view.KeyEvent`.
//! - `onBackPressed()` overrides are visited only in classes lint resolves as subclasses of
//!   `Activity` or `Dialog` (`applicableSuperClasses`), with the return type `void` taken from
//!   the resolved signature (an expression body's type is inferred).
//!
//! Apps extend `ComponentActivity`, `AppCompatActivity`, `FragmentActivity`, `DialogFragment`'s
//! dialogs and the like from libraries: whether a class is an `Activity` is in those libraries'
//! class files, not in the source. Deciding it from names would report or miss by guesswork.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "GestureBackNavigation",
    "needs resolved supertypes (is the class an Activity, Dialog or DialogInterface.OnKeyListener through library classes such as AppCompatActivity), the resolved KeyEvent.KEYCODE_BACK field and onBackPressed's resolved return type",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
