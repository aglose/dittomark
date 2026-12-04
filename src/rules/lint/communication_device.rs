//! lint's `CommunicationDeviceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CommunicationDeviceDetector.kt`.
//! Issues:
//! - SetAndClearCommunicationDevice: Clearing communication device (kotlin-syntactic)
//!
//! Not ported. `setCommunicationDevice` and `clearCommunicationDevice` count only as members of
//! `android.media.AudioManager`, which needs the receiver's type (`manager.setCommunicationDevice(d)`,
//! `getSystemService<AudioManager>()?.…`); and the report also depends on the app's
//! `targetSdkVersion` (at least 31) and on the main project not being a library, which dittomark's
//! configuration does not carry.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("SetAndClearCommunicationDevice", "needs the receiver's type (android.media.AudioManager) to recognise both calls, and the app's targetSdkVersion and whether the main project is a library"),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
