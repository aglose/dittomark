//! lint's `AccessibilityWindowStateChangedDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AccessibilityWindowStateChangedDetector.kt`.
//! Issues:
//! - AccessibilityWindowStateChangedEvent: Use of accessibility window state change events (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java). Both branches need the class of something; greenlight
//! reports where the source spells it out and leaves the rest out:
//!
//! - `sendAccessibilityEvent(int)` of `android.view.View` (or an override in a subclass) whose
//!   argument evaluates to `TYPE_WINDOW_STATE_CHANGED` (32), reported over the whole call with its
//!   receiver. The receiver is known to be a view when it is a parameter or variable declared (or
//!   cast) as one of the framework view classes listed below, or the implicit / `this` receiver of
//!   a class whose direct supertype, or of an extension function whose receiver type, is one of
//!   them. The argument: `AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED` (by import, alias or fully
//!   qualified), the field imported by name, or an integer literal equal to 32.
//! - A reference to `AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED` inside an `override fun
//!   dispatchPopulateAccessibilityEvent` / `onPopulateAccessibilityEvent` (the nearest enclosing
//!   UAST method: lambdas and local functions are not methods) of a class whose direct supertype is
//!   one of those view classes, reported at the name. A class extending a view class of its own or
//!   of a library is left out (lint needs the class hierarchy).

use crate::rules::lint::chrome_os_source::{call_start, report_visits, expression_is, extends_one_of, implicit_receiver_is, names_one_of, resolve_local};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ACCESSIBILITY_WINDOW_STATE_CHANGED_EVENT: RuleMeta = RuleMeta {
    id: "AccessibilityWindowStateChangedEvent",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ACCESSIBILITY_WINDOW_STATE_CHANGED_EVENT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MESSAGE: &str = "Manually populating or sending TYPE_WINDOW_STATE_CHANGED events should be avoided. They may be ignored on certain versions of Android. Prefer setting UI metadata using `View.onInitializeAccessibilityNodeInfo`, `Activity.setTitle`, `ViewCompat.setAccessibilityPaneTitle`, etc. to inform users of crucial changes to the UI.";

const FIELD: &[u8] = b"TYPE_WINDOW_STATE_CHANGED";
const EVENT_CLASS: &str = "android.view.accessibility.AccessibilityEvent";

/// Framework classes that are `android.view.View` or extend it.
const VIEW_CLASSES: &[&str] = &[
    "android.view.View",
    "android.view.ViewGroup",
    "android.view.SurfaceView",
    "android.view.TextureView",
    "android.widget.TextView",
    "android.widget.Button",
    "android.widget.EditText",
    "android.widget.ImageView",
    "android.widget.ImageButton",
    "android.widget.FrameLayout",
    "android.widget.LinearLayout",
    "android.widget.RelativeLayout",
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        let sends = contains(f.src, b"sendAccessibilityEvent");
        let refs = contains(f.src, FIELD);
        if !sends && !refs {
            return;
        }
        for n in 0..f.tree.end[0] {
            match f.tree.k(n) {
                K::Call if sends && callee_name(f, n) == Some(b"sendAccessibilityEvent") => self.send(f, n, out),
                K::NameRef if refs => self.reference(f, n, out),
                _ => {}
            }
        }
    }
}

impl Check {
    fn send(&self, f: &KtFile, call: u32, out: &mut Sink) {
        let mut args = value_args(f, call);
        let (Some(arg), None) = (args.next(), args.next()) else { return };
        if f.tree.child(call, K::LambdaArgument).is_some() {
            return;
        }
        let Some(e) = arg_expression(f, arg) else { return };
        if !is_window_state_changed(f, e) {
            return;
        }
        let view = match f.tree.parent_of(call) {
            Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(call) => {
                let Some((recv, _)) = qualified_parts(f, p) else { return };
                expression_is(f, recv, call, VIEW_CLASSES)
            }
            _ => implicit_receiver_is(f, call, VIEW_CLASSES) && !declares_fun_around(f, call, b"sendAccessibilityEvent"),
        };
        if view {
            report_visits(f, call, out, &ACCESSIBILITY_WINDOW_STATE_CHANGED_EVENT, call_start(f, call), MESSAGE);
        }
    }

    fn reference(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let t = f.text(n);
        // `TYPE_WINDOW_STATE_CHANGED`, or an alias of it.
        if t != FIELD && !is_alias_of_field(f, t) {
            return;
        }
        if !is_field_reference(f, n) {
            return;
        }
        // The nearest enclosing method in UAST's sense.
        let mut cur = n;
        let method = loop {
            let Some(p) = f.tree.parent_of(cur) else { return };
            match f.tree.k(p) {
                K::Fun if matches!(f.tree.parent_of(p).map(|g| f.tree.k(g)), Some(K::ClassBody) | Some(K::File)) => break p,
                K::PropertyAccessor | K::SecondaryConstructor | K::PrimaryConstructor | K::ClassInitializer => return,
                K::ClassBody | K::File => return,
                _ => {}
            }
            cur = p;
        };
        let name = f.name(method);
        if name != Some(b"dispatchPopulateAccessibilityEvent".as_slice()) && name != Some(b"onPopulateAccessibilityEvent".as_slice()) {
            return;
        }
        if !is_override(f, method) {
            return;
        }
        let Some(body) = f.tree.parent_of(method).filter(|&b| f.tree.k(b) == K::ClassBody) else { return };
        let Some(class) = f.tree.parent_of(body) else { return };
        if !extends_one_of(f, class, VIEW_CLASSES) {
            return;
        }
        report_visits(f, n, out, &ACCESSIBILITY_WINDOW_STATE_CHANGED_EVENT, f.span(n).0, MESSAGE);
    }
}

/// Whether a simple name is an alias imported for `AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED`.
fn is_alias_of_field(f: &KtFile, t: &[u8]) -> bool {
    imports(f).any(|i| !i.star && i.alias == Some(t) && i.last() == FIELD && i.path.len() == EVENT_CLASS.len() + 1 + FIELD.len() && i.path.starts_with(EVENT_CLASS.as_bytes()))
}

/// Whether a name reference is `AccessibilityEvent`'s field: the selector of
/// `AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED`, or a bare name imported from that class.
fn is_field_reference(f: &KtFile, n: u32) -> bool {
    match f.tree.parent_of(n) {
        Some(p) if f.tree.k(p) == K::DotQualified && f.tree.last_child(p) == Some(n) => {
            if f.text(n) != FIELD {
                return false;
            }
            let Some((recv, _)) = qualified_parts(f, p) else { return false };
            match f.tree.k(recv) {
                K::NameRef => resolve_local(f, recv, f.text(recv)).is_none() && names_one_of(f, f.text(recv), &[EVENT_CLASS]),
                K::DotQualified => f.text(recv) == EVENT_CLASS.as_bytes(),
                _ => false,
            }
        }
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified | K::CallableRef) && f.tree.first_child(p) != Some(n) => false,
        Some(p) if matches!(f.tree.k(p), K::ImportDirective | K::PackageDirective) || f.tree.ancestor(n, &[K::ImportList]).is_some() => false,
        _ => {
            let t = f.text(n);
            if resolve_local(f, n, t).is_some() {
                return false;
            }
            for i in imports(f) {
                if !i.star && i.local_name() == t {
                    return i.last() == FIELD && i.path.len() == EVENT_CLASS.len() + 1 + FIELD.len() && i.path.starts_with(EVENT_CLASS.as_bytes());
                }
            }
            t == FIELD && imports(f).any(|i| i.star && i.path == EVENT_CLASS.as_bytes())
        }
    }
}

/// Whether an argument evaluates to `TYPE_WINDOW_STATE_CHANGED` (32), as far as the source says.
fn is_window_state_changed(f: &KtFile, e: u32) -> bool {
    match f.tree.k(e) {
        K::IntConst => int_value(f.text(e)) == Some(32),
        K::Parenthesized => f.tree.first_child(e).is_some_and(|c| is_window_state_changed(f, c)),
        K::NameRef | K::DotQualified => {
            let name = if f.tree.k(e) == K::NameRef { e } else { qualified_parts(f, e).map_or(e, |(_, s)| s) };
            f.tree.k(name) == K::NameRef && is_field_reference(f, name) && (f.text(name) == FIELD || is_alias_of_field(f, f.text(name)))
        }
        _ => false,
    }
}

/// The value of a Kotlin `Int` literal (decimal, hex or binary; `_` allowed; no `L`/`u` suffix).
fn int_value(t: &[u8]) -> Option<u64> {
    let (digits, radix) = if let Some(h) = t.strip_prefix(b"0x").or_else(|| t.strip_prefix(b"0X")) {
        (h, 16)
    } else if let Some(b) = t.strip_prefix(b"0b").or_else(|| t.strip_prefix(b"0B")) {
        (b, 2)
    } else {
        (t, 10)
    };
    let mut v: u64 = 0;
    let mut any = false;
    for &c in digits {
        if c == b'_' {
            continue;
        }
        let d = (c as char).to_digit(radix)? as u64;
        v = v.checked_mul(radix as u64)?.checked_add(d)?;
        any = true;
    }
    any.then_some(v)
}

/// Whether a function of this name is declared around `at` (local or a member of an enclosing
/// class), which would be the one an unqualified call means.
fn declares_fun_around(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let mut cur = at;
    while let Some(p) = f.tree.parent_of(cur) {
        if matches!(f.tree.k(p), K::Block | K::ClassBody) && f.tree.children(p).any(|c| f.tree.k(c) == K::Fun && f.name(c) == Some(name)) {
            return true;
        }
        cur = p;
    }
    false
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}
