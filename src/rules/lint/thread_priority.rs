//! lint's `ThreadPriorityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ThreadPriorityDetector.kt`.
//! Issues:
//! - ThreadPriorityConfusion: Thread Priority Integer Confusion (kotlin-syntactic)
//!
//! What lint resolves, greenlight decides from the source, for Kotlin:
//!
//! - `HandlerThread.MIN_PRIORITY` / `NORM_PRIORITY` / `MAX_PRIORITY` (`HandlerThread` being
//!   `android.os.HandlerThread`), or the bare name inside a class that extends `HandlerThread`
//!   (directly or through classes of the same file), or imported from `android.os.HandlerThread`
//!   (explicitly or by `*`): reported once at the (qualified) reference (lint keeps a set of the
//!   elements it reported, so UAST meeting one twice reports it once). Import directives are not
//!   references for lint.
//! - `Process.setThreadPriority(p)` / `(tid, p)` and `HandlerThread(name, p)` (also as a
//!   superclass constructor call): `p` is a `Thread` constant, or an `Int` constant outside -20..19.
//! - `Thread.setPriority(p)`, also as the property assignment `priority = p`, on a receiver whose
//!   type the source spells out: `Thread.currentThread()`, `Thread(…)`, `HandlerThread(…)`, a
//!   constructor call of a class of the file that extends one of them, and `this` or the implicit
//!   receiver inside such a class or an extension function on one of them: `p` is an
//!   `android.os.Process` constant, or an `Int` constant outside 1..10.
//!
//! The argument's constant is computed as lint's `ConstantEvaluator` computes it on Kotlin UAST
//! (see `eval`), with UAST's own evaluation (the compiler's constant folding) where lint falls back
//! to it. Names are resolved where the file says: the constants of `Thread`, `HandlerThread`,
//! `android.os.Process` (android-35's values) and `Int`/`Long`/`Integer` limits, local `val`s (and
//! `var`s whose last assignment is plain), and `val`s of this file (top level, objects, companions,
//! the enclosing class and its constructor properties).
//!
//! Every finding of a call is made as many times as UAST visits the call (`uast_visits`: the
//! default value of a constructor property, `init` blocks and the superclass call of a class with
//! a parameterless twin constructor, an object literal's superclass call arguments), and twice
//! inside the right side of a `priority = …` assignment (UAST adds a synthetic setter call holding
//! the same expressions).
//!
//! Lint's own quirks kept: a named argument (`setThreadPriority(priority = 25)`) is not checked
//! (lint's `getArgumentForParameter` finds none for a Java method); the message names the class a
//! bare constant was found through (`MyHandlerThread.MAX_PRIORITY`); a prefix operator applied to a
//! prefix operator on a number literal (`-(-21)`, `+-21`) only applies the outermost one (lint
//! reports `-(-21)` as `-21`); an annotated argument is reported at the expression after the
//! annotations, a labeled one is not evaluated.
//!
//! Not decided here (no finding where lint may have one): receivers whose type is not spelled out
//! (`t.priority = 11` for a `t: Thread`), an implicit receiver inside a lambda (which may have a
//! receiver of its own) or in a class that extends `Thread` through a class of another file,
//! constants of other files and classes, local `var`s assigned in branches, `Short`/`Byte`
//! constants other than through `toShort()`/`toByte()`, nested calls inside the right side of an
//! assignment to some other Java bean property (UAST visits them twice), and backticked imports.

use crate::rules::lint::bidirectional_text::uast_visits;
use crate::rules::lint::chrome_os_source::resolve_local;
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

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const HANDLER_THREAD: &str = "android.os.HandlerThread";
const PROCESS: &str = "android.os.Process";
const THREAD: &str = "java.lang.Thread";

/// The `int` constants of `android.os.Process` (android-35's `android.jar`).
const PROCESS_CONSTANTS: &[(&[u8], i32)] = &[
    (b"BLUETOOTH_UID", 1002),
    (b"FIRST_APPLICATION_UID", 10000),
    (b"INVALID_PID", -1),
    (b"INVALID_UID", -1),
    (b"LAST_APPLICATION_UID", 19999),
    (b"PHONE_UID", 1001),
    (b"ROOT_UID", 0),
    (b"SHELL_UID", 2000),
    (b"SIGNAL_KILL", 9),
    (b"SIGNAL_QUIT", 3),
    (b"SIGNAL_USR1", 10),
    (b"SYSTEM_UID", 1000),
    (b"THREAD_PRIORITY_AUDIO", -16),
    (b"THREAD_PRIORITY_BACKGROUND", 10),
    (b"THREAD_PRIORITY_DEFAULT", 0),
    (b"THREAD_PRIORITY_DISPLAY", -4),
    (b"THREAD_PRIORITY_FOREGROUND", -2),
    (b"THREAD_PRIORITY_LESS_FAVORABLE", 1),
    (b"THREAD_PRIORITY_LOWEST", 19),
    (b"THREAD_PRIORITY_MORE_FAVORABLE", -1),
    (b"THREAD_PRIORITY_URGENT_AUDIO", -19),
    (b"THREAD_PRIORITY_URGENT_DISPLAY", -8),
    (b"THREAD_PRIORITY_VIDEO", -10),
    (b"WIFI_UID", 1010),
];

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
                    // A class's superclass call is in each of its constructors (`uast_visits`
                    // counts the twin for the call's arguments); an object literal's is visited
                    // once, though its arguments twice.
                    let in_class = f.tree.parent_of(n).and_then(|l| f.tree.parent_of(l)).is_some_and(|d| f.tree.k(d) == K::Class);
                    let at = f.tree.child(n, K::ValueArgumentList).filter(|_| in_class).unwrap_or(n);
                    handler_thread_args(f, n, visits(f, at), out);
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

/// How many times UAST visits a call at `n`: `uast_visits`, and twice more for each enclosing
/// `priority = …` whose right side holds it (the synthetic setter call holds the same tree).
fn visits(f: &KtFile, n: u32) -> u32 {
    let mut times = uast_visits(f, n);
    let mut child = n;
    while let Some(p) = f.tree.parent_of(child) {
        if f.tree.k(p) == K::Binary && f.tree.last_child(p) == Some(child) && is_thread_setter(f, p, THREAD_SETTERS) {
            times *= 2;
        }
        child = p;
    }
    times
}

// --- names --------------------------------------------------------------------------------------

/// A name as the compiler reads it: without backticks.
pub(super) fn ident<'a>(f: &KtFile<'a>, n: u32) -> &'a [u8] {
    let t = f.text(n);
    if t.len() >= 2 && t[0] == b'`' && t[t.len() - 1] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}

/// Whether a simple name used at `at` means something declared in this file nearer than the
/// imports: a local (variable, parameter, function, class), a member, nested class or companion
/// member of an enclosing class, or (when no explicit import brings the name) a top-level
/// declaration of the file, whose package wins over `*` and default imports.
pub(super) fn shadowed(f: &KtFile, at: u32, name: &[u8]) -> bool {
    if resolve_local(f, at, name).is_some() || local_declaration(f, at, name) {
        return true;
    }
    let tree = f.tree;
    let mut p = tree.parent_of(at);
    while let Some(a) = p {
        if tree.k(a) == K::ClassBody {
            for m in tree.children(a) {
                match tree.k(m) {
                    K::Fun | K::Class | K::ObjectDeclaration | K::EnumEntry | K::TypeAlias if f.name(m) == Some(name) => return true,
                    K::ObjectDeclaration if is_companion(f, m) => {
                        if members(f, m).any(|x| f.name(x) == Some(name)) {
                            return true;
                        }
                    }
                    _ => {}
                }
            }
        }
        p = tree.parent_of(a);
    }
    imported(f, name).is_none()
        && tree.children(0).any(|d| matches!(tree.k(d), K::Class | K::ObjectDeclaration | K::Fun | K::Property | K::TypeAlias) && f.name(d) == Some(name))
}

/// A function, class or object declared by this name in an enclosing block before `at`.
pub(super) fn local_declaration(f: &KtFile, at: u32, name: &[u8]) -> bool {
    let mut child = at;
    while let Some(p) = f.tree.parent_of(child) {
        if f.tree.k(p) == K::Block {
            for s in f.tree.children(p) {
                if s >= child {
                    break;
                }
                if matches!(f.tree.k(s), K::Fun | K::Class | K::ObjectDeclaration) && f.name(s) == Some(name) {
                    return true;
                }
            }
        }
        child = p;
    }
    false
}

/// Whether an expression is the dotted name `fq` written out (each part a plain name).
pub(super) fn is_dotted(f: &KtFile, n: u32, fq: &[u8]) -> bool {
    match f.tree.k(n) {
        K::NameRef => ident(f, n) == fq,
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, n) else { return false };
            if f.tree.k(sel) != K::NameRef {
                return false;
            }
            let last = ident(f, sel);
            fq.len() > last.len() + 1
                && fq.ends_with(last)
                && fq[fq.len() - last.len() - 1] == b'.'
                && is_dotted(f, recv, &fq[..fq.len() - last.len() - 1])
        }
        _ => false,
    }
}

/// An expression naming a class: its simple name (by imports, not shadowed) or its qualified name.
pub(super) fn names_class(f: &KtFile, n: u32, fq: &str) -> bool {
    match f.tree.k(n) {
        K::NameRef => {
            let name = ident(f, n);
            refers_to(f, name, fq) && !shadowed(f, n, name)
        }
        K::DotQualified => is_dotted(f, n, fq.as_bytes()),
        _ => false,
    }
}

/// A user type naming the class `fq`.
pub(super) fn user_type_names(f: &KtFile, ut: u32, fq: &str) -> bool {
    match f.tree.child(ut, K::UserType) {
        None => f.tree.child(ut, K::NameRef).is_some_and(|n| {
            let name = ident(f, n);
            refers_to_type(f, name, fq) && !shadowed(f, ut, name)
        }),
        Some(_) => user_type_is(f, ut, fq.as_bytes()),
    }
}

fn is_handler_thread_type(f: &KtFile, ut: u32) -> bool {
    user_type_names(f, ut, HANDLER_THREAD)
}

fn is_thread_type(f: &KtFile, ut: u32) -> bool {
    user_type_names(f, ut, THREAD)
}

fn user_type_is(f: &KtFile, ut: u32, fq: &[u8]) -> bool {
    let Some(last) = f.tree.child(ut, K::NameRef) else { return false };
    let name = ident(f, last);
    match f.tree.child(ut, K::UserType) {
        None => name == fq,
        Some(q) => {
            fq.len() > name.len() + 1
                && fq.ends_with(name)
                && fq[fq.len() - name.len() - 1] == b'.'
                && user_type_is(f, q, &fq[..fq.len() - name.len() - 1])
        }
    }
}

/// The nearest class or object around a node (lint's `getContainingUClass`).
fn containing_class(f: &KtFile, n: u32) -> Option<u32> {
    f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration])
}

/// Whether a class extends a class `test` accepts, directly or through classes of this file.
fn class_extends(f: &KtFile, class: u32, test: fn(&KtFile, u32) -> bool, depth: u32) -> bool {
    let Some(list) = f.tree.child(class, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|e| {
        let Some(ut) = f.tree.child(e, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return false };
        if test(f, ut) {
            return true;
        }
        // A class of this file named by a simple name.
        if depth >= 8 || f.tree.child(ut, K::UserType).is_some() {
            return false;
        }
        let Some(nr) = f.tree.child(ut, K::NameRef) else { return false };
        let name = ident(f, nr);
        file_class(f, name).is_some_and(|c| c != class && class_extends(f, c, test, depth + 1))
    })
}

/// The class of this file declared under this simple name, if exactly one is.
fn file_class(f: &KtFile, name: &[u8]) -> Option<u32> {
    let mut found = None;
    for d in 0..f.tree.len() {
        if f.tree.k(d) == K::Class && f.name(d) == Some(name) {
            if found.is_some() {
                return None;
            }
            found = Some(d);
        }
    }
    found
}

fn extends_thread(f: &KtFile, class: u32) -> bool {
    class_extends(f, class, |f, ut| is_thread_type(f, ut) || is_handler_thread_type(f, ut), 0)
}

fn extends_handler_thread(f: &KtFile, class: u32) -> bool {
    class_extends(f, class, is_handler_thread_type, 0)
}

/// Whether the implicit receiver at a node is a `Thread` by the source: the nearest class extends
/// `Thread` or `HandlerThread`, or the nearest extension function is on one of them. Not decided
/// (false) across a lambda, which may bring a receiver of its own.
fn implicit_receiver_is_thread(f: &KtFile, n: u32) -> bool {
    let mut cur = n;
    while let Some(p) = f.tree.parent_of(cur) {
        cur = p;
        match f.tree.k(cur) {
            K::Class | K::ObjectDeclaration => return extends_thread(f, cur),
            K::Lambda | K::File => return false,
            K::Fun | K::Property => {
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

// --- HandlerThread.X_PRIORITY ---------------------------------------------------------------------

/// If a reference to `MIN/NORM/MAX_PRIORITY` is one lint calls a `HandlerThread` priority: the
/// node it reports (the qualified expression, else the name) and the class name it gives.
fn handler_thread_reference<'a>(f: &KtFile<'a>, n: u32) -> Option<(u32, &'a [u8])> {
    let name = ident(f, n);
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
        K::SafeQualified if f.tree.first_child(parent) != Some(n) => None,
        K::UserType | K::Call | K::CallableRef => None,
        _ => unqualified_handler_thread(f, n, name),
    }
}

fn unqualified_handler_thread<'a>(f: &KtFile<'a>, n: u32, name: &[u8]) -> Option<(u32, &'a [u8])> {
    if resolve_local(f, n, name).is_some() {
        return None;
    }
    if let Some(class) = containing_class(f, n) {
        if extends_handler_thread(f, class) {
            return Some((n, f.name(class).unwrap_or(b"HandlerThread")));
        }
    }
    if imports_member(f, HANDLER_THREAD, name) {
        Some((n, b"HandlerThread"))
    } else {
        None
    }
}

/// Whether the file imports this member of a class by name (not aliased) or by `Class.*`.
fn imports_member(f: &KtFile, class: &str, name: &[u8]) -> bool {
    let class = class.as_bytes();
    imports(f).any(|i| {
        if i.star {
            i.path == class
        } else {
            i.alias.is_none() && i.last() == name && i.path.len() == class.len() + 1 + name.len() && i.path.starts_with(class) && i.path[class.len()] == b'.'
        }
    })
}

fn reference(f: &KtFile, n: u32, out: &mut Sink) {
    let name = ident(f, n);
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
    let Some(c) = f.tree.first_child(n).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
    let name = ident(f, c);
    let q = f.tree.parent_of(n).filter(|&p| f.tree.k(p) == K::DotQualified && f.tree.first_child(p) != Some(n));
    match name {
        b"setThreadPriority" => {
            let ok = match q {
                Some(q) => f.tree.first_child(q).is_some_and(|r| names_class(f, r, PROCESS)),
                None => refers_to(f, name, "android.os.Process.setThreadPriority") && !shadowed(f, n, name),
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
            check(f, arg, Scale::Process("`Process.setThreadPriority()`"), visits(f, n), out);
        }
        b"setPriority" => {
            let ok = match q {
                Some(q) => f.tree.first_child(q).is_some_and(|r| is_thread_receiver(f, r)),
                None => implicit_receiver_is_thread(f, n) && resolve_local(f, n, name).is_none() && !local_declaration(f, n, name),
            };
            if !ok {
                return;
            }
            let Some(args) = positional_args(f, n) else { return };
            if let [a] = args.as_slice() {
                check(f, *a, Scale::Thread, visits(f, n), out);
            }
        }
        b"HandlerThread" => {
            let ok = match q {
                Some(q) => f.tree.first_child(q).is_some_and(|r| is_dotted(f, r, b"android.os")),
                None => refers_to(f, name, HANDLER_THREAD) && !shadowed(f, n, name),
            };
            if ok {
                handler_thread_args(f, n, visits(f, n), out);
            }
        }
        // The constructor through an import alias (lint goes by the resolved constructor).
        [b'A'..=b'Z', ..] if q.is_none() && value_args(f, n).nth(1).is_some() => {
            if imports(f).any(|i| i.alias == Some(name) && i.path == HANDLER_THREAD.as_bytes()) && !shadowed(f, n, name) {
                handler_thread_args(f, n, visits(f, n), out);
            }
        }
        _ => {}
    }
}

fn handler_thread_args(f: &KtFile, n: u32, times: u32, out: &mut Sink) {
    let Some(args) = positional_args(f, n) else { return };
    if let [_, b] = args.as_slice() {
        check(f, *b, Scale::Process("`HandlerThread` constructor"), times, out);
    }
}

/// The argument expressions of a call, if none is named (Kotlin allows no named argument for a
/// Java method, and lint finds no argument for such a parameter).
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
        // `Thread(…)`, `HandlerThread(…)`, or a class of this file extending them.
        K::Call => {
            let Some(c) = f.tree.first_child(r).filter(|&c| f.tree.k(c) == K::NameRef) else { return false };
            if names_class(f, c, THREAD) || names_class(f, c, HANDLER_THREAD) {
                return true;
            }
            let name = ident(f, c);
            resolve_local(f, c, name).is_none() && file_class(f, name).is_some_and(|cls| extends_thread(f, cls))
        }
        // `Thread.currentThread()`.
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, r) else { return false };
            f.tree.k(sel) == K::Call
                && f.tree.first_child(sel).is_some_and(|c| f.tree.k(c) == K::NameRef && ident(f, c) == b"currentThread")
                && value_args(f, sel).next().is_none()
                && names_class(f, recv, THREAD)
        }
        // `this` inside a subclass.
        K::This => f.tree.child(r, K::LabelQualifier).is_none() && implicit_receiver_is_thread(f, r),
        _ => false,
    }
}

/// The Java bean properties `Thread` has setters for: Kotlin's `t.name = x` is `t.setName(x)`.
const THREAD_SETTERS: &[&[u8]] = &[b"priority", b"name", b"isDaemon", b"contextClassLoader", b"uncaughtExceptionHandler"];

/// `priority = p` (one of `props`) on a `Thread`: Kotlin's property syntax for its Java setter.
fn is_thread_setter(f: &KtFile, n: u32, props: &[&[u8]]) -> bool {
    if f.op_kind(n) != T::Eq {
        return false;
    }
    let Some(left) = f.tree.first_child(n) else { return false };
    match f.tree.k(left) {
        K::NameRef => {
            let name = ident(f, left);
            props.contains(&name) && resolve_local(f, left, name).is_none() && implicit_receiver_is_thread(f, n)
        }
        K::DotQualified => match qualified_parts(f, left) {
            Some((recv, sel)) => f.tree.k(sel) == K::NameRef && props.contains(&ident(f, sel)) && is_thread_receiver(f, recv),
            None => false,
        },
        _ => false,
    }
}

fn is_priority_assignment(f: &KtFile, n: u32) -> bool {
    is_thread_setter(f, n, &[b"priority"])
}

fn assignment(f: &KtFile, n: u32, out: &mut Sink) {
    if !is_priority_assignment(f, n) {
        return;
    }
    let Some(right) = f.tree.last_child(n).filter(|&r| f.tree.k(r) != K::OperationRef) else { return };
    check(f, right, Scale::Thread, visits(f, n), out);
}

// --- the argument -------------------------------------------------------------------------------

/// UAST shows an annotated expression as the expression itself.
fn skip_annotations(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Annotated {
        match f.tree.last_child(n) {
            Some(c) => n = c,
            None => break,
        }
    }
    n
}

/// lint's `skipContainers`: parentheses and casts (and annotations, which UAST does not show).
fn skip_containers(f: &KtFile, mut n: u32) -> u32 {
    loop {
        match f.tree.k(n) {
            K::Parenthesized | K::Annotated => match f.tree.last_child(n) {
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

/// lint's `resolveToSourceField`: the class of the field an argument is (after containers, and
/// through local variables to their last assignment), where the source says: `Thread.X`,
/// `Process.X`, or a bare name imported from one of them or found in a class extending `Thread`.
fn field_class(f: &KtFile, n: u32, depth: u32) -> Option<&'static str> {
    if depth >= 20 {
        return None;
    }
    let n = skip_containers(f, n);
    match f.tree.k(n) {
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, n)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let name = ident(f, sel);
            if (names_class(f, recv, THREAD) || names_class(f, recv, HANDLER_THREAD)) && priority_value(name).is_some() {
                Some(THREAD)
            } else if names_class(f, recv, PROCESS) && process_constant(name).is_some() {
                Some(PROCESS)
            } else {
                None
            }
        }
        K::NameRef => {
            let name = ident(f, n);
            if let Some(d) = resolve_local(f, n, name) {
                // A local variable: follow its last assignment.
                return local_value(f, d, n).and_then(|e| field_class(f, e, depth + 1));
            }
            bare_field(f, n, name).map(|(class, _)| class)
        }
        _ => None,
    }
}

/// A bare name that is a field of `Thread` or `Process` by the file: imported from the class (or
/// `HandlerThread`) by name or `*`, or a priority name inside a class extending `Thread`. Its
/// class and value.
fn bare_field(f: &KtFile, n: u32, name: &[u8]) -> Option<(&'static str, i32)> {
    if let Some(v) = priority_value(name) {
        let in_thread = containing_class(f, n).is_some_and(|c| extends_thread(f, c));
        if in_thread || imports_member(f, THREAD, name) || imports_member(f, HANDLER_THREAD, name) {
            return Some((THREAD, v));
        }
    }
    if let Some(v) = process_constant(name) {
        if imports_member(f, PROCESS, name) {
            return Some((PROCESS, v));
        }
    }
    None
}

fn process_constant(name: &[u8]) -> Option<i32> {
    PROCESS_CONSTANTS.iter().find(|(n, _)| *n == name).map(|&(_, v)| v)
}

fn check(f: &KtFile, arg: u32, scale: Scale, times: u32, out: &mut Sink) {
    let arg = skip_annotations(f, arg);
    let clean = skip_containers(f, arg);
    // A `HandlerThread` constant is reported as a reference, not here.
    if matches!(f.tree.k(clean), K::NameRef | K::DotQualified) {
        let name_node = if f.tree.k(clean) == K::DotQualified { f.tree.last_child(clean) } else { Some(clean) };
        if name_node.is_some_and(|nn| f.tree.k(nn) == K::NameRef && handler_thread_reference(f, nn).is_some()) {
            return;
        }
    }
    let at = f.span(arg).0;
    let field = field_class(f, clean, 0);
    let msg = match scale {
        Scale::Process(target) => {
            if field == Some(THREAD) {
                format!("Passing `java.lang.Thread` priority constants to {target} is invalid")
            } else {
                match eval(f, clean, 0) {
                    Some(V::I(v)) if !(-20..=19).contains(&v) => {
                        format!("Process thread priority must be between -20 (highest) and 19 (lowest); was {v}")
                    }
                    _ => return,
                }
            }
        }
        Scale::Thread => {
            if field == Some(PROCESS) {
                "Passing `android.os.Process` priority constants to `Thread.setPriority()` is invalid".to_string()
            } else {
                match eval(f, clean, 0) {
                    Some(V::I(v)) if !(1..=10).contains(&v) => {
                        format!("Thread priority must be between 1 (`Thread.MIN_PRIORITY`) and 10 (`Thread.MAX_PRIORITY`); was {v}")
                    }
                    _ => return,
                }
            }
        }
    };
    for _ in 0..times {
        out.report(&THREAD_PRIORITY_CONFUSION, arg, at, msg.clone());
    }
}

// --- constants ----------------------------------------------------------------------------------

/// A constant as lint's evaluator holds it: Kotlin's `Int`, `Long`, `Float`, `Double`, `Char`,
/// `Boolean`; `Short`/`Byte` only as the receiver of a conversion (`300.toByte().toInt()`).
#[derive(Clone, Copy, PartialEq, Debug)]
enum V {
    I(i32),
    L(i64),
    F(f32),
    D(f64),
    C(u16),
    B(bool),
    S(i16),
    Y(i8),
}

/// A number as `tryCoerceToNum` makes it (a `Char` is its code).
#[derive(Clone, Copy)]
enum Num {
    I(i32),
    L(i64),
    F(f32),
    D(f64),
}

fn num(v: V) -> Option<Num> {
    match v {
        V::I(i) => Some(Num::I(i)),
        V::L(l) => Some(Num::L(l)),
        V::F(x) => Some(Num::F(x)),
        V::D(x) => Some(Num::D(x)),
        V::C(c) => Some(Num::I(c as i32)),
        V::B(_) | V::S(_) | V::Y(_) => None,
    }
}

impl Num {
    fn f64(self) -> f64 {
        match self {
            Num::I(i) => i as f64,
            Num::L(l) => l as f64,
            Num::F(x) => x as f64,
            Num::D(x) => x,
        }
    }
    fn f32(self) -> f32 {
        match self {
            Num::I(i) => i as f32,
            Num::L(l) => l as f32,
            Num::F(x) => x,
            Num::D(x) => x as f32,
        }
    }
    /// `Number.toLong()`: floating point saturates, NaN is 0 (as Rust's `as`).
    fn i64(self) -> i64 {
        match self {
            Num::I(i) => i as i64,
            Num::L(l) => l,
            Num::F(x) => x as i64,
            Num::D(x) => x as i64,
        }
    }
    /// `Number.toInt()`: a `Long` wraps, floating point saturates.
    fn i32(self) -> i32 {
        match self {
            Num::I(i) => i,
            Num::L(l) => l as i32,
            Num::F(x) => x as i32,
            Num::D(x) => x as i32,
        }
    }
}

/// `reduceAsNumbers` on two operands: `Double` if either is, else `Float`, `Long`, `Int`.
fn arith(a: Num, b: Num, d: fn(f64, f64) -> f64, fl: fn(f32, f32) -> f32, l: fn(i64, i64) -> i64, i: fn(i32, i32) -> i32) -> V {
    match (a, b) {
        (Num::D(_), _) | (_, Num::D(_)) => V::D(d(a.f64(), b.f64())),
        (Num::F(_), _) | (_, Num::F(_)) => V::F(fl(a.f32(), b.f32())),
        (Num::L(_), _) | (_, Num::L(_)) => V::L(l(a.i64(), b.i64())),
        (Num::I(x), Num::I(y)) => V::I(i(x, y)),
    }
}

/// The constant value of an expression as lint's `ConstantEvaluator` computes it on Kotlin UAST.
/// Set in `depth` while evaluating inside an expression lint hands to UAST's own evaluation (the
/// compiler's constant folding: `(-(-21L)).toInt()`), where lint's quirks do not apply and only
/// compile-time constants (`const val`, Java constants) are known.
const KT: u32 = 1 << 16;

fn eval(f: &KtFile, n: u32, depth: u32) -> Option<V> {
    if depth & 0xFFFF >= 20 {
        return None;
    }
    let d = depth + 1;
    match f.tree.k(n) {
        K::IntConst => int_literal(f.text(n)),
        K::FloatConst => float_literal(f.text(n)),
        K::CharConst => char_literal(f.text(n)).map(V::C),
        K::BoolConst => Some(V::B(f.text(n) == b"true")),
        K::Parenthesized | K::Annotated => eval(f, f.tree.last_child(n)?, d),
        K::Prefix => prefix(f, n, d),
        K::Binary => binary(f, n, d),
        K::BinaryWithType => {
            // `as` converts a number to the type; `as?` is not evaluated.
            if f.op_text(n) != b"as" {
                return None;
            }
            let v = eval(f, f.tree.first_child(n)?, d)?;
            let ty = f.tree.child(n, K::TypeReference)?;
            let Some(x) = num(v) else { return Some(v) };
            Some(match f.text(ty) {
                b"Int" | b"kotlin.Int" => V::I(x.i32()),
                b"Long" | b"kotlin.Long" => V::L(x.i64()),
                b"Float" | b"kotlin.Float" => V::F(x.f32()),
                b"Double" | b"kotlin.Double" => V::D(x.f64()),
                _ => v,
            })
        }
        K::If if depth & KT == 0 => {
            let cond = f.tree.child(n, K::Condition).and_then(|c| f.tree.first_child(c))?;
            let branch = match eval(f, cond, d)? {
                V::B(true) => f.tree.child(n, K::Then)?,
                V::B(false) => f.tree.child(n, K::Else)?,
                _ => return None,
            };
            // A block (`{ 50 }`) is not evaluated.
            eval(f, f.tree.first_child(branch)?, d)
        }
        K::DotQualified => qualified(f, n, d),
        K::NameRef => name_value(f, n, d),
        _ => None,
    }
}

/// `-x`, `+x`, `!x`. Quirk (measured with lint): a prefix operator whose operand is itself a
/// prefix operator on a number literal (through parentheses) applies only the outermost operator
/// to the literal: `-(-21)` is -21, `+-21` is 21, `-(-(-21))` is -21.
fn prefix(f: &KtFile, n: u32, d: u32) -> Option<V> {
    let op = f.op_kind(n);
    let operand = f.tree.last_child(n)?;
    let mut inner = operand;
    let mut nested = false;
    loop {
        match f.tree.k(inner) {
            K::Parenthesized => inner = f.tree.last_child(inner)?,
            K::Prefix => {
                nested = true;
                inner = f.tree.last_child(inner)?;
            }
            _ => break,
        }
    }
    let v = if nested && d & KT == 0 && matches!(f.tree.k(inner), K::IntConst | K::FloatConst) { eval(f, inner, d)? } else { eval(f, operand, d)? };
    match op {
        T::Excl => match v {
            V::B(b) => Some(V::B(!b)),
            _ => None,
        },
        T::Plus => Some(v),
        T::Minus => match v {
            V::I(i) => Some(V::I(i.wrapping_neg())),
            V::L(l) => Some(V::L(l.wrapping_neg())),
            V::F(x) => Some(V::F(-x)),
            V::D(x) => Some(V::D(-x)),
            V::C(c) => Some(V::I(-(c as i32))),
            _ => None,
        },
        _ => None,
    }
}

fn binary(f: &KtFile, n: u32, d: u32) -> Option<V> {
    let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (l, r) = (kids.next()?, kids.next()?);
    let op = f.op_text(n);
    let a = eval(f, l, d);
    match op {
        _ if d & KT != 0 => {}
        // `logicalOr`/`logicalAnd`: one `true` (`false`) decides, even beside an unknown.
        b"||" | b"&&" => {
            let b = eval(f, r, d);
            let decisive = op == b"||";
            return match (a, b) {
                (Some(V::B(x)), Some(V::B(y))) => Some(V::B(if decisive { x || y } else { x && y })),
                _ if a == Some(V::B(decisive)) || b == Some(V::B(decisive)) => Some(V::B(decisive)),
                _ => None,
            };
        }
        // `div`/`mod`: a first operand of `Int` 0 (`Long` 0) gives 0 whatever the other is.
        b"/" | b"%" => {
            if a == Some(V::I(0)) {
                return Some(V::I(0));
            }
            if a == Some(V::L(0)) {
                return Some(V::L(0));
            }
        }
        _ => {}
    }
    let a = a?;
    let b = eval(f, r, d)?;
    match op {
        b"==" | b"===" => Some(V::B(a == b)),
        b"!=" | b"!==" => Some(V::B(a != b)),
        b"<" | b">" | b"<=" | b">=" => {
            let (x, y) = (num(a)?, num(b)?);
            let ord = match (x, y) {
                (Num::F(_) | Num::D(_), _) | (_, Num::F(_) | Num::D(_)) => x.f64().partial_cmp(&y.f64()),
                _ => Some(x.i64().cmp(&y.i64())),
            };
            let ord = ord?;
            Some(V::B(match op {
                b"<" => ord.is_lt(),
                b">" => ord.is_gt(),
                b"<=" => ord.is_le(),
                _ => ord.is_ge(),
            }))
        }
        b"+" => Some(arith(num(a)?, num(b)?, |x, y| x + y, |x, y| x + y, i64::wrapping_add, i32::wrapping_add)),
        b"-" => Some(arith(num(a)?, num(b)?, |x, y| x - y, |x, y| x - y, i64::wrapping_sub, i32::wrapping_sub)),
        b"*" => Some(arith(num(a)?, num(b)?, |x, y| x * y, |x, y| x * y, i64::wrapping_mul, i32::wrapping_mul)),
        b"/" | b"%" => {
            // Neither operand may be an `Int` or `Long` 0.
            if matches!(a, V::I(0) | V::L(0)) || matches!(b, V::I(0) | V::L(0)) {
                return None;
            }
            let (x, y) = (num(a)?, num(b)?);
            Some(if op == b"/" {
                arith(x, y, |x, y| x / y, |x, y| x / y, i64::wrapping_div, i32::wrapping_div)
            } else {
                arith(x, y, |x, y| x % y, |x, y| x % y, i64::wrapping_rem, i32::wrapping_rem)
            })
        }
        b"and" | b"or" | b"xor" => match (a, b) {
            (V::B(x), V::B(y)) => Some(V::B(match op {
                b"and" => x && y,
                b"or" => x || y,
                _ => x ^ y,
            })),
            _ => bitwise(op, a, b),
        },
        b"shl" | b"shr" | b"ushr" => shift(op, a, b),
        _ => None,
    }
}

fn bitwise(op: &[u8], a: V, b: V) -> Option<V> {
    let (x, y) = (num(a)?, num(b)?);
    let f: fn(i64, i64) -> i64 = match op {
        b"and" => |x, y| x & y,
        b"or" => |x, y| x | y,
        _ => |x, y| x ^ y,
    };
    match (x, y) {
        (Num::F(_) | Num::D(_), _) | (_, Num::F(_) | Num::D(_)) => None,
        (Num::L(_), _) | (_, Num::L(_)) => Some(V::L(f(x.i64(), y.i64()))),
        _ => Some(V::I(f(x.i64(), y.i64()) as i32)),
    }
}

fn shift(op: &[u8], a: V, b: V) -> Option<V> {
    let by = num(b)?.i32() as u32;
    match num(a)? {
        Num::I(i) => Some(V::I(match op {
            b"shl" => i.wrapping_shl(by),
            b"shr" => i.wrapping_shr(by),
            _ => (i as u32).wrapping_shr(by) as i32,
        })),
        Num::L(l) => Some(V::L(match op {
            b"shl" => l.wrapping_shl(by),
            b"shr" => l.wrapping_shr(by),
            _ => (l as u64).wrapping_shr(by) as i64,
        })),
        _ => None,
    }
}

/// `a.b`: a known field, `.code` of a `Char`, `.size` of an array made by a call, or a call the
/// compiler folds on a constant receiver (conversions and operator functions).
fn qualified(f: &KtFile, n: u32, d: u32) -> Option<V> {
    let (recv, sel) = qualified_parts(f, n)?;
    match f.tree.k(sel) {
        K::NameRef => {
            let name = ident(f, sel);
            if let Some(v) = qualified_field(f, recv, name, d) {
                return Some(v);
            }
            match name {
                b"code" => match eval(f, recv, d)? {
                    V::C(c) => Some(V::I(c as i32)),
                    _ => None,
                },
                b"size" if f.tree.k(recv) == K::Call => array_size(f, recv, d),
                _ => None,
            }
        }
        K::Call => {
            let callee = f.tree.first_child(sel).filter(|&c| f.tree.k(c) == K::NameRef)?;
            if f.tree.child(sel, K::LambdaArgument).is_some() || f.tree.child(sel, K::TypeArgumentList).is_some() {
                return None;
            }
            let args: Vec<u32> = value_args(f, sel).collect();
            let d = d | KT;
            let v = eval(f, recv, d)?;
            let name = ident(f, callee);
            match args.as_slice() {
                [] => convert(name, v),
                [a] => {
                    if is_named_arg(f, *a) {
                        return None;
                    }
                    let b = eval(f, arg_expression(f, *a)?, d)?;
                    operator_call(name, v, b)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// The compiler's folding of a conversion or unary function on a constant.
fn convert(name: &[u8], v: V) -> Option<V> {
    let x = match v {
        V::S(s) => Num::I(s as i32),
        V::Y(y) => Num::I(y as i32),
        // The compiler folds `Char`'s (deprecated) conversions too.
        V::C(c) if name != b"unaryPlus" && name != b"unaryMinus" && name != b"inv" => Num::I(c as i32),
        V::C(_) => return None,
        _ => num(v)?,
    };
    Some(match name {
        b"toInt" => V::I(x.i32()),
        b"toLong" => V::L(x.i64()),
        b"toShort" => V::S(match x {
            Num::F(_) | Num::D(_) => x.i32() as i16,
            _ => x.i64() as i16,
        }),
        b"toByte" => V::Y(match x {
            Num::F(_) | Num::D(_) => x.i32() as i8,
            _ => x.i64() as i8,
        }),
        b"toChar" => match x {
            Num::I(i) => V::C(i as u16),
            _ => return None,
        },
        b"toFloat" => V::F(x.f32()),
        b"toDouble" => V::D(x.f64()),
        b"unaryPlus" => match x {
            Num::I(i) => V::I(i),
            Num::L(l) => V::L(l),
            Num::F(v) => V::F(v),
            Num::D(v) => V::D(v),
        },
        b"unaryMinus" => match x {
            Num::I(i) => V::I(i.wrapping_neg()),
            Num::L(l) => V::L(l.wrapping_neg()),
            Num::F(v) => V::F(-v),
            Num::D(v) => V::D(-v),
        },
        b"inv" => match x {
            Num::I(i) => V::I(!i),
            Num::L(l) => V::L(!l),
            _ => return None,
        },
        _ => return None,
    })
}

/// The compiler's folding of a binary operator function called by name (`25.plus(1)`).
fn operator_call(name: &[u8], a: V, b: V) -> Option<V> {
    let (x, y) = (num(a)?, num(b)?);
    match name {
        b"plus" => Some(arith(x, y, |x, y| x + y, |x, y| x + y, i64::wrapping_add, i32::wrapping_add)),
        b"minus" => Some(arith(x, y, |x, y| x - y, |x, y| x - y, i64::wrapping_sub, i32::wrapping_sub)),
        b"times" => Some(arith(x, y, |x, y| x * y, |x, y| x * y, i64::wrapping_mul, i32::wrapping_mul)),
        b"div" | b"rem" => {
            if matches!(y, Num::I(0) | Num::L(0)) && matches!(x, Num::I(_) | Num::L(_)) {
                return None;
            }
            Some(if name == b"div" {
                arith(x, y, |x, y| x / y, |x, y| x / y, i64::wrapping_div, i32::wrapping_div)
            } else {
                arith(x, y, |x, y| x % y, |x, y| x % y, i64::wrapping_rem, i32::wrapping_rem)
            })
        }
        b"and" | b"or" | b"xor" => bitwise(name, a, b),
        b"shl" | b"shr" | b"ushr" => shift(name, a, b),
        b"compareTo" => {
            let ord = match (x, y) {
                (Num::F(_) | Num::D(_), _) | (_, Num::F(_) | Num::D(_)) => x.f64().partial_cmp(&y.f64())?,
                _ => x.i64().cmp(&y.i64()),
            };
            Some(V::I(ord as i32))
        }
        _ => None,
    }
}

/// `arrayOf(…).size` and the like, as lint's evaluator counts them.
fn array_size(f: &KtFile, call: u32, d: u32) -> Option<V> {
    let callee = f.tree.first_child(call).filter(|&c| f.tree.k(c) == K::NameRef)?;
    match ident(f, callee) {
        b"arrayOf" | b"intArrayOf" | b"longArrayOf" | b"shortArrayOf" | b"byteArrayOf" | b"charArrayOf" | b"booleanArrayOf"
        | b"floatArrayOf" | b"doubleArrayOf" => {
            let lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
            Some(V::I((value_args(f, call).count() + lambdas) as i32))
        }
        b"Array" | b"IntArray" | b"LongArray" | b"ShortArray" | b"ByteArray" | b"CharArray" | b"BooleanArray" | b"FloatArray"
        | b"DoubleArray" | b"arrayOfNulls" => {
            let first = value_args(f, call).next()?;
            Some(V::I(num(eval(f, arg_expression(f, first)?, d)?)?.i32()))
        }
        _ => None,
    }
}

/// A field `Class.NAME` whose value the source or the SDK gives.
fn qualified_field(f: &KtFile, recv: u32, name: &[u8], d: u32) -> Option<V> {
    if let Some(v) = priority_value(name) {
        if names_class(f, recv, THREAD) || names_class(f, recv, HANDLER_THREAD) {
            return Some(V::I(v));
        }
    }
    if let Some(v) = process_constant(name) {
        if names_class(f, recv, PROCESS) {
            return Some(V::I(v));
        }
    }
    if matches!(name, b"MAX_VALUE" | b"MIN_VALUE") {
        let max = name == b"MAX_VALUE";
        if names_class(f, recv, "kotlin.Int") || names_class(f, recv, "java.lang.Integer") {
            return Some(V::I(if max { i32::MAX } else { i32::MIN }));
        }
        if names_class(f, recv, "kotlin.Long") || names_class(f, recv, "java.lang.Long") {
            return Some(V::L(if max { i64::MAX } else { i64::MIN }));
        }
        if names_class(f, recv, "kotlin.Short") {
            return Some(V::S(if max { i16::MAX } else { i16::MIN }));
        }
        if names_class(f, recv, "kotlin.Byte") {
            return Some(V::Y(if max { i8::MAX } else { i8::MIN }));
        }
    }
    // `this.x`: a `val` of the enclosing class or object.
    if f.tree.k(recv) == K::This {
        if f.tree.child(recv, K::LabelQualifier).is_some() || f.tree.ancestor(recv, &[K::Lambda, K::Class, K::ObjectDeclaration]).is_none_or(|a| f.tree.k(a) == K::Lambda) {
            return None;
        }
        let class = containing_class(f, recv)?;
        // (A constructor property read so is not evaluated, measured.)
        let prop = members(f, class).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(name))?;
        return val_value(f, prop, d);
    }
    // A `val` of an object of this file, or of a class's companion object.
    if f.tree.k(recv) != K::NameRef {
        return None;
    }
    let owner = ident(f, recv);
    if resolve_local(f, recv, owner).is_some() || imported(f, owner).is_some() {
        return None;
    }
    let decl = (0..f.tree.len()).find(|&c| matches!(f.tree.k(c), K::Class | K::ObjectDeclaration) && f.name(c) == Some(owner))?;
    let body = match f.tree.k(decl) {
        K::ObjectDeclaration => decl,
        _ => members(f, decl).find(|&m| f.tree.k(m) == K::ObjectDeclaration && is_companion(f, m))?,
    };
    let prop = members(f, body).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(name))?;
    val_value(f, prop, d)
}

/// The value of a `val` property with a plain initializer (no getter, no delegate).
fn val_value(f: &KtFile, prop: u32, d: u32) -> Option<V> {
    if d & KT != 0 && !f.has_modifier(prop, Soft::Const) {
        return None;
    }
    if f.own_token(prop, T::Val).is_none() || f.tree.child(prop, K::PropertyAccessor).is_some() || f.tree.child(prop, K::PropertyDelegate).is_some() {
        return None;
    }
    eval(f, initializer(f, prop)?, d)
}

/// A simple name's value: a local variable (its last plain assignment, unless the use is inside an
/// `if` whose condition reads it), a `val` of an enclosing class or its constructor (its default),
/// a companion's `val`, a known constant imported or inherited, or a top-level `val` of the file.
fn name_value(f: &KtFile, n: u32, d: u32) -> Option<V> {
    let name = ident(f, n);
    if let Some(decl) = resolve_local(f, n, name) {
        if d & KT != 0 && f.tree.k(decl) != K::Property {
            return None;
        }
        return match f.tree.k(decl) {
            K::Property if is_local(f, decl) => {
                if d & KT != 0 || surrounded_by_check(f, n, name) {
                    return None;
                }
                eval(f, local_value(f, decl, n)?, d)
            }
            K::Property => val_value(f, decl, d),
            // A parameter's value is its default, as lint evaluates it (measured: a function's or
            // constructor's parameter, a constructor property read by its bare name).
            K::ValueParameter => {
                if d & KT != 0 || surrounded_by_check(f, n, name) {
                    return None;
                }
                let owner = f.tree.parent_of(decl).and_then(|l| f.tree.parent_of(l))?;
                if !matches!(f.tree.k(owner), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor) {
                    return None;
                }
                eval(f, f.tree.children(decl).filter(|&c| is_expression(f.tree.k(c))).last()?, d)
            }
            _ => None,
        };
    }
    // A companion object's `val`, seen from its class.
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        if f.tree.k(a) == K::ClassBody {
            for m in f.tree.children(a) {
                if f.tree.k(m) == K::ObjectDeclaration && is_companion(f, m) {
                    if let Some(prop) = members(f, m).find(|&x| f.tree.k(x) == K::Property && f.name(x) == Some(name)) {
                        return val_value(f, prop, d);
                    }
                }
            }
        }
        p = f.tree.parent_of(a);
    }
    if let Some((_, v)) = bare_field(f, n, name) {
        return Some(V::I(v));
    }
    if imported(f, name).is_some() {
        return None;
    }
    let prop = f.tree.children(0).find(|&c| f.tree.k(c) == K::Property && f.name(c) == Some(name))?;
    val_value(f, prop, d)
}

/// The expression a local variable holds at `use`: its initializer, for a `var` only when nothing
/// writes it between the declaration and the use (measured: after `v = 44`, lint knows no value).
fn local_value(f: &KtFile, decl: u32, use_at: u32) -> Option<u32> {
    if f.tree.k(decl) != K::Property || f.tree.child(decl, K::PropertyDelegate).is_some() {
        return None;
    }
    let init = initializer(f, decl)?;
    if f.own_token(decl, T::Var).is_some() && writes(f, f.tree.descendants(decl).end, use_at, f.name(decl)?) {
        return None;
    }
    Some(init)
}

/// Whether a node in `from..to` assigns or increments the name.
fn writes(f: &KtFile, from: u32, to: u32, name: &[u8]) -> bool {
    (from..to).any(|m| match f.tree.k(m) {
        K::Binary => {
            matches!(f.op_kind(m), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq)
                && f.tree.first_child(m).is_some_and(|l| f.tree.k(l) == K::NameRef && ident(f, l) == name)
        }
        K::Prefix | K::Postfix => {
            matches!(f.op_kind(m), T::PlusPlus | T::MinusMinus)
                && f.tree.children(m).any(|c| f.tree.k(c) == K::NameRef && ident(f, c) == name)
        }
        _ => false,
    })
}

/// lint's `surroundedByVariableCheck`: the use is inside an `if` (not in its condition) whose
/// condition reads the variable.
fn surrounded_by_check(f: &KtFile, use_at: u32, name: &[u8]) -> bool {
    let mut child = use_at;
    while let Some(p) = f.tree.parent_of(child) {
        if f.tree.k(p) == K::If && f.tree.k(child) != K::Condition {
            if let Some(cond) = f.tree.child(p, K::Condition) {
                if f.tree.descendants(cond).any(|m| f.tree.k(m) == K::NameRef && ident(f, m) == name) {
                    return true;
                }
            }
        }
        child = p;
    }
    false
}

/// A Kotlin integer literal: `Int` if it fits, else `Long` (as the compiler types it); `L` makes a
/// `Long`; unsigned literals are not evaluated. Under a unary minus, 2147483648 is still an `Int`
/// (`-2147483648` is `Int.MIN_VALUE`).
fn int_literal(t: &[u8]) -> Option<V> {
    let last = *t.last()?;
    if matches!(last, b'u' | b'U') || t.len() >= 2 && matches!(t[t.len() - 2], b'u' | b'U') {
        return None;
    }
    let long = matches!(last, b'L' | b'l');
    let t = if long { &t[..t.len() - 1] } else { t };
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
    if long {
        return Some(V::L(v as i64));
    }
    if v <= i32::MAX as u64 {
        Some(V::I(v as i32))
    } else if v == 1 << 31 {
        // Only valid under a unary minus, where it is `Int.MIN_VALUE`'s magnitude.
        Some(V::I(i32::MIN))
    } else {
        Some(V::L(v as i64))
    }
}

fn float_literal(t: &[u8]) -> Option<V> {
    let s: String = t.iter().filter(|&&b| b != b'_').map(|&b| b as char).collect();
    if let Some(x) = s.strip_suffix(['f', 'F']) {
        return x.parse::<f32>().ok().map(V::F);
    }
    s.parse::<f64>().ok().map(V::D)
}

/// A character literal's UTF-16 unit.
fn char_literal(t: &[u8]) -> Option<u16> {
    let inner = t.strip_prefix(b"'")?.strip_suffix(b"'")?;
    match inner {
        [b'\\', b'u', h @ ..] if h.len() == 4 => u16::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok(),
        [b'\\', c] => Some(match c {
            b't' => 9,
            b'b' => 8,
            b'n' => 10,
            b'r' => 13,
            b'\'' => 39,
            b'"' => 34,
            b'\\' => 92,
            b'$' => 36,
            _ => return None,
        }),
        _ => {
            let s = std::str::from_utf8(inner).ok()?;
            let mut units = s.encode_utf16();
            let u = units.next()?;
            if units.next().is_some() {
                return None;
            }
            Some(u)
        }
    }
}
