//! lint's `ThreadPriorityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ThreadPriorityDetector.kt`.
//! Issues:
//! - ThreadPriorityConfusion: Thread Priority Integer Confusion (kotlin-syntactic)
//!
//! What lint resolves, lintel decides from the source, for Kotlin:
//!
//! - `HandlerThread.MIN_PRIORITY` / `NORM_PRIORITY` / `MAX_PRIORITY` (`HandlerThread` being
//!   `android.os.HandlerThread`), or the bare name inside a class that names `HandlerThread` as
//!   its superclass, or imported from `android.os.HandlerThread` (explicitly or by `*`): reported
//!   at the (qualified) reference. Import directives themselves are not references for lint.
//! - `Process.setThreadPriority(p)` / `(tid, p)` and `HandlerThread(name, p)` (also as a
//!   superclass constructor call): `p` is a `Thread` constant (`Thread.X`, or a bare `X` inside a
//!   class extending `Thread` or imported from `java.lang.Thread`), or a constant `Int` outside
//!   -20..19.
//! - `Thread.setPriority(p)`, also as the property assignment `priority = p`, on a receiver whose
//!   type the source spells out: `Thread.currentThread()`, `Thread(…)`, `HandlerThread(…)`, and
//!   `this` or the implicit receiver inside a class that names `Thread` or `HandlerThread` as its
//!   superclass or an extension function on one of them: `p` is an `android.os.Process`
//!   constant, or a constant `Int` outside 1..10.
//!
//! Lint's own quirks kept: a named argument (`setThreadPriority(priority = 25)`) is not checked
//! (lint's `getArgumentForParameter` finds none); the message names the class a bare constant was
//! found through (`MyHandlerThread.MAX_PRIORITY`).
//!
//! Not decided here (no finding where lint may have one): receivers whose type is not spelled out
//! (`t.priority = 11` for a `t: Thread`), an implicit receiver inside a lambda (which may have a
//! receiver of its own) or in a class that extends `Thread` through another project class,
//! arguments lint follows through local variables or `const val`s, and constants other than
//! literals and their arithmetic (`25L.toInt()`, `Process.FIRST_APPLICATION_UID`).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static THREAD_PRIORITY_CONFUSION: RuleMeta = RuleMeta {
    id: "ThreadPriorityConfusion",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&THREAD_PRIORITY_CONFUSION];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const HANDLER_THREAD: &str = "android.os.HandlerThread";
const PROCESS: &str = "android.os.Process";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::NameRef, K::Call, K::SuperTypeCallEntry, K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::NameRef => reference(f, n, out),
            K::Call => call(f, n, out),
            K::SuperTypeCallEntry => {
                let Some(ut) = f.tree.child(n, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return };
                if is_handler_thread_type(f, ut) {
                    handler_thread_args(f, n, out);
                }
            }
            K::Binary => assignment(f, n, out),
            _ => {}
        }
    }
}

fn priority_value(name: &[u8]) -> Option<i32> {
    match name {
        b"MIN_PRIORITY" => Some(1),
        b"NORM_PRIORITY" => Some(5),
        b"MAX_PRIORITY" => Some(10),
        _ => None,
    }
}

// --- names --------------------------------------------------------------------------------------

/// `refers_to`, except that a class imported under an alias is not also visible under its own
/// name through a `*` import or its package (the compiler hides it).
fn names(f: &KtFile, simple: &[u8], fq: &str) -> bool {
    if !refers_to(f, simple, fq) {
        return false;
    }
    if imported(f, simple).is_some() {
        return true;
    }
    !imports(f).any(|i| !i.star && i.alias.is_some() && i.path == fq.as_bytes())
}

/// Whether an expression is the dotted name `fq` written out (each part a plain name).
fn is_dotted(f: &KtFile, n: u32, fq: &[u8]) -> bool {
    match f.tree.k(n) {
        K::NameRef => f.text(n) == fq,
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, n) else { return false };
            if f.tree.k(sel) != K::NameRef {
                return false;
            }
            let last = f.text(sel);
            fq.len() > last.len() + 1
                && fq.ends_with(last)
                && fq[fq.len() - last.len() - 1] == b'.'
                && is_dotted(f, recv, &fq[..fq.len() - last.len() - 1])
        }
        _ => false,
    }
}

/// An expression naming a class: its simple name (by imports) or its qualified name.
fn names_class(f: &KtFile, n: u32, fq: &str) -> bool {
    match f.tree.k(n) {
        K::NameRef => names(f, f.text(n), fq),
        K::DotQualified => is_dotted(f, n, fq.as_bytes()),
        _ => false,
    }
}

/// `Thread`, which Kotlin imports by default from `java.lang`, or `java.lang.Thread`.
fn is_thread_class(f: &KtFile, n: u32) -> bool {
    match f.tree.k(n) {
        K::NameRef => f.text(n) == b"Thread" && matches!(imported(f, b"Thread"), None | Some(b"java.lang.Thread")),
        K::DotQualified => is_dotted(f, n, b"java.lang.Thread"),
        _ => false,
    }
}

/// A user type naming `HandlerThread`.
fn is_handler_thread_type(f: &KtFile, ut: u32) -> bool {
    match f.tree.child(ut, K::UserType) {
        None => f.tree.child(ut, K::NameRef).is_some_and(|n| names(f, f.text(n), HANDLER_THREAD)),
        Some(_) => user_type_is(f, ut, HANDLER_THREAD.as_bytes()),
    }
}

/// A user type naming `Thread` (`java.lang.Thread`).
fn is_thread_type(f: &KtFile, ut: u32) -> bool {
    match f.tree.child(ut, K::UserType) {
        None => f.tree.child(ut, K::NameRef).is_some_and(|n| {
            f.text(n) == b"Thread" && matches!(imported(f, b"Thread"), None | Some(b"java.lang.Thread"))
        }),
        Some(_) => user_type_is(f, ut, b"java.lang.Thread"),
    }
}

fn user_type_is(f: &KtFile, ut: u32, fq: &[u8]) -> bool {
    let Some(last) = f.tree.child(ut, K::NameRef) else { return false };
    let name = f.text(last);
    if !(fq.len() > name.len() + 1 && fq.ends_with(name) && fq[fq.len() - name.len() - 1] == b'.') {
        return false;
    }
    let rest = &fq[..fq.len() - name.len() - 1];
    match f.tree.child(ut, K::UserType) {
        Some(q) => user_type_is_path(f, q, rest),
        None => false,
    }
}

fn user_type_is_path(f: &KtFile, ut: u32, fq: &[u8]) -> bool {
    let Some(last) = f.tree.child(ut, K::NameRef) else { return false };
    let name = f.text(last);
    match f.tree.child(ut, K::UserType) {
        None => name == fq,
        Some(q) => {
            fq.len() > name.len() + 1
                && fq.ends_with(name)
                && fq[fq.len() - name.len() - 1] == b'.'
                && user_type_is_path(f, q, &fq[..fq.len() - name.len() - 1])
        }
    }
}

/// The nearest class or object around a node (lint's `getContainingUClass`).
fn containing_class(f: &KtFile, n: u32) -> Option<u32> {
    f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration])
}

/// Whether a class names one of its superclasses by a user type that `test` accepts.
fn class_extends(f: &KtFile, class: u32, test: impl Fn(&KtFile, u32) -> bool) -> bool {
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|e| {
        f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)).is_some_and(|ut| test(f, ut))
    })
}

/// Whether the implicit receiver at a node is a `Thread` by the source: the nearest class names
/// `Thread` or `HandlerThread` as its superclass, or the nearest extension function is on one of
/// them. Not decided (false) across a lambda, which may bring a receiver of its own.
fn implicit_receiver_is_thread(f: &KtFile, n: u32) -> bool {
    let mut cur = n;
    while let Some(p) = f.tree.parent_of(cur) {
        cur = p;
        match f.tree.k(cur) {
            K::Class | K::ObjectDeclaration => return extends_thread(f, cur),
            K::Lambda | K::File => return false,
            K::Fun => {
                if let Some(t) = receiver_type(f, cur) {
                    let ut = if f.tree.k(t) == K::UserType { Some(t) } else { f.tree.child(t, K::UserType) };
                    return ut.is_some_and(|ut| is_thread_type(f, ut) || is_handler_thread_type(f, ut));
                }
            }
            _ => {}
        }
    }
    false
}

fn extends_thread(f: &KtFile, class: u32) -> bool {
    class_extends(f, class, |f, ut| is_thread_type(f, ut) || is_handler_thread_type(f, ut))
}

// --- HandlerThread.X_PRIORITY ---------------------------------------------------------------------

/// If a reference to `MIN/NORM/MAX_PRIORITY` is one lint calls a `HandlerThread` priority: the
/// node it reports (the qualified expression, else the name) and the class name it gives.
fn handler_thread_reference<'a>(f: &KtFile<'a>, n: u32) -> Option<(u32, &'a [u8])> {
    let name = f.text(n);
    priority_value(name)?;
    let parent = f.tree.parent_of(n)?;
    match f.tree.k(parent) {
        K::DotQualified if f.tree.first_child(parent) != Some(n) => {
            let recv = f.tree.first_child(parent)?;
            if names_class(f, recv, HANDLER_THREAD) {
                Some((parent, b"HandlerThread"))
            } else {
                None
            }
        }
        K::ImportDirective | K::PackageDirective | K::UserType | K::Call => None,
        K::DotQualified | K::SafeQualified if f.tree.first_child(parent) == Some(n) => unqualified_handler_thread(f, n, name),
        _ => {
            if f.tree.ancestor(n, &[K::ImportDirective, K::PackageDirective]).is_some() {
                return None;
            }
            unqualified_handler_thread(f, n, name)
        }
    }
}

fn unqualified_handler_thread<'a>(f: &KtFile<'a>, n: u32, name: &[u8]) -> Option<(u32, &'a [u8])> {
    if let Some(class) = containing_class(f, n) {
        if class_extends(f, class, is_handler_thread_type) {
            return Some((n, f.name(class).unwrap_or(b"HandlerThread")));
        }
    }
    let ok = imports(f).any(|i| {
        if i.star {
            i.path == HANDLER_THREAD.as_bytes()
        } else {
            i.alias.is_none()
                && i.last() == name
                && i.path.len() == HANDLER_THREAD.len() + 1 + name.len()
                && i.path.starts_with(HANDLER_THREAD.as_bytes())
        }
    });
    if ok {
        Some((n, b"HandlerThread"))
    } else {
        None
    }
}

fn reference(f: &KtFile, n: u32, out: &mut Sink) {
    let name = f.text(n);
    let Some(value) = priority_value(name) else { return };
    let Some((target, class)) = handler_thread_reference(f, n) else { return };
    let class = String::from_utf8_lossy(class);
    let field = String::from_utf8_lossy(name);
    out.report(
        &THREAD_PRIORITY_CONFUSION,
        target,
        f.span(target).0,
        format!("Do not use `{class}.{field}`; `HandlerThread` uses `android.os.Process` thread priorities (such as `Process.THREAD_PRIORITY_DEFAULT`), but inherits `{field}` ({value}) from `java.lang.Thread`"),
    );
}

// --- calls ----------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Scale {
    /// `Process.setThreadPriority` and the `HandlerThread` constructor: -20..19.
    Process(&'static str),
    /// `Thread.setPriority`: 1..10.
    Thread,
}

fn call(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(name) = callee_name(f, n) else { return };
    let q = f.tree.parent_of(n).filter(|&p| f.tree.k(p) == K::DotQualified && f.tree.first_child(p) != Some(n));
    match name {
        b"setThreadPriority" => {
            let ok = match q {
                Some(q) => f.tree.first_child(q).is_some_and(|r| names_class(f, r, PROCESS)),
                None => names(f, name, "android.os.Process.setThreadPriority"),
            };
            if !ok {
                return;
            }
            let Some(args) = positional_args(f, n) else { return };
            let arg = match args.as_slice() {
                [a] => *a,
                [_, b] => *b,
                _ => return,
            };
            check(f, arg, Scale::Process("`Process.setThreadPriority()`"), out);
        }
        b"setPriority" => {
            let ok = match q {
                Some(q) => f.tree.first_child(q).is_some_and(|r| is_thread_receiver(f, r)),
                None => implicit_receiver_is_thread(f, n),
            };
            if !ok {
                return;
            }
            let Some(args) = positional_args(f, n) else { return };
            if let [a] = args.as_slice() {
                check(f, *a, Scale::Thread, out);
            }
        }
        b"HandlerThread" => {
            let ok = match q {
                Some(q) => f.tree.first_child(q).is_some_and(|r| is_dotted(f, r, b"android.os")),
                None => names(f, name, HANDLER_THREAD),
            };
            if ok {
                handler_thread_args(f, n, out);
            }
        }
        _ => {}
    }
}

fn handler_thread_args(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(args) = positional_args(f, n) else { return };
    if let [_, b] = args.as_slice() {
        check(f, *b, Scale::Process("`HandlerThread` constructor"), out);
    }
}

/// The argument expressions of a call, if none is named (lint finds no argument for a parameter
/// given by name here, and checks nothing).
fn positional_args(f: &KtFile, call: u32) -> Option<Vec<u32>> {
    let mut v = Vec::new();
    for a in value_args(f, call) {
        if is_named_arg(f, a) {
            return None;
        }
        v.push(arg_expression(f, a)?);
    }
    Some(v)
}

/// A receiver whose type is `Thread` or `HandlerThread` by its shape.
fn is_thread_receiver(f: &KtFile, r: u32) -> bool {
    match f.tree.k(r) {
        // `Thread(…)`, `HandlerThread(…)`.
        K::Call => {
            let Some(c) = f.tree.first_child(r) else { return false };
            f.tree.k(c) == K::NameRef && (is_thread_class(f, c) || names(f, f.text(c), HANDLER_THREAD))
        }
        // `Thread.currentThread()`.
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, r) else { return false };
            f.tree.k(sel) == K::Call
                && callee_name(f, sel) == Some(b"currentThread")
                && value_args(f, sel).next().is_none()
                && is_thread_class(f, recv)
        }
        // `this` inside a subclass.
        K::This => {
            f.tree.child(r, K::LabelQualifier).is_none() && implicit_receiver_is_thread(f, r)
        }
        _ => false,
    }
}

/// `priority = p`: Kotlin's property syntax for `setPriority(p)`.
fn assignment(f: &KtFile, n: u32, out: &mut Sink) {
    if f.op_kind(n) != T::Eq {
        return;
    }
    let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (Some(left), Some(right)) = (kids.next(), kids.next()) else { return };
    let ok = match f.tree.k(left) {
        K::NameRef => f.text(left) == b"priority" && implicit_receiver_is_thread(f, n),
        K::DotQualified => match qualified_parts(f, left) {
            Some((recv, sel)) => f.tree.k(sel) == K::NameRef && f.text(sel) == b"priority" && is_thread_receiver(f, recv),
            None => false,
        },
        _ => false,
    };
    if ok {
        check(f, right, Scale::Thread, out);
    }
}

// --- the argument -------------------------------------------------------------------------------

/// lint's `skipContainers`: parentheses and casts.
fn skip_containers(f: &KtFile, mut n: u32) -> u32 {
    loop {
        match f.tree.k(n) {
            K::Parenthesized => match f.tree.last_child(n) {
                Some(c) => n = c,
                None => return n,
            },
            K::BinaryWithType => match f.tree.first_child(n) {
                Some(c) => n = c,
                None => return n,
            },
            _ => return n,
        }
    }
}

/// The class a constant argument is a field of, where the source says: `Thread.X`,
/// `Process.X`, or a bare priority name imported from `java.lang.Thread` or found in a class
/// extending `Thread`.
fn field_class(f: &KtFile, n: u32) -> Option<&'static str> {
    match f.tree.k(n) {
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, n)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            if is_thread_class(f, recv) {
                Some("java.lang.Thread")
            } else if names_class(f, recv, PROCESS) {
                Some(PROCESS)
            } else {
                None
            }
        }
        K::NameRef => {
            let name = f.text(n);
            priority_value(name)?;
            let in_thread = containing_class(f, n).is_some_and(|c| class_extends(f, c, is_thread_type));
            let imported_from_thread = imports(f).any(|i| {
                if i.star {
                    i.path == b"java.lang.Thread"
                } else {
                    i.alias.is_none() && i.last() == name && i.path.len() == 17 + name.len() && i.path.starts_with(b"java.lang.Thread.")
                }
            });
            if in_thread || imported_from_thread {
                Some("java.lang.Thread")
            } else {
                None
            }
        }
        _ => None,
    }
}

fn check(f: &KtFile, arg: u32, scale: Scale, out: &mut Sink) {
    let clean = skip_containers(f, arg);
    // A `HandlerThread` constant is reported as a reference, not here.
    if matches!(f.tree.k(clean), K::NameRef | K::DotQualified) {
        let name_node = if f.tree.k(clean) == K::DotQualified { f.tree.last_child(clean) } else { Some(clean) };
        if name_node.is_some_and(|nn| f.tree.k(nn) == K::NameRef && handler_thread_reference(f, nn).is_some()) {
            return;
        }
    }
    let at = f.span(arg).0;
    let field = field_class(f, clean);
    match scale {
        Scale::Process(target) => {
            if field == Some("java.lang.Thread") {
                out.report(&THREAD_PRIORITY_CONFUSION, arg, at, format!("Passing `java.lang.Thread` priority constants to {target} is invalid"));
                return;
            }
            if let Some(v) = const_int(f, clean) {
                if !(-20..=19).contains(&v) {
                    out.report(
                        &THREAD_PRIORITY_CONFUSION,
                        arg,
                        at,
                        format!("Process thread priority must be between -20 (highest) and 19 (lowest); was {v}"),
                    );
                }
            }
        }
        Scale::Thread => {
            if field == Some(PROCESS) {
                out.report(&THREAD_PRIORITY_CONFUSION, arg, at, "Passing `android.os.Process` priority constants to `Thread.setPriority()` is invalid");
                return;
            }
            if let Some(v) = const_int(f, clean) {
                if !(1..=10).contains(&v) {
                    out.report(
                        &THREAD_PRIORITY_CONFUSION,
                        arg,
                        at,
                        format!("Thread priority must be between 1 (`Thread.MIN_PRIORITY`) and 10 (`Thread.MAX_PRIORITY`); was {v}"),
                    );
                }
            }
        }
    }
}

/// An `Int` constant as `ConstantEvaluator` computes it, for literals, signs, parentheses and
/// arithmetic on them. A `Long` (`25L`) is not an `Int`, and lint checks only `Int`s.
fn const_int(f: &KtFile, n: u32) -> Option<i32> {
    match f.tree.k(n) {
        K::IntConst => int_literal(f.text(n)),
        K::Parenthesized => const_int(f, f.tree.last_child(n)?),
        K::Prefix => {
            let e = f.tree.last_child(n)?;
            let v = const_int(f, e)?;
            match f.op_kind(n) {
                T::Minus => Some(v.wrapping_neg()),
                T::Plus => Some(v),
                _ => None,
            }
        }
        K::Binary => {
            let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
            let a = const_int(f, kids.next()?)?;
            let b = const_int(f, kids.next()?)?;
            match f.op_kind(n) {
                T::Plus => Some(a.wrapping_add(b)),
                T::Minus => Some(a.wrapping_sub(b)),
                T::Mul => Some(a.wrapping_mul(b)),
                T::Div if b != 0 => Some(a.wrapping_div(b)),
                T::Perc if b != 0 => Some(a.wrapping_rem(b)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A Kotlin integer literal of type `Int`: decimal, `0x`, `0b`, with `_`; none with a `L` or `u`
/// suffix, and none too large for an `Int` (it would be a `Long`).
fn int_literal(t: &[u8]) -> Option<i32> {
    let last = *t.last()?;
    if matches!(last, b'L' | b'l' | b'u' | b'U') {
        return None;
    }
    let (digits, radix) = if t.len() > 2 && t[0] == b'0' && matches!(t[1], b'x' | b'X') {
        (&t[2..], 16)
    } else if t.len() > 2 && t[0] == b'0' && matches!(t[1], b'b' | b'B') {
        (&t[2..], 2)
    } else {
        (t, 10)
    };
    let mut v: u64 = 0;
    for &d in digits {
        if d == b'_' {
            continue;
        }
        v = v.checked_mul(radix)?.checked_add((d as char).to_digit(radix as u32)? as u64)?;
    }
    // Hex and binary literals up to 0xFFFFFFFF are still `Int`s in Kotlin only if they fit.
    if v > i32::MAX as u64 {
        return None;
    }
    Some(v as i32)
}
