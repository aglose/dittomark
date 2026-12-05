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
//!
//! RecyclerView: for Kotlin lint's detector (measured with lint 9.6) comes down to this: in
//! `onBindViewHolder` of an adapter, once an `object : …` has been written, any later mention of the
//! position parameter, in it or after it, counts as the position escaping; a lambda, a local class
//! or a copy in a field does not. dittomark reports that for classes naming `RecyclerView.Adapter`
//! itself, and leaves a method that declares the parameter's name again, or mentions it inside
//! `with`, `apply` or `run`. A copy assigned to a `var` and used in the object is missed.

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

pub static FIXED_POSITION: RuleMeta = RuleMeta {
    id: "RecyclerView",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOTIFY_DATA_SET_CHANGED, &FIXED_POSITION];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "PendingBindings",
        "needs resolved references (a receiver resolving to a field named `dataBinder`) and lint's reachability analysis between calls",
    ),
];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun]
    }

    fn node(&self, f: &KtFile, call: u32, out: &mut Sink) {
        if f.tree.k(call) == K::Fun {
            fixed_position(f, call, out);
            return;
        }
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

/// `onBindViewHolder` that mentions its position after writing an `object : …`.
fn fixed_position(f: &KtFile, fun: u32, out: &mut Sink) {
    let tree = f.tree;
    if f.name(fun) != Some(b"onBindViewHolder") {
        return;
    }
    let Some(owner) = tree.parent_of(fun).filter(|&b| tree.k(b) == K::ClassBody).and_then(|b| tree.parent_of(b)) else { return };
    let literal = tree.parent_of(owner).is_some_and(|p| tree.k(p) == K::ObjectLiteral);
    if !matches!(tree.k(owner), K::Class | K::ObjectDeclaration) || literal || !extends_adapter(f, owner) {
        return;
    }
    let params: Vec<u32> = value_params(f, fun).collect();
    if !matches!(params.len(), 2 | 3) {
        return;
    }
    let (Some(holder), Some(position)) = (f.name(params[0]), f.name(params[1])) else { return };
    let mut object_written = false;
    let mut escapes = false;
    for n in tree.descendants(fun) {
        match tree.k(n) {
            K::ObjectLiteral => object_written = true,
            // The name declared again: which one a mention means is not followed.
            K::Property | K::ValueParameter | K::DestructuringEntry if n != params[1] && f.name(n) == Some(position) => return,
            K::NameRef if object_written && f.text(n) == position => escapes |= is_plain_reference(f, n, fun),
            _ => {}
        }
    }
    if escapes {
        let message = format!("Do not treat position as fixed; only use immediately and call `{}.getAdapterPosition()` to look it up later", String::from_utf8_lossy(holder));
        out.report(&FIXED_POSITION, params[1], f.span(params[1]).0, message);
    }
}

/// A name that stands for the enclosing function's parameter: not a member of something, nor
/// inside a lambda that may have a receiver.
fn is_plain_reference(f: &KtFile, name: u32, fun: u32) -> bool {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(name) {
        match tree.k(p) {
            K::DotQualified | K::SafeQualified if tree.first_child(p) != Some(name) => return false,
            K::ValueArgumentName | K::CallableRef => return false,
            _ => {}
        }
    }
    let mut cur = tree.parent_of(name);
    while let Some(c) = cur.filter(|&c| c != fun) {
        if tree.k(c) == K::Call && matches!(callee_name(f, c), Some(b"with" | b"apply" | b"run")) {
            return false;
        }
        cur = tree.parent_of(c);
    }
    true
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
