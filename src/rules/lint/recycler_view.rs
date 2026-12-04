//! lint's `RecyclerViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RecyclerViewDetector.kt`.
//! Issues:
//! - NotifyDataSetChanged: Invalidating All RecyclerView Data (kotlin-semantic)
//! - PendingBindings: Missing Pending Bindings (kotlin-semantic)
//! - RecyclerView: RecyclerView Problems (kotlin-syntactic)
//!
//! Kotlin only (dittomark does not parse Java). NotifyDataSetChanged is ported for the calls whose
//! target the source shows: `notifyDataSetChanged()` (or `this.notifyDataSetChanged()`) written
//! in the body of a class or object whose supertype list names `RecyclerView.Adapter` itself
//! (androidx or support library), with no nested class, object, extension function or lambda
//! with a likely receiver (`with`, `apply`, `run`) in between. A call on another receiver
//! (`adapter.notifyDataSetChanged()`), or in a class that extends `RecyclerView.Adapter`
//! through another class (`ListAdapter`, a base adapter), needs the receiver's type or the class
//! hierarchy, and is not reported; nor is a call in an `inner` class of the adapter. A local
//! function of that name declared before the call is what it calls. UAST visits some calls twice
//! (an `init` block of a class whose constructor parameters all have defaults), and lint reports
//! each visit ([`uast_times`]).

use crate::rules::lint::bidirectional_text::uast_times;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static NOTIFY_DATA_SET_CHANGED: RuleMeta = RuleMeta {
    id: "NotifyDataSetChanged",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOTIFY_DATA_SET_CHANGED];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "PendingBindings",
        "needs resolved references (a receiver resolving to a field named `dataBinder`) and lint's reachability analysis between calls",
    ),
    (
        "RecyclerView",
        "needs the class hierarchy (adapters extending `RecyclerView.Adapter` through `ListAdapter` or a base class) and resolved variable identity, which lint's UAST matching applies to Kotlin only in some forms (a plain `field = position` is not caught)",
    ),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, call: u32, out: &mut Sink) {
        if callee_name(f, call) != Some(b"notifyDataSetChanged") {
            return;
        }
        // The method itself takes no arguments.
        if value_args(f, call).next().is_some() || f.tree.child(call, K::LambdaArgument).is_some() {
            return;
        }
        // Unqualified, or on `this`: the receiver is the enclosing class.
        let mut at = f.span(call).0;
        let mut cur = f.tree.parent_of(call);
        if let Some(p) = cur {
            if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) {
                match qualified_parts(f, p) {
                    Some((r, s)) if s == call => {
                        if f.tree.k(r) != K::This || f.tree.first_child(r).is_some() {
                            return;
                        }
                        at = f.span(p).0;
                        cur = f.tree.parent_of(p);
                    }
                    _ => {}
                }
            }
        }
        let mut child = call;
        while let Some(c) = cur {
            match f.tree.k(c) {
                // `fun notifyDataSetChanged()` declared earlier in an enclosing block.
                K::Block => {
                    if f.tree.children(c).take_while(|&s| s != child).any(|s| f.tree.k(s) == K::Fun && f.name(s) == Some(b"notifyDataSetChanged")) {
                        return;
                    }
                }
                K::ClassBody => {
                    let Some(owner) = f.tree.parent_of(c) else { return };
                    // Measured: lint 9.6 does not report in an object literal extending the
                    // adapter (the anonymous class is not found to be a subclass).
                    let literal = f.tree.parent_of(owner).map_or(false, |p| f.tree.k(p) == K::ObjectLiteral);
                    if matches!(f.tree.k(owner), K::Class | K::ObjectDeclaration) && !literal && extends_adapter(f, owner) {
                        for _ in 0..uast_times(f, call) {
                            out.report(
                                &NOTIFY_DATA_SET_CHANGED,
                                call,
                                at,
                                "It will always be more efficient to use more specific change events if you can. Rely on `notifyDataSetChanged` as a last resort.",
                            );
                        }
                    }
                    return;
                }
                K::Fun if receiver_type(f, c).is_some() => return,
                K::Lambda => {
                    // A lambda passed to a scope function with a receiver.
                    let call_of = f.tree.parent_of(c).and_then(|a| match f.tree.k(a) {
                        K::LambdaArgument => f.tree.parent_of(a),
                        K::ValueArgument => f.tree.parent_of(a).and_then(|l| f.tree.parent_of(l)),
                        _ => None,
                    });
                    if let Some(outer) = call_of {
                        if f.tree.k(outer) != K::Call || matches!(callee_name(f, outer), Some(b"with") | Some(b"apply") | Some(b"run")) {
                            return;
                        }
                    }
                }
                K::Class | K::ObjectDeclaration | K::File => return,
                _ => {}
            }
            child = c;
            cur = f.tree.parent_of(c);
        }
    }
}

/// Whether the class or object names `RecyclerView.Adapter` in its supertype list.
fn extends_adapter(f: &KtFile, owner: u32) -> bool {
    let Some(list) = f.tree.child(owner, K::SuperTypeList) else { return false };
    for entry in f.tree.children(list) {
        let Some(t) = f.tree.child(entry, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { continue };
        // The type's name without its type arguments.
        let text = f.text(t);
        let name = match text.iter().position(|&b| b == b'<') {
            Some(i) => &text[..i],
            None => text,
        };
        let name: Vec<u8> = name.iter().copied().filter(|b| !b.is_ascii_whitespace()).collect();
        let hit = match name.as_slice() {
            b"RecyclerView.Adapter" => {
                refers_to(f, b"RecyclerView", "androidx.recyclerview.widget.RecyclerView")
                    || refers_to(f, b"RecyclerView", "android.support.v7.widget.RecyclerView")
            }
            b"Adapter" => {
                refers_to(f, b"Adapter", "androidx.recyclerview.widget.RecyclerView.Adapter")
                    || refers_to(f, b"Adapter", "android.support.v7.widget.RecyclerView.Adapter")
            }
            b"androidx.recyclerview.widget.RecyclerView.Adapter" | b"android.support.v7.widget.RecyclerView.Adapter" => true,
            _ => false,
        };
        if hit {
            return true;
        }
    }
    false
}
