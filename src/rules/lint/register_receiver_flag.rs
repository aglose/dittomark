//! lint's `RegisterReceiverFlagDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RegisterReceiverFlagDetector.kt`.
//! Issues: none ported. UnspecifiedRegisterReceiverFlag is in `UNPORTED`.
//!
//! The detector visits calls of `registerReceiver` (and the other names in
//! `BroadcastReceiverUtils.BROADCAST_RECEIVER_METHOD_NAMES`) only when the resolved method is a
//! member of a subclass of `android.content.Context`: the call's receiver type (or the class an
//! implicit `this` belongs to, through library supertypes such as `Activity`). It then finds the
//! `BroadcastReceiver`, `IntentFilter` and `int` arguments by the resolved overload's parameter
//! types, constant-evaluates the flags (field initializers included), and follows the
//! `IntentFilter` argument through its construction and `addAction` calls to decide whether every
//! action is a protected system broadcast; the message lists the unprotected actions. Its severity
//! also depends on the target SDK (`filterIncident`). None of that is decidable from names and
//! imports: it needs resolved calls, expression types and data flow.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ISSUES: &[&RuleMeta] = &[];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "UnspecifiedRegisterReceiverFlag",
    "needs resolved calls: whether the receiver is a Context, which overload (arguments found by parameter type), constant flags through fields, and the IntentFilter's actions by data flow",
)];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }
}
