//! lint's `StorageDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/StorageDetector.kt`.
//! Issues:
//! - UsableSpace: Using getUsableSpace() (kotlin-syntactic)
//!
//! Ported for Kotlin (greenlight does not parse Java). lint reports each call of
//! `java.io.File#getUsableSpace` (and the property form `file.usableSpace`, which Kotlin UAST
//! visits as a call of the getter) at the method name, unless the same file calls a method named
//! `getAllocatableBytes` anywhere.
//!
//! Which `getUsableSpace` it is takes the receiver's type. greenlight decides where the source writes
//! it: a cast (`(x as File)`), a name whose declaration (parameter, property, local variable)
//! declares `File`, `x!!` of such a name, or a `File(…)` constructor call. Not decided (lint
//! reports, greenlight does not): receivers whose type only resolution knows (an inferred local, a
//! call's result such as `file.absoluteFile`, a lambda's `it`), and an implicit `this` (a
//! subclass of `File`, `with(file) { … }`).

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{receiver_has_type, selector_parent};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static USABLE_SPACE: RuleMeta = RuleMeta {
    id: "UsableSpace",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&USABLE_SPACE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const FILE: &str = "java.io.File";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::NameRef]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // The node lint's call is: the call, or the property name standing for the getter.
        let (name_at, outer) = if f.tree.k(n) == K::Call {
            if callee_name(f, n) != Some(b"getUsableSpace") || value_args(f, n).next().is_some() || f.tree.child(n, K::LambdaArgument).is_some() {
                return;
            }
            (f.tree.first_child(n).unwrap(), n)
        } else {
            if f.text(n) != b"usableSpace" {
                return;
            }
            (n, n)
        };
        let Some(q) = selector_parent(f, outer) else { return };
        let recv = f.tree.first_child(q).unwrap();
        if !receiver_is_file(f, recv) || calls_get_allocatable_bytes(f) {
            return;
        }
        let msg = "Consider also using `StorageManager#getAllocatableBytes` and `allocateBytes` which will consider clearable cached data";
        for _ in 0..uast_visits(f, outer) {
            out.report(&USABLE_SPACE, outer, f.span(name_at).0, msg);
        }
    }
}

/// Whether the receiver's type is `java.io.File` as the source writes it.
fn receiver_is_file(f: &KtFile, recv: u32) -> bool {
    if receiver_has_type(f, recv, FILE) {
        return true;
    }
    // `File(…)` / `java.io.File(…)`.
    let r = deparenthesize(f, recv);
    match f.tree.k(r) {
        K::Call => is_file_ctor(f, r) && refers_to(f, b"File", FILE),
        K::DotQualified => {
            let (q, s) = qualified_parts(f, r).unwrap();
            f.tree.k(s) == K::Call && is_file_ctor(f, s) && f.text(q) == b"java.io"
        }
        _ => false,
    }
}

fn is_file_ctor(f: &KtFile, call: u32) -> bool {
    callee_name(f, call) == Some(b"File") && f.tree.child(call, K::TypeArgumentList).is_none()
}

/// "See if we're already referencing getAllocatableBytes in the same compilation unit": any call
/// of that name.
fn calls_get_allocatable_bytes(f: &KtFile) -> bool {
    (0..f.tree.len() as u32).any(|n| f.tree.k(n) == K::Call && callee_name(f, n) == Some(b"getAllocatableBytes"))
}
