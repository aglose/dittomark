//! lint's `ToastDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ToastDetector.kt`.
//! Issues:
//! - ShowToast: Toast created but not shown (kotlin-syntactic)
//!
//! lint visits calls of `makeText` of `android.widget.Toast` and of `make` of
//! `com.google.android.material.snackbar.Snackbar` / `android.support.design.widget.Snackbar`:
//! - for `Toast.makeText` with three arguments whose last is a literal (parentheses skipped), it
//!   reports the literal: a custom duration;
//! - for both, it follows the created object through the enclosing method with its
//!   `DataFlowAnalyzer` and reports the call (receiver included, arguments not) when no `show()`
//!   is called on it and it does not escape (returned, passed on, stored in a field, the value of
//!   a lambda or of an `if`/`when`/`try` that is itself used, …).
//!
//! Ported for Kotlin (greenlight does not parse Java). The class is named by the file's imports or
//! its qualified name (`Toast.makeText(…)`, `android.widget.Toast.makeText(…)`). The flow is
//! decided where the source leaves no doubt that the object is dropped:
//! - the call is a statement of a block, not chained (`Toast.makeText(…)` alone): of a function's
//!   or accessor's, constructor's or `init` block body, or a loop body, anywhere; of any other
//!   block (a lambda, a local function, an `if` or `try` branch) only when it is not the last
//!   statement (the last is the block's value); never in a `when` branch (lint tracks the whole
//!   `when` then);
//! - or it initializes a local variable that the enclosing function never mentions again (not
//!   even in a string template, which lint does not count as a use).
//! And, as lint requires, the code must be inside a method (UAST's `UMethod`): a function,
//! accessor, constructor or `init` block.
//!
//! Not decided (lint reports, greenlight does not): everything its data flow follows further:
//! variables that are used but never shown (a mention in a string template included), chains
//! such as `.apply { }`, the last statement of a branch whose value is not used, code reached
//! through a local class, a statically imported bare `makeText(…)`.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::hardware_id::{call_args, call_start, names_class, qualified_parent_or_this, receiver};
use crate::rules::lint::secure_random::skip_parens;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static SHOW_TOAST: RuleMeta = RuleMeta {
    id: "ShowToast",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SHOW_TOAST];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let kind = match callee_name(f, n) {
            Some(b"makeText") => "Toast",
            Some(b"make") => "Snackbar",
            _ => return,
        };
        let Some(recv) = receiver(f, n) else { return };
        let is_class = if kind == "Toast" {
            names_class(f, recv, "android.widget.Toast")
        } else {
            names_class(f, recv, "com.google.android.material.snackbar.Snackbar") || names_class(f, recv, "android.support.design.widget.Snackbar")
        };
        if !is_class {
            return;
        }
        let times = uast_visits(f, n);
        if kind == "Toast" {
            let args = call_args(f, n);
            if args.len() == 3 {
                let duration = skip_parens(f, args[2]);
                if f.tree.k(duration) == K::IntConst {
                    for _ in 0..times {
                        out.report(&SHOW_TOAST, duration, f.span(duration).0, "Expected duration `Toast.LENGTH_SHORT` or `Toast.LENGTH_LONG`, a custom duration value is not supported");
                    }
                }
            }
        }
        if is_dropped(f, n) {
            let msg = format!("{kind} created but not shown: did you forget to call `show()`?");
            for _ in 0..times {
                out.report(&SHOW_TOAST, n, call_start(f, n), msg.clone());
            }
        }
    }
}

/// Whether the object a call creates is certainly dropped in a method, by the rules above.
fn is_dropped(f: &KtFile, call: u32) -> bool {
    let stmt = qualified_parent_or_this(f, call);
    let Some(parent) = f.tree.parent_of(stmt) else { return false };
    let Some(method) = enclosing_method(f, parent) else { return false };
    match f.tree.k(parent) {
        K::Block => {
            let Some(owner) = f.tree.parent_of(parent) else { return false };
            let is_last = f.tree.last_child(parent) == Some(stmt);
            match f.tree.k(owner) {
                K::Fun if !is_local(f, owner) && f.name(owner).is_some() => true,
                K::PropertyAccessor | K::SecondaryConstructor | K::ClassInitializer => true,
                K::Body if f.tree.parent_of(owner).is_some_and(|l| matches!(f.tree.k(l), K::For | K::While | K::DoWhile)) => true,
                K::WhenEntry => false,
                _ => !is_last,
            }
        }
        K::Property if is_local(f, parent) && initializer(f, parent) == Some(stmt) => {
            let Some(name) = f.name(parent) else { return false };
            !f.tree.descendants(method).any(|d| f.tree.k(d) == K::NameRef && f.text(d) == name)
                && !f.tree.descendants(method).any(|d| f.tree.k(d) == K::ShortTemplateEntry && f.text(d).get(1..) == Some(name))
        }
        _ => false,
    }
}

/// UAST's `getParentOfType(UMethod)`: the nearest function (not a local one, which UAST makes a
/// lambda), property accessor, secondary constructor or `init` block (part of a constructor; a
/// value class's `init` is not in UAST). A property initializer is not in a method.
fn enclosing_method(f: &KtFile, n: u32) -> Option<u32> {
    let mut p = Some(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Fun if !is_local(f, a) && f.name(a).is_some() => return Some(a),
            K::PropertyAccessor | K::SecondaryConstructor => return Some(a),
            K::ClassInitializer => {
                let class = f.tree.parent_of(a).and_then(|b| f.tree.parent_of(b))?;
                return (!f.has_modifier(class, Soft::Value)).then_some(a);
            }
            // Not in a method (a field initializer, a parameter's default value, a superclass
            // call); or in a method only through a local class (not decided).
            K::Property if !is_local(f, a) => return None,
            K::ValueParameter | K::SuperTypeList | K::File => return None,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    None
}
