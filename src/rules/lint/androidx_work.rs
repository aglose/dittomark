//! Androidx work-runtime lint (WorkManagerIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: androidx `work/work-lint` (`WorkerHasPublicModifierDetector`,
//! `InvalidPeriodicWorkRequestIntervalDetector`, and the unported ones below), checked against
//! work-runtime 2.12.0's `lint.jar` (`lint-args` beside each fixture's `expected.xml`).
//! Issues: WorkerHasAPublicModifier, InvalidPeriodicWorkRequestInterval; the others are listed in
//! `UNPORTED`.
//!
//! WorkerHasAPublicModifier: every class or object extending `androidx.work.ListenableWorker`
//! (`applicableSuperClasses`), not abstract and not an interface, that is not public on the JVM
//! (`private` or `protected`: a Kotlin `internal` class is public there), at its name, unless the
//! code calls `setWorkerFactory` on a `Configuration.Builder`. dittomark follows the superclass chain
//! through the project's own classes to the library's workers (`WORKERS`); a chain through
//! another library's class is not decided and not reported. It takes any `setWorkerFactory(…)`
//! call (or `workerFactory = …` assignment) anywhere in the project to be that one, so it reports
//! nothing then (lint's state is per module and per receiver type: a superset, never more than
//! lint reports).
//!
//! InvalidPeriodicWorkRequestInterval (`visitConstructor` of `PeriodicWorkRequest.Builder`): the
//! argument for `repeatInterval`, a `long` (with `repeatIntervalTimeUnit`, a `TimeUnit` constant)
//! or a `Duration` made by `Duration.ofNanos/ofMillis/ofSeconds/ofMinutes/ofHours/ofDays(n)`,
//! comes to less than 15 minutes (`TimeUnit.MINUTES.convert`: truncated), at the constructor
//! call. lint's `evaluate()` is reproduced for what dittomark can evaluate: an integer literal (a
//! Kotlin literal passed for a `long` is a `Long`), `-` before one, parentheses, and a `const val`
//! of this file whose initializer is one; anything else (another file's constant, arithmetic,
//! which lint evaluates as an `Int` and so leaves alone) is not decided. The overload is told by
//! the arguments: two of them is `Duration`; three or five is `long` when the interval is such a
//! constant and `Duration` when it is a `Duration.ofX(…)` call.
//!
//! Java sources are not parsed.

use super::androidx_appcompat::resolve_name;
use super::androidx_webkit::{encode_supertypes, qualified_name, Hierarchy, Kind};
use super::chrome_os_source::{call_start, visit_count};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static WORKER_HAS_A_PUBLIC_MODIFIER: RuleMeta = RuleMeta {
    id: "WorkerHasAPublicModifier",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static INVALID_PERIODIC_WORK_REQUEST_INTERVAL: RuleMeta = RuleMeta {
    id: "InvalidPeriodicWorkRequestInterval",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WORKER_HAS_A_PUBLIC_MODIFIER, &INVALID_PERIODIC_WORK_REQUEST_INTERVAL];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "BadConfigurationProvider",
        "decided over every class of the module: whether any is an android.app.Application subclass and any a Configuration.Provider, through superclasses from libraries (MultiDexApplication, …), and reported at the file of the last Application lint visited",
    ),
    (
        "IdleBatteryChargingConstraints",
        "needs the receiver types along a builder chain (the return types of Constraints.Builder's methods) and the resolved receiver of each setRequiresCharging call in the block",
    ),
    (
        "BadPeriodicWorkRequestEnqueue",
        "needs the types of enqueue's arguments (PeriodicWorkRequest, List<PeriodicWorkRequest>, inferred from expressions) and that the call resolves to WorkManager's enqueue",
    ),
    (
        "RemoveWorkManagerInitializer",
        "needs every Application subclass of the module through library superclasses, and whether one implements Configuration.Provider (through superclasses too)",
    ),
    (
        "UseRxSetProgress2",
        "needs the call to resolve to RxWorker.setProgress: the receiver is the user's worker (an implicit this through the class hierarchy), and RxWorker comes from work-rxjava2",
    ),
    (
        "SpecifyForegroundServiceType",
        "needs the value of ForegroundInfo's type argument: the platform's ServiceInfo constants and expressions combining them, evaluated from android.jar",
    ),
    (
        "SpecifyJobSchedulerIdRange",
        "needs every JobService subclass of the module through library superclasses, whether setJobSchedulerJobIdRange resolves to Configuration.Builder's, and the name location of the first such class lint visited",
    ),
];

/// The work library's own `ListenableWorker` and its subclasses that users extend.
const WORKERS: &[&str] = &[
    "androidx.work.ListenableWorker",
    "androidx.work.Worker",
    "androidx.work.CoroutineWorker",
    "androidx.work.RxWorker",
    "androidx.work.rxjava3.RxWorker",
    "androidx.work.multiprocess.RemoteListenableWorker",
    "androidx.work.multiprocess.RemoteCoroutineWorker",
];

const INTERVAL_MSG: &str = "Interval duration for `PeriodicWorkRequest`s must be at least 15 minutes.";

/// Facts. A class or object with supertypes: `a` its qualified name, `b` its supertypes
/// (`encode_supertypes`), `n` `CLASS_*` flags.
const CLASS: u16 = 1;
/// A `setWorkerFactory(…)` call or `workerFactory = …` assignment.
const SET_FACTORY: u16 = 2;

/// Not public on the JVM: `private` or `protected`.
const CLASS_NOT_PUBLIC: u64 = 1;
/// Abstract or an interface: never reported.
const CLASS_EXEMPT: u64 = 2;
/// Unused here (no method is looked for).
const NO_METHOD: u64 = 1 << 40;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::Call, K::Binary]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        match f.tree.k(n) {
            K::Class | K::ObjectDeclaration => class(f, n, out),
            K::Call => match callee_name(f, n) {
                Some(b"setWorkerFactory") => out.fact(SET_FACTORY, n, f.span(n).0, b"", b"", b"", 0),
                Some(b"Builder") => periodic_builder(f, n, out),
                _ => {}
            },
            _ => {
                // `builder.workerFactory = …`: UAST's call of the setter.
                if f.op_kind(n) == T::Eq {
                    if let Some(left) = f.tree.first_child(n) {
                        if matches!(f.tree.k(left), K::DotQualified | K::SafeQualified)
                            && f.tree.last_child(left).is_some_and(|s| f.tree.k(s) == K::NameRef && f.text(s) == b"workerFactory")
                        {
                            out.fact(SET_FACTORY, n, f.span(n).0, b"", b"", b"", 0);
                        }
                    }
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !p.own(SET_FACTORY).is_empty() {
            return;
        }
        let classes = p.own(CLASS);
        let mut h = Hierarchy::new(p, classes, WORKERS, NO_METHOD);
        for (i, fact) in classes.iter().enumerate() {
            if fact.n & CLASS_NOT_PUBLIC == 0 || fact.n & CLASS_EXEMPT != 0 {
                continue;
            }
            let name = p.s(fact.a);
            if name.is_empty() || WORKERS.iter().any(|w| w.as_bytes() == name) {
                continue;
            }
            if let Kind::Sub { .. } = h.classify(i, 0) {
                out.report(&WORKER_HAS_A_PUBLIC_MODIFIER, fact, format!("{} needs to be public", String::from_utf8_lossy(name)));
            }
        }
    }
}

fn class(f: &KtFile, n: u32, out: &mut Sink) {
    let Some(supers) = encode_supertypes(f, n, WORKERS) else { return };
    let Some(name) = f.name_node(n) else { return };
    let fq = qualified_name(f, n);
    if fq.is_empty() {
        return;
    }
    let mut flags = 0;
    if f.has_modifier(n, Soft::Private) || f.has_modifier(n, Soft::Protected) {
        flags |= CLASS_NOT_PUBLIC;
    }
    if f.tree.k(n) == K::Class && (is_interface(f, n) || f.has_modifier(n, Soft::Abstract) || f.has_modifier(n, Soft::Sealed)) {
        flags |= CLASS_EXEMPT;
    }
    out.fact(CLASS, n, f.span(name).0, &fq, &supers, b"", flags);
}

// --- InvalidPeriodicWorkRequestIntervalDetector ------------------------------------------------

/// `PeriodicWorkRequest.Builder(…)`, `androidx.work.PeriodicWorkRequest.Builder(…)`, or
/// `Builder(…)` imported from there.
fn is_periodic_builder(f: &KtFile, call: u32) -> bool {
    match f.tree.parent_of(call) {
        Some(q) if f.tree.k(q) == K::DotQualified && f.tree.last_child(q) == Some(call) => {
            let Some(recv) = f.tree.first_child(q) else { return false };
            match f.tree.k(recv) {
                K::NameRef => {
                    let r = f.text(recv);
                    r == b"PeriodicWorkRequest" && refers_to(f, r, "androidx.work.PeriodicWorkRequest")
                }
                K::DotQualified => f.text(recv) == b"androidx.work.PeriodicWorkRequest",
                _ => false,
            }
        }
        Some(q) if f.tree.k(q) == K::SafeQualified && f.tree.last_child(q) == Some(call) => false,
        _ => refers_to(f, b"Builder", "androidx.work.PeriodicWorkRequest.Builder"),
    }
}

fn periodic_builder(f: &KtFile, call: u32, out: &mut Sink) {
    if !is_periodic_builder(f, call) {
        return;
    }
    let args: Vec<u32> = value_args(f, call).collect();
    if args.len() < 2 || f.tree.children(call).any(|c| f.tree.k(c) == K::LambdaArgument) {
        return;
    }
    // Each argument's parameter: by name, or by position in the overload.
    let named = |name: &[u8]| -> Option<u32> {
        args.iter().copied().find(|&a| f.tree.child(a, K::ValueArgumentName).is_some_and(|nm| f.text(nm) == name)).and_then(|a| arg_expression(f, a))
    };
    let positional = |i: usize| -> Option<u32> { args.get(i).copied().filter(|&a| !is_named_arg(f, a)).and_then(|a| arg_expression(f, a)) };
    let Some(interval) = named(b"repeatInterval").or_else(|| positional(1)) else { return };
    let interval = deparenthesize(f, interval);
    let minutes = if let Some(value) = evaluate_long(f, interval) {
        // The `long` overloads: (Class/KClass, long, TimeUnit[, long, TimeUnit]).
        if args.len() != 3 && args.len() != 5 {
            return;
        }
        let Some(unit) = named(b"repeatIntervalTimeUnit").or_else(|| positional(2)) else { return };
        let Some(unit) = time_unit(f, deparenthesize(f, unit)) else { return };
        to_minutes(value, unit)
    } else if let Some((unit, value)) = duration_call(f, interval) {
        // The `Duration` overloads: (Class/KClass, Duration[, Duration]).
        if args.len() != 2 && args.len() != 3 {
            return;
        }
        let unit = match unit {
            b"ofNanos" => b"NANOSECONDS".as_slice(),
            b"ofMillis" => b"MILLISECONDS",
            b"ofSeconds" => b"SECONDS",
            b"ofMinutes" => b"MINUTES",
            b"ofHours" => b"HOURS",
            b"ofDays" => b"DAYS",
            _ => return,
        };
        let Some(value) = value else { return };
        to_minutes(value, unit)
    } else {
        return;
    };
    let Some(minutes) = minutes else { return };
    if minutes < 15 {
        let Some(k) = visit_count(f, call) else { return };
        for _ in 0..k {
            out.report(&INVALID_PERIODIC_WORK_REQUEST_INTERVAL, call, call_start(f, call), INTERVAL_MSG);
        }
    }
}

/// `TimeUnit.MINUTES.convert(value, unit)`: truncated toward zero, saturated.
fn to_minutes(value: i64, unit: &[u8]) -> Option<i64> {
    Some(match unit {
        b"NANOSECONDS" => value / 60_000_000_000,
        b"MICROSECONDS" => value / 60_000_000,
        b"MILLISECONDS" => value / 60_000,
        b"SECONDS" => value / 60,
        b"MINUTES" => value,
        b"HOURS" => value.saturating_mul(60),
        b"DAYS" => value.saturating_mul(1440),
        _ => return None,
    })
}

/// A `java.util.concurrent.TimeUnit` constant: `TimeUnit.X`, fully qualified, or `X` imported.
fn time_unit<'a>(f: &KtFile<'a>, e: u32) -> Option<&'a [u8]> {
    match f.tree.k(e) {
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let ok = match f.tree.k(recv) {
                K::NameRef => f.text(recv) == b"TimeUnit" && refers_to(f, b"TimeUnit", "java.util.concurrent.TimeUnit"),
                K::DotQualified => f.text(recv) == b"java.util.concurrent.TimeUnit",
                _ => false,
            };
            ok.then(|| f.text(sel))
        }
        K::NameRef => {
            let name = f.text(e);
            let path = imported(f, name)?;
            (path.strip_prefix(b"java.util.concurrent.TimeUnit.") == Some(name)).then_some(name)
        }
        _ => None,
    }
}

/// `Duration.ofX(n)` (or `java.time.Duration.ofX(n)`, or `ofX(n)` imported from it): the method's
/// name and its argument's value, if dittomark can evaluate it.
fn duration_call<'a>(f: &KtFile<'a>, e: u32) -> Option<(&'a [u8], Option<i64>)> {
    let call = match f.tree.k(e) {
        K::Call => {
            let name = callee_name(f, e)?;
            let path = imported(f, name)?;
            if path.strip_prefix(b"java.time.Duration.") != Some(name) {
                return None;
            }
            e
        }
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            let ok = match f.tree.k(recv) {
                K::NameRef => f.text(recv) == b"Duration" && refers_to(f, b"Duration", "java.time.Duration"),
                K::DotQualified => f.text(recv) == b"java.time.Duration",
                _ => false,
            };
            if !ok || f.tree.k(sel) != K::Call {
                return None;
            }
            sel
        }
        _ => return None,
    };
    let name = callee_name(f, call)?;
    let value = value_args(f, call).next().and_then(|a| arg_expression(f, a)).and_then(|a| evaluate_long(f, deparenthesize(f, a)));
    Some((name, value))
}

/// lint's `evaluate()` of an argument for a `long` parameter, taken `as? Long`: what dittomark can
/// evaluate is integer literals, `-`, `+ - * / %` and parentheses, and a `const val` of this
/// file. Kotlin's types decide: a literal (or `-literal`) standing for the whole argument is a
/// `Long` (its expected type); inside arithmetic it is an `Int` unless it has an `L` or does not
/// fit, and an `Int` result is not a `Long` (measured: `5 * 2` is not reported, `14 * 60 * 1000 *
/// 1000L` is).
fn evaluate_long(f: &KtFile, e: u32) -> Option<i64> {
    match evaluate(f, e, true)? {
        (v, true) => Some(v),
        _ => None,
    }
}

/// The value and whether it is a `Long` (else an `Int`, kept in `i32` range).
fn evaluate(f: &KtFile, e: u32, whole: bool) -> Option<(i64, bool)> {
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::IntConst => {
            let (v, long) = parse_int(f.text(e))?;
            Some((v, long || whole))
        }
        K::Prefix if matches!(f.op_kind(e), T::Minus | T::Plus) => {
            let inner = f.tree.last_child(e)?;
            let (v, long) = evaluate(f, inner, false)?;
            let v = if f.op_kind(e) == T::Minus { v.wrapping_neg() } else { v };
            let literal = f.tree.k(deparenthesize(f, inner)) == K::IntConst;
            Some(if long { (v, true) } else if whole && literal { (v, true) } else { (v as i32 as i64, false) })
        }
        K::Binary => {
            let op = f.op_kind(e);
            if !matches!(op, T::Plus | T::Minus | T::Mul | T::Div | T::Perc) {
                return None;
            }
            let l = f.tree.first_child(e)?;
            let r = f.tree.last_child(e)?;
            let (a, la) = evaluate(f, l, false)?;
            let (b, lb) = evaluate(f, r, false)?;
            let long = la || lb;
            let v = if long {
                match op {
                    T::Plus => a.wrapping_add(b),
                    T::Minus => a.wrapping_sub(b),
                    T::Mul => a.wrapping_mul(b),
                    T::Div => a.checked_div(b)?,
                    _ => a.checked_rem(b)?,
                }
            } else {
                let (a, b) = (a as i32, b as i32);
                (match op {
                    T::Plus => a.wrapping_add(b),
                    T::Minus => a.wrapping_sub(b),
                    T::Mul => a.wrapping_mul(b),
                    T::Div => a.checked_div(b)?,
                    _ => a.checked_rem(b)?,
                }) as i64
            };
            Some((v, long))
        }
        K::NameRef => {
            let name = f.text(e);
            // Not a local or member of this name (`resolve_name`), but a top-level `const val`.
            if resolve_name(f, e).is_some() || imported(f, name).is_some() {
                return None;
            }
            let decl = f.tree.children(0).find(|&d| f.tree.k(d) == K::Property && f.name(d) == Some(name) && f.has_modifier(d, Soft::Const))?;
            let declared_long = match declared_type(f, decl) {
                Some(t) => match f.text(t) {
                    b"Long" => true,
                    b"Int" => false,
                    _ => return None,
                },
                None => false,
            };
            let (v, long) = evaluate(f, initializer(f, decl)?, declared_long)?;
            Some((v, long))
        }
        _ => None,
    }
}

/// A Kotlin integer literal: decimal, `0x`, `0b`, `_` separators, an `L` suffix (no `u`).
/// Its value and whether it is a `Long` by itself (an `L`, or too large for an `Int`).
fn parse_int(text: &[u8]) -> Option<(i64, bool)> {
    let long = text.ends_with(b"L");
    let t = text.strip_suffix(b"L").unwrap_or(text);
    if t.iter().any(|&b| b == b'u' || b == b'U') {
        return None;
    }
    let digits: Vec<u8> = t.iter().copied().filter(|&b| b != b'_').collect();
    let s = std::str::from_utf8(&digits).ok()?;
    let v = if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if let Some(b) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
        i64::from_str_radix(b, 2).ok()?
    } else {
        s.parse::<i64>().ok()?
    };
    Some((v, long || v > i32::MAX as i64))
}
