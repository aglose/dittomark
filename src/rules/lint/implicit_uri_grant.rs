//! lint's `ImplicitUriGrantDetector` (lint 9.6).
//!
//! Source: lint-checks 32.6.0 `com/android/tools/lint/checks/ImplicitUriGrantDetector.kt`
//! (ported from bytecode).
//! Issues:
//! - MissingExplicitUriGrant: Explicit URI grant flags required for Intent actions (kotlin-semantic)
//!
//! For each resolved `android.content.Intent` constructor call (but not the ones taking a
//! `Context` or an `Intent`) inside a method, an `EscapeCheckingDataFlowAnalyzer` walks the method
//! from the new `Intent`:
//! - the action is the constructor's first `String` argument, `setAction(..)` or `action = ..`;
//! - the payload is the key of `putExtra` / `putParcelableArrayListExtra`;
//! - `addFlags` / `setFlags` (`flags = ..`) with a constant collect the grant flags (a
//!   non-constant one, or both grants, makes it escape);
//! - `setClass`, `setPackage`, `setClassName`, `setComponent` (explicit intents) escape;
//! - passing it to `startActivity`, `startActivityForResult`, `startActivityIfNeeded`,
//!   `startActivityFromFragment`, `getActivity`, `createChooser`, or `launch` launches it; to an
//!   `Intent(..)` copy tracks the copy; to anything else (or storing / returning it) escapes.
//!
//! A launched, non-escaped intent with a send action (`SEND`, `SEND_MULTIPLE`) and an
//! `EXTRA_STREAM` payload missing `FLAG_GRANT_READ_URI_PERMISSION`, or a capture action
//! (`IMAGE_CAPTURE[_SECURE]`, `VIDEO_CAPTURE`, `MOTION_PHOTO_CAPTURE[_SECURE]`) and an
//! `EXTRA_OUTPUT` payload missing either grant, is reported at the constructor call.
//!
//! Anything greenlight cannot resolve or evaluate as lint would keeps it silent.

use super::dataflow::{self, DataFlowHandler, FlowState, VarId};
use super::file_ends_with::eval_const_string;
use super::types::Typed;
use crate::classpath::Const;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::{Qual, Val};
use crate::sem::{stub, ty, Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static MISSING_EXPLICIT_URI_GRANT: RuleMeta = RuleMeta {
    id: "MissingExplicitUriGrant",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_EXPLICIT_URI_GRANT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const INTENT: &str = "android.content.Intent";
const CONTEXT: &str = "android.content.Context";

const FLAG_GRANT_READ_URI_PERMISSION: i32 = 1;
const FLAG_GRANT_WRITE_URI_PERMISSION: i32 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        if callee_name(f, call).map(unquote) != Some(b"Intent") {
            return;
        }
        let Some(method) = dataflow::enclosing_method(f, call) else { return };
        // `Some(None)`: a constructor lint skips (`Context` / `Intent` parameter);
        // `Some(Some(arg))`: the first argument when the first parameter is a `String`.
        let ctor = cx.for_all_callees(call, |cx, callee| {
            if callee.sig.kind != SigKind::Ctor || &*callee.sig.owner != INTENT {
                return None;
            }
            let params = &callee.sig.params;
            if params.iter().any(|p| matches!(ty::fq_of(&p.ty), Some(CONTEXT | INTENT))) {
                return Some(None);
            }
            if params.iter().any(|p| ty::fq_of(&p.ty).is_none()) {
                return None;
            }
            let first_is_string = params.first().is_some_and(|p| matches!(ty::fq_of(&p.ty), Some("kotlin.String" | "java.lang.String")));
            if !first_is_string {
                return Some(Some(None));
            }
            let args = cx.arguments(call, callee)?;
            let a0 = args.iter().find(|&&(_, i)| i == 0).map(|&(e, _)| e)?;
            Some(Some(Some(a0)))
        });
        let Some(Some(action_arg)) = ctor else { return };

        let mut h = Handler::default();
        if let Some(a0) = action_arg {
            h.check_action(cx, a0);
        }
        let state = dataflow::analyze(cx, method, &[call], &mut h);
        if h.escaped || h.uncertain || state.failed_resolve || state.uncertain || !h.launch {
            return;
        }
        let send = h.send_action && h.send_payload;
        let capture = h.capture_action && h.capture_payload;
        if !send && !capture {
            return;
        }
        let missing_read = !h.read;
        let missing_write = !h.write && capture;
        if !missing_read && !missing_write {
            return;
        }
        let flags = match (missing_read, missing_write) {
            (true, true) => "`FLAG_GRANT_READ_URI_PERMISSION` and `FLAG_GRANT_WRITE_URI_PERMISSION`",
            (false, true) => "`FLAG_GRANT_WRITE_URI_PERMISSION`",
            _ => "`FLAG_GRANT_READ_URI_PERMISSION`",
        };
        let msg = format!(
            "This intent attaches a URI but is missing {flags}; the receiving app will not be granted access to the URI on Android 18 and higher"
        );
        out.report(&MISSING_EXPLICIT_URI_GRANT, call, call_with_qualifier_offset(f, call), msg);
    }
}

/// `JavaContext.getLocation` of a Kotlin constructor call: a call that is the selector of a
/// qualified expression (`android.content.Intent(..)`) starts at the qualifier.
fn call_with_qualifier_offset(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

fn unquote(b: &[u8]) -> &[u8] {
    b.strip_prefix(b"`").and_then(|b| b.strip_suffix(b"`")).unwrap_or(b)
}

const LAUNCH_METHODS: &[&[u8]] = &[
    b"startActivity",
    b"startActivityForResult",
    b"startActivityIfNeeded",
    b"startActivityFromFragment",
    b"getActivity",
    b"createChooser",
    b"launch",
];

/// lint's `ImplicitUriGrantDetector.IntentDataFlowAnalyzer`.
#[derive(Default)]
struct Handler {
    escaped: bool,
    /// greenlight could not tell what lint sees: stay silent.
    uncertain: bool,
    send_action: bool,
    capture_action: bool,
    send_payload: bool,
    capture_payload: bool,
    read: bool,
    write: bool,
    launch: bool,
}

impl Handler {
    fn check_action(&mut self, cx: &mut Typed, e: u32) {
        let Some(s) = eval_string(cx, e) else { return };
        match s.as_str() {
            "android.intent.action.SEND" | "android.intent.action.SEND_MULTIPLE" => self.send_action = true,
            "android.media.action.IMAGE_CAPTURE"
            | "android.media.action.IMAGE_CAPTURE_SECURE"
            | "android.media.action.MOTION_PHOTO_CAPTURE"
            | "android.media.action.MOTION_PHOTO_CAPTURE_SECURE"
            | "android.media.action.VIDEO_CAPTURE" => self.capture_action = true,
            _ => {}
        }
    }

    fn check_payload(&mut self, cx: &mut Typed, e: u32) {
        let Some(s) = eval_string(cx, e) else { return };
        match s.as_str() {
            "android.intent.extra.STREAM" => self.send_payload = true,
            "output" => self.capture_payload = true,
            _ => {}
        }
    }

    fn check_flag(&mut self, cx: &mut Typed, e: u32) {
        let Some(v) = eval_flags(cx, e, 0) else {
            self.escaped = true;
            return;
        };
        if v & FLAG_GRANT_READ_URI_PERMISSION != 0 {
            self.read = true;
        }
        if v & FLAG_GRANT_WRITE_URI_PERMISSION != 0 {
            self.write = true;
        }
        if self.read && self.write {
            self.escaped = true;
        }
    }

    /// lint's `receiver` for a call (or synthetic setter) named `name` on the tracked intent.
    fn on_method(&mut self, cx: &mut Typed, name: &[u8], first_arg: Option<u32>) {
        match name {
            b"putExtra" | b"putParcelableArrayListExtra" => {
                if let Some(a) = first_arg {
                    self.check_payload(cx, a);
                }
            }
            b"setAction" => {
                if let Some(a) = first_arg {
                    self.check_action(cx, a);
                }
            }
            b"addFlags" => match first_arg {
                Some(a) => self.check_flag(cx, a),
                None => self.escaped = true,
            },
            b"setFlags" => match first_arg {
                Some(a) => self.check_flag(cx, a),
                None => self.escaped = true,
            },
            b"setClass" | b"setPackage" | b"setClassName" | b"setComponent" => self.escaped = true,
            _ => {}
        }
    }
}

/// The setter UAST calls for a Kotlin assignment to the synthetic property `prop` of an `Intent`,
/// for the setters `IntentDataFlowAnalyzer.receiver` acts on.
fn setter_of(prop: &[u8]) -> Option<&'static [u8]> {
    Some(match prop {
        b"action" => b"setAction",
        b"flags" => b"setFlags",
        b"component" => b"setComponent",
        b"package" => b"setPackage",
        _ => return None,
    })
}

impl DataFlowHandler for Handler {
    fn receiver(&mut self, cx: &mut Typed, call: u32) {
        let f = cx.f;
        let Some(name) = callee_name(f, call).map(unquote) else { return };
        let first = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a));
        self.on_method(cx, name, first);
    }

    fn assignment(&mut self, cx: &mut Typed, bin: u32, lhs: u32, rhs: u32, st: &mut FlowState) {
        let f = cx.f;
        let lhs = psi::deparenthesize(f, lhs);
        let sel = match f.tree.k(lhs) {
            K::DotQualified | K::SafeQualified => {
                let Some((recv, sel)) = psi::qualified_parts(f, lhs) else { return };
                if f.tree.k(sel) != K::NameRef || setter_of(unquote(f.text(sel))).is_none() {
                    return;
                }
                if !st.is_tracked_expr(cx, recv) {
                    return;
                }
                sel
            }
            K::NameRef => {
                if setter_of(unquote(f.text(lhs))).is_none() {
                    return;
                }
                // Only inside a scope-function lambda whose `this` is the tracked intent.
                let mut lam = None;
                let mut p = f.tree.parent_of(lhs);
                while let Some(a) = p {
                    if f.tree.k(a) == K::Lambda && st.references.contains(&VarId::LambdaThis(a)) {
                        lam = Some(a);
                        break;
                    }
                    p = f.tree.parent_of(a);
                }
                let Some(lam) = lam else { return };
                // The tracked intent must be the innermost implicit receiver: then the name is
                // its synthetic property (Kotlin prefers it to anything declared outside the
                // lambda), unless a local of the lambda shadows it.
                let mut p = f.tree.parent_of(lhs);
                while let Some(a) = p {
                    if a == lam {
                        break;
                    }
                    let other_scope = match f.tree.k(a) {
                        K::Lambda => {
                            let sig = cx.sem.lambda_sig(a);
                            if sig.known && sig.recv.as_ref().and_then(ty::fq_of) == Some(INTENT) {
                                // Another (untracked) intent's property.
                                return;
                            }
                            !sig.known || sig.recv.is_some()
                        }
                        K::Fun | K::Class | K::ObjectDeclaration | K::ObjectLiteral => true,
                        _ => false,
                    };
                    if other_scope {
                        self.uncertain = true;
                        return;
                    }
                    p = f.tree.parent_of(a);
                }
                let sig = cx.sem.lambda_sig(lam);
                if !sig.known || sig.recv.as_ref().and_then(ty::fq_of) != Some(INTENT) {
                    self.uncertain = true;
                    return;
                }
                match cx.sem.resolve_value(lhs, f.text(lhs)) {
                    Val::Local(Local::Var(decl)) if is_inside(f, decl, lam) => return,
                    Val::Member(m) if &*m.sig.owner == INTENT => {}
                    Val::Unknown(_) => {}
                    _ => {
                        self.uncertain = true;
                        return;
                    }
                }
                lhs
            }
            _ => return,
        };
        if f.op_kind(bin) != T::Eq {
            self.uncertain = true;
            return;
        }
        let Some(setter) = setter_of(unquote(f.text(sel))) else { return };
        self.on_method(cx, setter, Some(rhs));
    }

    fn argument_tracks(&mut self, cx: &mut Typed, call: u32, _arg: u32) -> bool {
        let f = cx.f;
        let Some(name) = callee_name(f, call).map(unquote) else { return false };
        if name != b"Intent" {
            return false;
        }
        match cx.for_all_callees(call, |_, callee| Some(callee.sig.kind == SigKind::Ctor && &*callee.sig.owner == INTENT)) {
            Some(b) => b,
            None => {
                self.uncertain = true;
                false
            }
        }
    }

    fn argument(&mut self, cx: &mut Typed, call: u32, _arg: u32) {
        let name = callee_name(cx.f, call).map(unquote);
        if name.is_some_and(|n| LAUNCH_METHODS.contains(&n)) {
            self.launch = true;
            return;
        }
        self.escaped = true;
    }

    fn field(&mut self, _cx: &mut Typed, _expr: u32) {
        self.escaped = true;
    }

    fn returns(&mut self, _cx: &mut Typed, _ret: u32) {
        self.escaped = true;
    }

    fn array(&mut self, _cx: &mut Typed, _array_access: u32) {
        self.escaped = true;
    }
}

/// A constant `String` (`ConstantEvaluator.evaluateString`), as far as greenlight surely agrees:
/// what `eval_const_string` finds, and statically imported library constants.
fn eval_string(cx: &mut Typed, e: u32) -> Option<String> {
    let f = cx.f;
    let d = psi::deparenthesize(f, e);
    if f.tree.k(d) == K::NameRef {
        let lib = match cx.sem.resolve_value(d, f.text(d)) {
            Val::Member(m) if m.sig.decl.is_none() => Some((m.sig.owner.clone(), m.sig.name.clone())),
            Val::Top(sigs) if sigs.len() == 1 && sigs[0].decl.is_none() => Some((sigs[0].owner.clone(), sigs[0].name.clone())),
            _ => None,
        };
        if let Some((owner, name)) = lib {
            return lib_string_const(cx, &owner, &name);
        }
    }
    eval_const_string(cx, e, 0)
}

fn lib_string_const(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<String> {
    let lin = cx.sem.lin(owner_fq);
    for t in lin.items.iter() {
        let Some(fq) = ty::fq_of(t) else { continue };
        if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
            for m in ca.members.iter().flatten() {
                if &*m.name == name {
                    if let Some(Const::Str(s)) = &m.constant {
                        return Some(s.to_string());
                    }
                }
            }
        }
    }
    None
}

/// A constant `Int` flags expression, where lint's `ConstantEvaluator` surely finds the same:
/// literals, bit/arithmetic operators, library `static final` constants, `const val`s, and local
/// `val`s with such an initializer. Anything else is `None`.
fn eval_flags(cx: &mut Typed, e: u32, depth: u8) -> Option<i32> {
    if depth > 12 {
        return None;
    }
    let f = cx.f;
    let e = psi::deparenthesize(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_int(f.text_str(e)),
        K::Binary => {
            let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (l, r) = (kids.next()?, kids.next()?);
            let a = eval_flags(cx, l, depth + 1)?;
            let b = eval_flags(cx, r, depth + 1)?;
            Some(match f.op_text(e) {
                b"or" => a | b,
                b"and" => a & b,
                b"xor" => a ^ b,
                b"+" => a.wrapping_add(b),
                _ => return None,
            })
        }
        K::DotQualified => {
            let (recv, sel) = psi::qualified_parts(f, e)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let Qual::Class(fq) = cx.sem.qualifier(recv) else { return None };
            lib_int_const(cx, &fq, f.text_str(sel).trim_matches('`'))
        }
        K::NameRef => match cx.sem.resolve_value(e, f.text(e)) {
            Val::Local(Local::Var(node)) if f.tree.k(node) == K::Property && f.own_token(node, T::Val).is_some() => {
                eval_flags(cx, psi::initializer(f, node)?, depth + 1)
            }
            Val::Member(m) if m.sig.decl.is_none() => lib_int_const(cx, &m.sig.owner, &m.sig.name),
            Val::Member(m) if m.sig.flags & stub::flag::CONST != 0 => {
                let id = m.sig.decl?;
                if cx.sem.w.file_index(cx.sem.fs.file) != Some(id.0) {
                    return None;
                }
                let node = cx.sem.w.decl(id).node;
                eval_flags(cx, psi::initializer(f, node)?, depth + 1)
            }
            Val::Top(sigs) if sigs.len() == 1 && sigs[0].flags & stub::flag::CONST != 0 => {
                let id = sigs[0].decl?;
                if cx.sem.w.file_index(cx.sem.fs.file) != Some(id.0) {
                    return None;
                }
                let node = cx.sem.w.decl(id).node;
                eval_flags(cx, psi::initializer(f, node)?, depth + 1)
            }
            _ => None,
        },
        _ => None,
    }
}

fn lib_int_const(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<i32> {
    let lin = cx.sem.lin(owner_fq);
    for t in lin.items.iter() {
        let Some(fq) = ty::fq_of(t) else { continue };
        if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
            for m in ca.members.iter().flatten() {
                if &*m.name == name {
                    if let Some(Const::Int(v)) = m.constant {
                        return i32::try_from(v).ok();
                    }
                }
            }
        }
    }
    None
}

fn parse_int(raw: &str) -> Option<i32> {
    let raw = raw.trim();
    if raw.ends_with(['L', 'l', 'U', 'u']) {
        return None;
    }
    let clean = raw.replace('_', "");
    let v = if let Some(h) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if let Some(b) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        i64::from_str_radix(b, 2).ok()?
    } else {
        clean.parse::<i64>().ok()?
    };
    i32::try_from(v).ok()
}

fn is_inside(f: &KtFile, n: u32, ancestor: u32) -> bool {
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        if a == ancestor {
            return true;
        }
        p = f.tree.parent_of(a);
    }
    false
}
