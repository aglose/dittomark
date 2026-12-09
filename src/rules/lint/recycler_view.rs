//! lint's `RecyclerViewDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RecyclerViewDetector.kt`.
//! Issues:
//! - NotifyDataSetChanged: Invalidating All RecyclerView Data (kotlin-syntactic)
//! - PendingBindings: Missing Pending Bindings (kotlin-semantic)
//! - RecyclerView: RecyclerView Problems (kotlin-syntactic)
//!
//! Kotlin only (greenlight does not parse Java). NotifyDataSetChanged is ported for the calls whose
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
//! or a copy in a field does not. greenlight reports that for classes naming `RecyclerView.Adapter`
//! itself, and leaves a method that declares the parameter's name again, or mentions it inside
//! `with`, `apply` or `run`. A copy assigned to a `var` and used in the object is missed.
//!
//! PendingBindings: in `onBindViewHolder` (2 or 3 parameters) of any `RecyclerView.Adapter`
//! subclass, collects method calls whose explicit receiver resolves to a JVM field named
//! `dataBinder` (a Java library field or a Kotlin class-body `@JvmField` property), groups
//! non-`executePendingBindings()` calls by their enclosing statement parent (keeping the last in
//! each block), and reports any call from which a matching `executePendingBindings()` on the same
//! field is not reachable via `CutPasteDetector.isReachableFrom`.

use crate::classpath::CallableKind;
use crate::rules::lint::bidirectional_text::uast_times;
use crate::rules::lint::deprecated_since_api::qualified_call_offset;
use crate::rules::lint::types::Typed;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::{ty, Sig, SigKind};
use std::collections::HashMap;
use std::path::PathBuf;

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

pub static PENDING_BINDINGS: RuleMeta = RuleMeta {
    id: "PendingBindings",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&NOTIFY_DATA_SET_CHANGED, &FIXED_POSITION, &PENDING_BINDINGS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const ADAPTER_ANDROIDX: &str = "androidx.recyclerview.widget.RecyclerView.Adapter";
const ADAPTER_SUPPORT: &str = "android.support.v7.widget.RecyclerView.Adapter";

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun]
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&PENDING_BINDINGS) {
            return;
        }
        check_pending_bindings_file(cx, out);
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

// --- PendingBindings (RecyclerViewDetector.checkDataBinders) -----------------------------------

fn unquote(b: &[u8]) -> &[u8] {
    if b.len() >= 2 && b[0] == b'`' && b[b.len() - 1] == b'`' {
        &b[1..b.len() - 1]
    } else {
        b
    }
}

fn check_pending_bindings_file(cx: &mut Typed, out: &mut Sink) {
    let mut adapter_nodes: Vec<u32> = Vec::new();
    for d in &cx.sem.fs.decls {
        if !matches!(d.kind, DeclKind::Class | DeclKind::Object | DeclKind::Companion) || d.fq.is_empty() {
            continue;
        }
        let lin = cx.sem.lin(&d.fq);
        if lin.items.iter().any(|t| matches!(ty::fq_of(t), Some(ADAPTER_ANDROIDX | ADAPTER_SUPPORT))) {
            adapter_nodes.push(d.node);
        }
    }
    for owner in adapter_nodes {
        let Some(body) = cx.f.tree.child(owner, K::ClassBody) else { continue };
        let funs: Vec<u32> = cx
            .f
            .tree
            .children(body)
            .filter(|&c| {
                cx.f.tree.k(c) == K::Fun
                    && cx.f.name(c).map(unquote) == Some(b"onBindViewHolder")
                    && matches!(value_params(cx.f, c).count(), 2 | 3)
            })
            .collect();
        for fun in funs {
            check_pending_bindings_method(cx, fun, out);
        }
    }
}

struct BinderCall {
    call: u32,
    recv: u32,
    field_owner: Box<str>,
}

fn check_pending_bindings_method(cx: &mut Typed, fun: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let mut execute_calls: Vec<BinderCall> = Vec::new();
    let mut other_calls: Vec<BinderCall> = Vec::new();

    for n in tree.descendants(fun) {
        if tree.k(n) != K::Call {
            continue;
        }
        // Only calls with an explicit receiver (`recv.foo()` / `recv?.foo()`).
        let Some(parent) = tree.parent_of(n) else { continue };
        if !matches!(tree.k(parent), K::DotQualified | K::SafeQualified) || tree.last_child(parent) != Some(n) {
            continue;
        }
        let Some(recv) = tree.first_child(parent).filter(|&r| r != n) else { continue };
        let Some(field_owner) = data_binder_field_owner(cx, recv) else { continue };
        let entry = BinderCall { call: n, recv, field_owner };
        if callee_name(f, n).map(unquote) == Some(b"executePendingBindings") {
            execute_calls.push(entry);
        } else {
            other_calls.push(entry);
        }
    }

    if other_calls.is_empty() {
        return;
    }

    // Group non-`executePendingBindings` calls by the parent of their enclosing qualified
    // expression (matching `map[call.getParentOfType<UExpression>(true).uastParent] = call`),
    // keeping the last call in each enclosing block/parent.
    let mut by_parent: HashMap<u32, usize> = HashMap::new();
    for (idx, bc) in other_calls.iter().enumerate() {
        let Some(qual) = tree.parent_of(bc.call) else { continue };
        let Some(stmt_parent) = tree.parent_of(qual) else { continue };
        by_parent.insert(stmt_parent, idx);
    }

    let mut chosen: Vec<usize> = by_parent.into_values().collect();
    chosen.sort_unstable();

    for idx in chosen {
        let bc = &other_calls[idx];
        let reachable = execute_calls
            .iter()
            .any(|exec| exec.field_owner == bc.field_owner && is_reachable_from(f, fun, bc.call, exec.call));
        if !reachable {
            let recv_src = f.text_str(bc.recv);
            let msg = format!(
                "You must call `{recv_src}.executePendingBindings()` before the `onBind` method exits, otherwise, the DataBinding library will update the UI in the next animation frame causing a delayed update & potential jumps if the item resizes."
            );
            out.report(&PENDING_BINDINGS, bc.call, qualified_call_offset(f, bc.call), msg);
        }
    }
}

/// Reproduces `RecyclerViewDetector.Companion.getDataBinderReference(receiver)`:
/// returns the owning class FQN if `recv` is a `UReferenceExpression` resolving to a JVM
/// `PsiField` named `"dataBinder"` (a Java library field or a Kotlin class-body `@JvmField`
/// property; plain Kotlin properties without `@JvmField` and primary-constructor `@JvmField`
/// parameters do not resolve as `PsiField` in UAST).
fn data_binder_field_owner(cx: &mut Typed, recv: u32) -> Option<Box<str>> {
    let f = cx.f;
    let tree = f.tree;
    match tree.k(recv) {
        K::NameRef => {
            if unquote(f.text(recv)) != b"dataBinder" {
                return None;
            }
            let Val::Member(m) = cx.sem.resolve_value(recv, b"dataBinder") else {
                return None;
            };
            if m.sig.kind != SigKind::Prop || m.sig.recv.is_some() {
                return None;
            }
            is_psi_field_data_binder(cx, &m.sig).then(|| m.sig.owner.clone())
        }
        K::DotQualified | K::SafeQualified => {
            let sel = tree.last_child(recv)?;
            if tree.k(sel) != K::NameRef || unquote(f.text(sel)) != b"dataBinder" {
                return None;
            }
            let qual_recv = tree.first_child(recv).filter(|&r| r != sel)?;
            let owner_ty = cx.sem.type_of(qual_recv);
            let (mems, _) = cx.sem.members(&owner_ty, "dataBinder");
            let m = mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none())?;
            is_psi_field_data_binder(cx, &m.sig).then(|| m.sig.owner.clone())
        }
        _ => None,
    }
}

fn is_psi_field_data_binder(cx: &mut Typed, sig: &Sig) -> bool {
    if let Some(id) = sig.decl {
        let decl = &cx.sem.w.files[id.0 as usize].decls[id.1 as usize];
        if decl.flags & flag::CTOR_PROP != 0 {
            return false;
        }
        return cx.written_annotations(id).iter().any(|a| matches!(a.as_ref(), "JvmField" | "kotlin.jvm.JvmField"));
    }
    if let Some(cls) = cx.sem.w.cp.class(&sig.owner) {
        if cls.members.iter().any(|m| m.kind == CallableKind::JavaField && m.name.as_ref() == "dataBinder") {
            return true;
        }
        if let Some(anns) = cx.own_method_anns(sig) {
            return anns.iter().any(|a| a.fq.as_ref() == "kotlin.jvm.JvmField");
        }
    }
    false
}

/// Port of `CutPasteDetector.isReachableFrom(method, from, target)`.
fn is_reachable_from(f: &KtFile, method: u32, from: u32, target: u32) -> bool {
    let mut v = ReachabilityVisitor {
        f,
        from,
        target,
        from_reached: false,
        target_reachable: false,
        finished: false,
        breaked: None,
        continued: None,
    };
    v.visit(method);
    v.target_reachable
}

struct ReachabilityVisitor<'a> {
    f: &'a KtFile<'a>,
    from: u32,
    target: u32,
    from_reached: bool,
    target_reachable: bool,
    finished: bool,
    breaked: Option<u32>,
    continued: Option<u32>,
}

impl ReachabilityVisitor<'_> {
    fn visit(&mut self, node: u32) {
        let tree = self.f.tree;
        if self.finished || self.breaked.is_some() || self.continued.is_some() {
            return;
        }
        if node == self.from {
            self.from_reached = true;
        }
        if node == self.target {
            self.finished = true;
            if self.from_reached {
                self.target_reachable = true;
            }
            return;
        }
        if self.from_reached {
            match tree.k(node) {
                K::Return => {
                    self.finished = true;
                }
                K::Break => {
                    self.breaked = self.jump_target(node);
                }
                K::Continue => {
                    if let Some(lp) = self.jump_target(node) {
                        if is_descendant(tree, self.target, lp) {
                            self.target_reachable = true;
                            self.finished = true;
                        } else {
                            self.continued = Some(lp);
                        }
                    }
                }
                _ => {
                    if is_descendant(tree, self.target, node) {
                        self.target_reachable = true;
                        self.finished = true;
                    }
                }
            }
            return;
        }
        match tree.k(node) {
            K::If => {
                if let Some(cond) = tree.child(node, K::Condition) {
                    self.visit(cond);
                }
                let was = self.from_reached;
                if let Some(then_br) = tree.child(node, K::Then) {
                    self.visit(then_br);
                }
                if let Some(else_br) = tree.child(node, K::Else) {
                    if was == self.from_reached {
                        self.visit(else_br);
                    }
                }
            }
            K::For | K::While | K::DoWhile => {
                for c in tree.children(node) {
                    if tree.k(c) != K::Body {
                        self.visit(c);
                    }
                }
                let was = self.from_reached;
                if let Some(body) = tree.child(node, K::Body) {
                    self.visit(body);
                }
                if was != self.from_reached && is_descendant(tree, self.target, node) {
                    self.target_reachable = true;
                    self.finished = true;
                }
            }
            K::When => {
                for c in tree.children(node) {
                    if tree.k(c) != K::WhenEntry {
                        self.visit(c);
                    }
                }
                let was = self.from_reached;
                for entry in tree.children(node).filter(|&c| tree.k(c) == K::WhenEntry) {
                    if was == self.from_reached {
                        self.visit(entry);
                    }
                }
            }
            _ => {
                for c in tree.children(node) {
                    self.visit(c);
                }
            }
        }
        if self.breaked == Some(node) {
            self.breaked = None;
        } else if self.continued == Some(node) {
            self.continued = None;
        }
    }

    fn jump_target(&self, jump: u32) -> Option<u32> {
        let tree = self.f.tree;
        let label = tree
            .child(jump, K::LabelQualifier)
            .map(|l| self.f.text(l).strip_prefix(b"@").unwrap_or(self.f.text(l)));
        let mut cur = tree.parent_of(jump);
        while let Some(c) = cur {
            if let Some(want) = label {
                if tree.k(c) == K::Labeled {
                    let got = tree
                        .child(c, K::LabelQualifier)
                        .map(|l| self.f.text(l).strip_suffix(b"@").unwrap_or(self.f.text(l)));
                    if got == Some(want) {
                        return tree.children(c).find(|&ch| tree.k(ch) != K::LabelQualifier);
                    }
                }
            } else if matches!(tree.k(c), K::For | K::While | K::DoWhile) {
                return Some(c);
            }
            cur = tree.parent_of(c);
        }
        None
    }
}

fn is_descendant(tree: &crate::kotlin::Tree, node: u32, ancestor: u32) -> bool {
    let mut cur = Some(node);
    while let Some(c) = cur {
        if c == ancestor {
            return true;
        }
        cur = tree.parent_of(c);
    }
    false
}
