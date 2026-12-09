//! Timber lint (timber.lint.TimberIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: https://github.com/JakeWharton/timber/tree/5.0.1/timber-lint
//! (`WrongTimberUsageDetector.kt`), checked against the `lint.jar` of timber 5.0.1, the oracle of
//! the fixtures (`lint-args` beside each).
//! Issues:
//! - LogNotTimber: a call of `android.util.Log`'s `v`/`d`/`i`/`w`/`e`/`wtf` (kotlin-syntactic)
//! - StringFormatInTimber: `String.format(…)` / `"…".format(…)` inside a Timber log call; also a
//!   date conversion with an unknown suffix (kotlin, where the source decides it)
//! - ThrowableNotAtBeginning, BinaryOperationInTimber, TimberArgCount, TimberArgTypes,
//!   TimberExceptionLogging: the arguments of a Timber log call (kotlin, where the source decides it)
//! - TimberTagLength: never reported for Kotlin (see below)
//!
//! lint visits calls named `tag`, `format`, `v`, `d`, `i`, `w`, `e`, `wtf` by their resolved
//! method. A Timber log call is one whose method is a member of `timber.log.Timber`,
//! `timber.log.Timber.Companion` or `timber.log.Timber.Tree`. In timber 5 the static-looking
//! `Timber.d(…)` and `Timber.tag(…)` are members of the companion object `Timber.Forest`, which is
//! none of those, so (measured with lint 9.6 and timber 5.0.1's classes) only calls on a `Tree`
//! count: `Timber.tag("t").d(…)`, `Timber.asTree().d(…)`, `tree.d(…)` with `tree` a
//! `Timber.Tree` or `Timber.DebugTree`. `TimberTagLength` checks `Timber.tag(…)` as a member of
//! `timber.log.Timber`, so it never fires on Kotlin (only on Java's static `Timber.tag`); the
//! issue is listed so that greenlight answers for it, and reports nothing, as lint does.
//!
//! greenlight recognizes a `Tree` receiver where the source says so: `Timber.tag(…)` / `asTree()`
//! (also through `Timber.Forest`), `Timber.DebugTree()`, a cast, or a name whose declaration
//! declares `Timber.Tree` / `Timber.DebugTree` (by the file's imports or in full) or is a local
//! initialized by one of these. Types of arguments, as lint's `getExpressionType()` gives them,
//! are taken where the source writes them: literals, string templates and concatenations,
//! constructor calls of `java.util.Date` and of the JDK's and Kotlin's exceptions, `x.message` of
//! a throwable, `x.toString()`, and names whose declaration states the type (or is initialized by
//! one of these). Constant strings are evaluated as lint's `ConstantEvaluator` does for literals,
//! templates and `+` of constants, and names of `val`s initialized so. Where a type or value is
//! not decided, greenlight reports nothing that depends on it (a miss, never a guess).
//!
//! `LogNotTimber` depends on the project, not on Timber's API: lint runs the check only where
//! Timber's `lint.jar` is loaded, that is where Timber is a dependency. greenlight reports it in
//! lint's command-line layout (no Gradle build), and in a Gradle project only when its version
//! catalog or a module's build script names `com.jakewharton.timber` (a dependency that comes
//! only transitively is not seen).
//!
//! Kotlin only (greenlight does not parse Java).

use crate::rules::lint::hardware_id::{call_args, call_start, declared_type, names_class, receiver, resolve, type_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static LOG_NOT_TIMBER: RuleMeta = RuleMeta {
    id: "LogNotTimber",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static STRING_FORMAT_IN_TIMBER: RuleMeta = RuleMeta {
    id: "StringFormatInTimber",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static THROWABLE_NOT_AT_BEGINNING: RuleMeta = RuleMeta {
    id: "ThrowableNotAtBeginning",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static BINARY_OPERATION_IN_TIMBER: RuleMeta = RuleMeta {
    id: "BinaryOperationInTimber",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static TIMBER_ARG_COUNT: RuleMeta = RuleMeta {
    id: "TimberArgCount",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static TIMBER_ARG_TYPES: RuleMeta = RuleMeta {
    id: "TimberArgTypes",
    origin: Origin::Lint,
    set: "Correctness:Messages",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static TIMBER_TAG_LENGTH: RuleMeta = RuleMeta {
    id: "TimberTagLength",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static TIMBER_EXCEPTION_LOGGING: RuleMeta = RuleMeta {
    id: "TimberExceptionLogging",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &LOG_NOT_TIMBER,
    &STRING_FORMAT_IN_TIMBER,
    &THROWABLE_NOT_AT_BEGINNING,
    &BINARY_OPERATION_IN_TIMBER,
    &TIMBER_ARG_COUNT,
    &TIMBER_ARG_TYPES,
    &TIMBER_TAG_LENGTH,
    &TIMBER_EXCEPTION_LOGGING,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Fact: an `android.util.Log` call (reported in `finish` when Timber is a dependency).
const LOG_CALL: u16 = 1;

const TIMBER: &str = "timber.log.Timber";
const LOG: &str = "android.util.Log";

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
        let Some(name) = callee_name(f, n) else { return };
        match name {
            b"format" => string_format(f, n, out),
            b"v" | b"d" | b"i" | b"w" | b"e" | b"wtf" => {
                if is_log_call(f, n, name) {
                    if out.is_enabled(&LOG_NOT_TIMBER) {
                        out.fact(LOG_CALL, n, call_start(f, n), b"", b"", b"", 0);
                    }
                    return;
                }
                if is_tree_log_call(f, n) {
                    let args = call_args(f, n);
                    check_method_arguments(f, n, &args, out);
                    check_format_arguments(f, n, &args, out);
                    check_exception_logging(f, n, &args, out);
                }
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let calls = p.own(LOG_CALL);
        if calls.is_empty() || !timber_is_dependency(p) {
            return;
        }
        for c in calls {
            out.report(&LOG_NOT_TIMBER, c, "Using 'Log' instead of 'Timber'");
        }
    }
}

/// Whether lint would load Timber's `lint.jar` (see the module comment): no Gradle build at all,
/// or the version catalog or a module's build script names Timber's group.
fn timber_is_dependency(p: &Project) -> bool {
    if p.modules.is_empty() {
        return true;
    }
    let names = |path: std::path::PathBuf| std::fs::read(path).is_ok_and(|t| t.windows(22).any(|w| w == b"com.jakewharton.timber"));
    if p.has_version_catalog && names(p.root.join("gradle/libs.versions.toml")) {
        return true;
    }
    p.modules.iter().any(|m| {
        let dir = p.root.join(m);
        names(dir.join("build.gradle.kts")) || names(dir.join("build.gradle"))
    })
}

// --- which call it is ------------------------------------------------------------------------

/// `android.util.Log.v/d/i/w/e/wtf(…)`: `Log.d(…)` with `Log` that class, written in full, or a
/// statically imported `d(…)`. Its overloads take two or three arguments.
fn is_log_call(f: &KtFile, call: u32, name: &[u8]) -> bool {
    let n = call_args(f, call).len();
    if !(n == 2 || n == 3) {
        return false;
    }
    match receiver(f, call) {
        Some(r) => names_class(f, r, LOG),
        None => imported(f, name).is_some_and(|p| p.len() == LOG.len() + 1 + name.len() && p.starts_with(LOG.as_bytes()) && p[LOG.len()] == b'.'),
    }
}

/// A call of `v`/`d`/`i`/`w`/`e`/`wtf` on a receiver that is a `Timber.Tree` (so the method is
/// `Tree`'s: `DebugTree` does not override them).
fn is_tree_log_call(f: &KtFile, call: u32) -> bool {
    matches!(callee_name(f, call), Some(b"v" | b"d" | b"i" | b"w" | b"e" | b"wtf")) && receiver(f, call).is_some_and(|r| is_tree(f, r, 0))
}

fn is_tree(f: &KtFile, e: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let e = strip(f, e);
    match f.tree.k(e) {
        K::BinaryWithType => f.tree.child(e, K::TypeReference).is_some_and(|t| is_tree_type(f, t)),
        K::Call => {
            // `DebugTree()`, a constructor call by its imported name.
            receiver(f, e).is_none() && callee_name(f, e).is_some_and(|c| c == b"DebugTree" && refers_to(f, c, "timber.log.Timber.DebugTree"))
        }
        K::DotQualified | K::SafeQualified => {
            let Some((r, s)) = qualified_parts(f, e) else { return false };
            if f.tree.k(s) != K::Call {
                return false;
            }
            let forest = || names_class(f, r, TIMBER) || names_class(f, r, "timber.log.Timber.Forest");
            match callee_name(f, s) {
                Some(b"tag") => call_args(f, s).len() == 1 && forest(),
                Some(b"asTree") => call_args(f, s).is_empty() && forest(),
                Some(b"DebugTree") => names_class(f, r, TIMBER) && f.tree.k(e) == K::DotQualified,
                _ => false,
            }
        }
        K::NameRef => {
            let Some(d) = resolve(f, e) else { return false };
            if let Some(t) = declared_type(f, d) {
                return is_tree_type(f, t);
            }
            match f.tree.k(d) {
                // A variable's type is its initializer's, whatever is assigned later.
                K::Property => initializer(f, d).is_some_and(|i| f.tree.child(d, K::PropertyDelegate).is_none() && is_tree(f, i, depth + 1)),
                _ => false,
            }
        }
        _ => false,
    }
}

/// A written type `Timber.Tree` or `Timber.DebugTree` (by imports or in full, nullable or not).
fn is_tree_type(f: &KtFile, t: u32) -> bool {
    let Some((text, simple)) = type_name(f, t) else { return false };
    const TYPES: [&str; 2] = ["timber.log.Timber.Tree", "timber.log.Timber.DebugTree"];
    if simple {
        return TYPES.iter().any(|fq| refers_to(f, text, fq));
    }
    if TYPES.iter().any(|fq| fq.as_bytes() == text) {
        return true;
    }
    match text.strip_prefix(b"Timber.") {
        Some(rest) => (rest == b"Tree" || rest == b"DebugTree") && refers_to(f, b"Timber", TIMBER),
        None => false,
    }
}

/// `x`, `(x)`, `x!!`.
fn strip(f: &KtFile, e: u32) -> u32 {
    let mut e = deparenthesize(f, e);
    while f.tree.k(e) == K::Postfix && f.op_kind(e) == T::ExclExcl {
        match f.tree.first_child(e) {
            Some(c) => e = deparenthesize(f, c),
            None => break,
        }
    }
    e
}

// --- StringFormatInTimber: String.format inside a Timber log call ------------------------------

/// `checkNestedStringFormat`: a `format` call that is `java.lang.String.format` or Kotlin's
/// `String.format` / `String.Companion.format`, with a Timber log call among the calls around it
/// up to the enclosing method (lambdas and local functions are passed).
fn string_format(f: &KtFile, call: u32, out: &mut Sink) {
    let Some(r) = receiver(f, call) else { return };
    let is_string_format = {
        let rr = deparenthesize(f, r);
        let t = f.text(rr);
        t == b"java.lang.String"
            || (t == b"String" && (refers_to(f, b"String", "kotlin.String") || refers_to(f, b"String", "java.lang.String")))
            || matches!(ty(f, r, 0), Some(Ty::String))
    };
    if !is_string_format {
        return;
    }
    let mut cur = f.tree.parent_of(call);
    while let Some(n) = cur {
        match f.tree.k(n) {
            K::Fun if !is_local(f, n) && f.name_node(n).is_some() => return,
            K::PropertyAccessor | K::SecondaryConstructor | K::PrimaryConstructor => return,
            K::Call if is_tree_log_call(f, n) => {
                out.report(&STRING_FORMAT_IN_TIMBER, call, call_start(f, call), "Using 'String#format' inside of 'Timber'");
                return;
            }
            _ => {}
        }
        cur = f.tree.parent_of(n);
    }
}

// --- the arguments of a Timber log call ------------------------------------------------------

/// `checkMethodArguments`: each argument that is a String concatenation (or an `if` with one in
/// a branch) is reported; any other that is a `Throwable` after the first is reported at the call.
fn check_method_arguments(f: &KtFile, call: u32, args: &[u32], out: &mut Sink) {
    for (i, &arg) in args.iter().enumerate() {
        if check_element(f, Some(arg), out) {
            continue;
        }
        if i > 0 && throwable(f, arg) == Some(true) {
            out.report(&THROWABLE_NOT_AT_BEGINNING, call, call_start(f, call), "Throwable should be first argument");
        }
    }
}

/// `checkElement`: whether it reported a concatenation. Quirk kept: in an `if`, a report in the
/// `then` branch returns false (so the `else` branch is not looked at and the caller goes on).
fn check_element(f: &KtFile, e: Option<u32>, out: &mut Sink) -> bool {
    let Some(e) = e else { return false };
    match f.tree.k(e) {
        K::Binary if f.op_kind(e) == T::Plus => {
            if ty(f, e, 0) != Some(Ty::String) {
                return false;
            }
            let (Some(l), Some(r)) = (f.tree.first_child(e), f.tree.last_child(e)) else { return false };
            if f.tree.k(l) == K::StringTemplate && f.tree.k(r) == K::StringTemplate {
                return false;
            }
            out.report(&BINARY_OPERATION_IN_TIMBER, e, f.span(e).0, "Replace String concatenation with Timber's string formatting");
            true
        }
        K::If => {
            let branch = |k: K| f.tree.child(e, k).and_then(|b| f.tree.first_child(b)).filter(|&x| f.tree.k(x) != K::Block);
            if check_element(f, branch(K::Then), out) {
                false
            } else {
                check_element(f, branch(K::Else), out)
            }
        }
        _ => false,
    }
}

/// `checkFormatArguments`.
fn check_format_arguments(f: &KtFile, call: u32, args: &[u32], out: &mut Sink) {
    let num = args.len();
    if num == 0 {
        return;
    }
    let mut start = 1;
    let mut format_arg = args[0];
    match throwable(f, format_arg) {
        Some(true) => {
            if num == 1 {
                return;
            }
            format_arg = args[1];
            start += 1;
        }
        Some(false) => {}
        None => return,
    }
    let Some(format) = const_string(f, format_arg, 0) else { return };
    let count = format_argument_count(&format);
    let passed = num - start;
    let count_msg = || format!("Wrong argument count, format string `{format}` requires `{count}` but format call supplies `{passed}`");
    if count < passed {
        out.report(&TIMBER_ARG_COUNT, call, call_start(f, call), count_msg());
        return;
    }
    if count == 0 {
        return;
    }
    let types = argument_types(&format);
    let mut argument: Option<u32> = None;
    let mut index = start;
    for (i, conv) in types.iter().enumerate() {
        if index != num {
            argument = Some(args[index]);
            index += 1;
        } else {
            out.report(&TIMBER_ARG_COUNT, call, call_start(f, call), count_msg());
        }
        let Some(arg) = argument else { continue };
        // `getType`: an undecided type is greenlight's "cannot tell", lint's null skips too only
        // when unresolved; either way nothing is reported for this argument.
        let Some(t) = ty(f, arg, 0) else { continue };
        let class = t.class();
        let last = *conv.as_bytes().last().unwrap();
        let n = start + i + 1;
        if conv.len() >= 2 && conv.as_bytes()[conv.len() - 2].to_ascii_lowercase() == b't' {
            // Date / time conversions.
            if b"HIklMSLNpzZsQBbhAaCYyjmdeRTrDFc".contains(&last) {
                let valid = matches!(class, Class::Int | Class::Calendar | Class::Date | Class::Long);
                if !valid {
                    out.report(
                        &TIMBER_ARG_TYPES,
                        call,
                        f.span(arg).0,
                        format!("Wrong argument type for date formatting argument '#{}' in `{format}`: conversion is '`{conv}`', received `{}` (argument #{n} in method call)", i + 1, class.simple_name()),
                    );
                }
            } else {
                out.report(
                    &STRING_FORMAT_IN_TIMBER,
                    call,
                    f.span(arg).0,
                    format!("Wrong suffix for date format '#{}' in `{format}`: conversion is '`{conv}`', received `{}` (argument #{n} in method call)", i + 1, class.simple_name()),
                );
            }
            continue;
        }
        let valid = match last {
            b'b' | b'B' => class == Class::Boolean,
            b'x' | b'X' | b'd' | b'o' | b'e' | b'E' | b'f' | b'g' | b'G' | b'a' | b'A' => {
                matches!(class, Class::Int | Class::Float | Class::Double | Class::Long | Class::Byte | Class::Short)
            }
            b'c' | b'C' => class == Class::Char,
            // `type != boolean && !Number.class.isAssignableFrom(type)`: primitives are not Numbers.
            b'h' | b'H' => class != Class::Boolean,
            _ => true,
        };
        if !valid {
            out.report(
                &TIMBER_ARG_TYPES,
                call,
                f.span(arg).0,
                format!("Wrong argument type for formatting argument '#{}' in `{format}`: conversion is '`{conv}`', received `{}` (argument #{n} in method call)", i + 1, class.simple_name()),
            );
        }
    }
}

/// `checkExceptionLogging`.
fn check_exception_logging(f: &KtFile, call: u32, args: &[u32], out: &mut Sink) {
    let num = args.len();
    if num == 0 {
        return;
    }
    let first = throwable(f, args[0]);
    if num > 1 && first == Some(true) {
        let msg_arg = args[1];
        match logs_exception_message(f, msg_arg) {
            Some(true) => {
                out.report(&TIMBER_EXCEPTION_LOGGING, msg_arg, call_start(f, call), "Explicitly logging exception message is redundant");
                return;
            }
            Some(false) => {}
            None => return,
        }
        if empty_message(f, msg_arg) == Some(true) {
            out.report(&TIMBER_EXCEPTION_LOGGING, msg_arg, call_start(f, call), "Use single-argument log method instead of null/empty message");
        }
    } else if num == 1 && first == Some(false) && logs_exception_message(f, args[0]) == Some(true) {
        out.report(&TIMBER_EXCEPTION_LOGGING, args[0], call_start(f, call), "Explicitly logging exception message is redundant");
    }
}

/// `isLoggingExceptionMessage` for Kotlin: `x.message` (or `x?.message`) with `x` a Throwable.
fn logs_exception_message(f: &KtFile, arg: u32) -> Option<bool> {
    if !matches!(f.tree.k(arg), K::DotQualified | K::SafeQualified) {
        return Some(false);
    }
    let (r, s) = qualified_parts(f, arg)?;
    if f.text(s) != b"message" {
        return Some(false);
    }
    throwable(f, r)
}

/// Whether lint finds the message argument null or empty: `evaluateString(arg, allowUnknown)`
/// is null or "", unless it is null and the argument cannot be evaluated (not a literal, nor a
/// name of something other than a field or parameter). `None`: not decided.
fn empty_message(f: &KtFile, arg: u32) -> Option<bool> {
    match f.tree.k(arg) {
        K::Null => Some(true),
        K::StringTemplate => {
            if f.tree.children(arg).all(|c| matches!(f.tree.k(c), K::LiteralStringEntry | K::EscapeStringEntry)) {
                return Some(const_string(f, arg, 0)?.is_empty());
            }
            // With interpolations: empty only if it evaluates to "".
            match const_string(f, arg, 0) {
                Some(s) => Some(s.is_empty()),
                None => Some(false),
            }
        }
        K::NameRef => {
            let d = resolve(f, arg)?;
            match f.tree.k(d) {
                // A parameter cannot be evaluated: no report.
                K::ValueParameter => Some(false),
                K::Property if is_local(f, d) => {
                    // A local variable can be "evaluated": null (not a constant) counts as empty.
                    if f.tree.child(d, K::PropertyDelegate).is_some() || is_reassigned(f, d) {
                        return None;
                    }
                    match initializer(f, d) {
                        Some(i) => match const_string(f, i, 1) {
                            Some(s) => Some(s.is_empty()),
                            None => Some(!may_be_constant(f, i)),
                        },
                        None => None,
                    }
                }
                K::Property if f.own_token(d, T::Val).is_some() => {
                    // A field: only its constant value counts.
                    if f.tree.child(d, K::PropertyDelegate).is_some() || f.tree.children(d).any(|c| f.tree.k(c) == K::PropertyAccessor) {
                        return None;
                    }
                    match initializer(f, d) {
                        Some(i) => match const_string(f, i, 1) {
                            Some(s) => Some(s.is_empty()),
                            None => {
                                if may_be_constant(f, i) {
                                    None
                                } else {
                                    Some(false)
                                }
                            }
                        },
                        None => Some(false),
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether lint's `ConstantEvaluator` might find a value greenlight does not: names and qualified
/// names (constants elsewhere), arithmetic. Calls, templates with calls and the like are not
/// constants.
fn may_be_constant(f: &KtFile, e: u32) -> bool {
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::Call | K::Lambda | K::ObjectLiteral | K::If | K::When | K::Try => false,
        K::StringTemplate => f.tree.descendants(e).any(|d| matches!(f.tree.k(d), K::NameRef | K::DotQualified)) && !f.tree.descendants(e).any(|d| f.tree.k(d) == K::Call),
        K::DotQualified | K::SafeQualified => f.tree.last_child(e).is_some_and(|s| f.tree.k(s) != K::Call),
        _ => true,
    }
}

/// Whether a local variable (or a `var` anywhere in its function) is assigned after its
/// declaration.
fn is_reassigned(f: &KtFile, d: u32) -> bool {
    if f.own_token(d, T::Var).is_none() {
        return false;
    }
    let Some(name) = f.name(d) else { return true };
    let scope = f.tree.parent_of(d).unwrap_or(0);
    f.tree.descendants(scope).any(|n| {
        (f.tree.k(n) == K::Binary && matches!(f.op_kind(n), T::Eq | T::PlusEq | T::MinusEq) || matches!(f.tree.k(n), K::Prefix | K::Postfix))
            && f.tree.first_child(n).is_some_and(|l| f.tree.k(l) == K::NameRef && f.text(l) == name)
    })
}

// --- constant strings --------------------------------------------------------------------------

/// `ConstantEvaluator.evaluateString` where the source decides it: string literals and templates
/// of constants, `+` between them, names of `val`s (and `var`s never reassigned) initialized so.
fn const_string(f: &KtFile, e: u32, depth: u32) -> Option<String> {
    if depth > 8 {
        return None;
    }
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate => {
            let mut s = String::new();
            for c in f.tree.children(e) {
                match f.tree.k(c) {
                    K::LiteralStringEntry => s.push_str(std::str::from_utf8(f.text(c)).ok()?),
                    K::EscapeStringEntry => s.push(unescape(f.text(c))?),
                    K::LongTemplateEntry | K::ShortTemplateEntry => s.push_str(&const_string(f, f.tree.first_child(c)?, depth + 1)?),
                    _ => return None,
                }
            }
            Some(s)
        }
        K::Binary if f.op_kind(e) == T::Plus => {
            // A String on the left; on the right a constant string, or an integer, character or
            // boolean literal, as Java's string concatenation prints it.
            let mut s = const_string(f, f.tree.first_child(e)?, depth + 1)?;
            let r = deparenthesize(f, f.tree.last_child(e)?);
            match f.tree.k(r) {
                K::IntConst => s.push_str(&int_value(f.text(r))?.to_string()),
                K::CharConst => {
                    let t = f.text(r);
                    let inner = t.get(1..t.len().checked_sub(1)?)?;
                    let c = if inner.first() == Some(&b'\\') { unescape(inner)? } else { std::str::from_utf8(inner).ok()?.chars().next()? };
                    s.push(c);
                }
                K::BoolConst => s.push_str(std::str::from_utf8(f.text(r)).ok()?),
                _ => s.push_str(&const_string(f, r, depth + 1)?),
            }
            Some(s)
        }
        K::NameRef => {
            let d = resolve(f, e)?;
            if f.tree.k(d) != K::Property || f.tree.child(d, K::PropertyDelegate).is_some() || f.tree.children(d).any(|c| f.tree.k(c) == K::PropertyAccessor) {
                return None;
            }
            if f.own_token(d, T::Var).is_some() && (!is_local(f, d) || is_reassigned(f, d)) {
                return None;
            }
            if declared_type(f, d).is_some_and(|t| f.text(t) != b"String") {
                return None;
            }
            const_string(f, initializer(f, d)?, depth + 1)
        }
        _ => None,
    }
}

fn unescape(t: &[u8]) -> Option<char> {
    match t {
        b"\\t" => Some('\t'),
        b"\\b" => Some('\u{8}'),
        b"\\n" => Some('\n'),
        b"\\r" => Some('\r'),
        b"\\'" => Some('\''),
        b"\\\"" => Some('"'),
        b"\\\\" => Some('\\'),
        b"\\$" => Some('$'),
        _ if t.len() == 6 && t.starts_with(b"\\u") => char::from_u32(u32::from_str_radix(std::str::from_utf8(&t[2..]).ok()?, 16).ok()?),
        _ => None,
    }
}

// --- format strings: StringFormatDetector.FORMAT ---------------------------------------------

/// One match of `%(\d+\$)?([-+#, 0(<]*)?(\d+)?(\.\d+)?([tT])?([a-zA-Z%])` at or after `from`:
/// (start, end, group 1, group 5, group 6).
struct Spec<'a> {
    start: usize,
    end: usize,
    index: Option<&'a [u8]>,
    time: Option<u8>,
    conv: u8,
}

fn find_spec(s: &[u8], from: usize) -> Option<Spec<'_>> {
    let mut at = from;
    while at < s.len() {
        let p = at + s[at..].iter().position(|&b| b == b'%')?;
        if let Some(m) = match_spec(s, p) {
            return Some(m);
        }
        at = p + 1;
    }
    None
}

fn match_spec(s: &[u8], p: usize) -> Option<Spec<'_>> {
    let digits = |mut i: usize| {
        let st = i;
        while i < s.len() && s[i].is_ascii_digit() {
            i += 1;
        }
        (st, i)
    };
    let mut i = p + 1;
    // (\d+\$)?
    let mut index = None;
    let (ds, de) = digits(i);
    if de > ds && de < s.len() && s[de] == b'$' {
        index = Some(&s[ds..=de]);
        i = de + 1;
    }
    // ([-+#, 0(<]*)?
    while i < s.len() && b"-+#, 0(<".contains(&s[i]) {
        i += 1;
    }
    // (\d+)?
    i = digits(i).1;
    // (\.\d+)?
    if i < s.len() && s[i] == b'.' {
        let (a, b) = digits(i + 1);
        if b > a {
            i = b;
        }
    }
    // ([tT])?([a-zA-Z%]): the optional t/T gives way when no conversion follows it.
    let is_conv = |b: u8| b.is_ascii_alphabetic() || b == b'%';
    if i < s.len() && (s[i] == b't' || s[i] == b'T') && i + 1 < s.len() && is_conv(s[i + 1]) {
        return Some(Spec { start: p, end: i + 2, index, time: Some(s[i]), conv: s[i + 1] });
    }
    if i < s.len() && is_conv(s[i]) {
        return Some(Spec { start: p, end: i + 1, index, time: None, conv: s[i] });
    }
    None
}

/// `getFormatArgumentCount`: the highest argument number the format string uses, skipping
/// specifiers escaped by a backslash before them.
fn format_argument_count(s: &str) -> usize {
    let s = s.as_bytes();
    let (mut index, mut prev, mut next, mut max) = (0usize, 0usize, 1usize, 0usize);
    while let Some(m) = find_spec(s, index) {
        if m.conv == b'%' || m.conv == b'n' {
            index = m.end;
            continue;
        }
        while prev < m.start {
            if s[prev] == b'\\' {
                prev += 1;
            }
            prev += 1;
        }
        if prev > m.start {
            index = prev;
            continue;
        }
        let number = match m.index {
            Some(ix) => {
                // A number too large for an int throws in lint; take what parses.
                let n: usize = std::str::from_utf8(&ix[..ix.len() - 1]).ok().and_then(|t| t.parse().ok()).unwrap_or(0);
                next = n + 1;
                n
            }
            None => {
                next += 1;
                next - 1
            }
        };
        max = max.max(number);
        index = m.end;
    }
    max
}

/// `getStringArgumentTypes`: each specifier's conversion (`d`, or `tc` / `Tc` for dates).
fn argument_types(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let (mut v, mut index, mut prev) = (Vec::new(), 0usize, 0usize);
    while let Some(m) = find_spec(b, index) {
        while prev < m.start {
            if b[prev] == b'\\' {
                prev += 1;
            }
            prev += 1;
        }
        if prev > m.start {
            index = prev;
            continue;
        }
        index = m.end;
        let text = &b[m.start..m.end];
        if text == b"%%" || text == b"%n" {
            continue;
        }
        let mut t = String::new();
        if let Some(c) = m.time {
            t.push(c as char);
        }
        t.push(m.conv as char);
        v.push(t);
    }
    v
}

// --- types -------------------------------------------------------------------------------------

/// What greenlight knows of an expression's type, enough for `getType` and `isSubclassOf(Throwable)`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ty {
    /// The class `getTypeClass` maps the type to (`Object` for any other class).
    Class(Class),
    /// A String (`java.lang.String`).
    String,
    /// A subclass of `java.lang.Throwable`.
    Throwable,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Class {
    Int,
    Long,
    Short,
    Byte,
    Float,
    Double,
    Char,
    Boolean,
    String,
    Date,
    Calendar,
    Object,
}

impl Class {
    fn simple_name(self) -> &'static str {
        match self {
            Class::Int => "int",
            Class::Long => "long",
            Class::Short => "short",
            Class::Byte => "byte",
            Class::Float => "float",
            Class::Double => "double",
            Class::Char => "char",
            Class::Boolean => "boolean",
            Class::String => "String",
            Class::Date => "Date",
            Class::Calendar => "Calendar",
            Class::Object => "Object",
        }
    }
}

impl Ty {
    fn class(self) -> Class {
        match self {
            Ty::Class(c) => c,
            Ty::String => Class::String,
            Ty::Throwable => Class::Object,
        }
    }
}

/// `isSubclassOf(expression, Throwable)`, where decided.
fn throwable(f: &KtFile, e: u32) -> Option<bool> {
    ty(f, e, 0).map(|t| t == Ty::Throwable)
}

/// The JDK's and Kotlin's exception classes a name may stand for.
const THROWABLES: &[&str] = &[
    "kotlin.Throwable",
    "kotlin.Exception",
    "kotlin.Error",
    "kotlin.RuntimeException",
    "kotlin.IllegalStateException",
    "kotlin.IllegalArgumentException",
    "kotlin.NullPointerException",
    "kotlin.UnsupportedOperationException",
    "kotlin.IndexOutOfBoundsException",
    "kotlin.ClassCastException",
    "kotlin.ArithmeticException",
    "kotlin.NumberFormatException",
    "kotlin.NoSuchElementException",
    "kotlin.ConcurrentModificationException",
    "kotlin.AssertionError",
    "kotlin.coroutines.cancellation.CancellationException",
    "java.lang.Throwable",
    "java.lang.Exception",
    "java.lang.Error",
    "java.lang.RuntimeException",
    "java.lang.IllegalStateException",
    "java.lang.IllegalArgumentException",
    "java.lang.NullPointerException",
    "java.lang.UnsupportedOperationException",
    "java.lang.IndexOutOfBoundsException",
    "java.lang.ClassCastException",
    "java.lang.ArithmeticException",
    "java.lang.NumberFormatException",
    "java.lang.SecurityException",
    "java.lang.InterruptedException",
    "java.lang.OutOfMemoryError",
    "java.lang.AssertionError",
    "java.io.IOException",
    "java.io.FileNotFoundException",
    "java.util.concurrent.CancellationException",
    "java.util.concurrent.TimeoutException",
    "java.util.concurrent.ExecutionException",
];

/// Written type names (by imports, or in full) and what `getTypeClass` makes of them. A nullable
/// primitive (`Long?`) types an expression as the primitive (`long`), as measured.
fn named_type(f: &KtFile, name: &[u8], simple: bool) -> Option<Ty> {
    let is = |fq: &str| if simple { refers_to_type(f, name, fq) } else { name == fq.as_bytes() };
    let prim = |c: Class| Some(Ty::Class(c));
    if is("kotlin.String") {
        return Some(Ty::String);
    }
    if is("kotlin.Int") {
        return prim(Class::Int);
    }
    if is("kotlin.Long") {
        return prim(Class::Long);
    }
    if is("kotlin.Short") {
        return prim(Class::Short);
    }
    if is("kotlin.Byte") {
        return prim(Class::Byte);
    }
    if is("kotlin.Float") {
        return prim(Class::Float);
    }
    if is("kotlin.Double") {
        return prim(Class::Double);
    }
    if is("kotlin.Boolean") {
        return prim(Class::Boolean);
    }
    if is("kotlin.Char") {
        return prim(Class::Char);
    }
    if is("java.util.Date") {
        return Some(Ty::Class(Class::Date));
    }
    if is("java.util.Calendar") {
        return Some(Ty::Class(Class::Calendar));
    }
    if is("java.math.BigDecimal") {
        return Some(Ty::Class(Class::Float));
    }
    if is("java.math.BigInteger") {
        return Some(Ty::Class(Class::Int));
    }
    if THROWABLES.iter().any(|fq| is(fq)) {
        return Some(Ty::Throwable);
    }
    if is("kotlin.Any") {
        return Some(Ty::Class(Class::Object));
    }
    None
}

/// The type of an expression as lint's `getExpressionType()` would give it, where the source
/// decides it.
fn ty(f: &KtFile, e: u32, depth: u32) -> Option<Ty> {
    if depth > 8 {
        return None;
    }
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate => Some(Ty::String),
        K::Null => Some(Ty::Class(Class::Object)),
        K::BoolConst => Some(Ty::Class(Class::Boolean)),
        K::CharConst => Some(Ty::Class(Class::Char)),
        K::FloatConst => {
            let t = f.text(e);
            Some(Ty::Class(if t.ends_with(b"f") || t.ends_with(b"F") { Class::Float } else { Class::Double }))
        }
        K::IntConst => int_const(f.text(e)).map(Ty::Class),
        K::Prefix if matches!(f.op_kind(e), T::Minus | T::Plus) => {
            let inner = deparenthesize(f, f.tree.last_child(e)?);
            match f.tree.k(inner) {
                K::IntConst | K::FloatConst => ty(f, inner, depth + 1),
                _ => None,
            }
        }
        K::Binary if f.op_kind(e) == T::Plus => {
            // `String.plus(Any?)`: a String on the left makes a String.
            if ty(f, f.tree.first_child(e)?, depth + 1) == Some(Ty::String) {
                Some(Ty::String)
            } else {
                None
            }
        }
        K::Call => {
            if receiver(f, e).is_some() {
                return None;
            }
            constructed(f, e, callee_name(f, e)?, true)
        }
        K::DotQualified | K::SafeQualified => {
            let (r, s) = qualified_parts(f, e)?;
            match f.tree.k(s) {
                // `java.util.Date()` and the like, written in full.
                K::Call if f.tree.k(e) == K::DotQualified && f.tree.k(deparenthesize(f, r)) != K::Call && is_package_path(f, r) => {
                    let name = callee_name(f, s)?;
                    let mut full = f.text(r).to_vec();
                    full.push(b'.');
                    full.extend_from_slice(name);
                    constructed(f, s, &full, false)
                }
                // `x.toString()`: Any's, a String.
                K::Call if callee_name(f, s) == Some(b"toString") && call_args(f, s).is_empty() && f.tree.child(s, K::TypeArgumentList).is_none() => Some(Ty::String),
                // `x.message` of a Throwable: `String?`.
                K::NameRef if f.text(s) == b"message" && ty(f, r, depth + 1) == Some(Ty::Throwable) => Some(Ty::String),
                _ => None,
            }
        }
        K::NameRef => {
            let d = resolve(f, e)?;
            if let Some(t) = declared_type(f, d) {
                let t = written_type(f, t)?;
                // A smart cast could change an open type: decide those only where the name is
                // never tested with `is` or cast in the function.
                if t == Ty::Class(Class::Object) || t == Ty::Throwable {
                    if is_type_tested(f, e) {
                        return None;
                    }
                }
                return Some(t);
            }
            match f.tree.k(d) {
                // A variable's type is its initializer's, whatever is assigned later.
                K::Property if f.tree.child(d, K::PropertyDelegate).is_none() && !f.tree.children(d).any(|c| f.tree.k(c) == K::PropertyAccessor) => ty(f, initializer(f, d)?, depth + 1),
                _ => None,
            }
        }
        _ => None,
    }
}

/// An `Int` literal's type: `int`, or `long` with an `L` or past `Int`'s range; unsigned ones
/// are not decided.
fn int_const(t: &[u8]) -> Option<Class> {
    if t.ends_with(b"u") || t.ends_with(b"U") || t.ends_with(b"uL") || t.ends_with(b"UL") {
        return None;
    }
    if t.ends_with(b"L") {
        return Some(Class::Long);
    }
    let clean: Vec<u8> = t.iter().copied().filter(|&b| b != b'_').collect();
    let (digits, radix) = if clean.starts_with(b"0x") || clean.starts_with(b"0X") {
        (&clean[2..], 16)
    } else if clean.starts_with(b"0b") || clean.starts_with(b"0B") {
        (&clean[2..], 2)
    } else {
        (&clean[..], 10)
    };
    let v = u64::from_str_radix(std::str::from_utf8(digits).ok()?, radix).ok()?;
    Some(if v <= i32::MAX as u64 { Class::Int } else { Class::Long })
}

/// An integer literal's value (decimal, hex or binary; `L` allowed; not unsigned).
fn int_value(t: &[u8]) -> Option<i64> {
    let t = t.strip_suffix(b"L").unwrap_or(t);
    let clean: Vec<u8> = t.iter().copied().filter(|&b| b != b'_').collect();
    let (digits, radix) = if clean.starts_with(b"0x") || clean.starts_with(b"0X") {
        (&clean[2..], 16)
    } else if clean.starts_with(b"0b") || clean.starts_with(b"0B") {
        (&clean[2..], 2)
    } else {
        (&clean[..], 10)
    };
    i64::from_str_radix(std::str::from_utf8(digits).ok()?, radix).ok()
}

/// The type a constructor call makes: `Date()`, exceptions. `name` is the callee's simple name,
/// or with `simple` false the qualified name written.
fn constructed(f: &KtFile, call: u32, name: &[u8], simple: bool) -> Option<Ty> {
    let _ = call;
    let is = |fq: &str| if simple { refers_to(f, name, fq) } else { name == fq.as_bytes() };
    if is("java.util.Date") {
        return Some(Ty::Class(Class::Date));
    }
    if THROWABLES.iter().any(|fq| is(fq)) {
        return Some(Ty::Throwable);
    }
    None
}

/// Whether an expression is a dotted lowercase package path (`java.util`).
fn is_package_path(f: &KtFile, e: u32) -> bool {
    let t = f.text(e);
    !t.is_empty() && t.split(|&b| b == b'.').all(|seg| seg.first().is_some_and(|c| c.is_ascii_lowercase()) && seg.iter().all(|&b| b.is_ascii_alphanumeric() || b == b'_'))
}

/// A written type: its class, nullable or not, without type arguments; `None` for anything else.
fn written_type(f: &KtFile, t: u32) -> Option<Ty> {
    let (name, simple) = type_name(f, t)?;
    named_type(f, name, simple)
}

/// Whether the function around a name tests or casts that name's type (`x is T`, `x as T`,
/// `when (x) { is T -> }`).
fn is_type_tested(f: &KtFile, name_ref: u32) -> bool {
    let name = f.text(name_ref);
    let mut scope = name_ref;
    while let Some(p) = f.tree.parent_of(scope) {
        scope = p;
        if matches!(f.tree.k(p), K::Fun | K::PropertyAccessor | K::ClassBody | K::File) && !(f.tree.k(p) == K::Fun && is_local(f, p)) {
            break;
        }
    }
    f.tree.descendants(scope).any(|n| match f.tree.k(n) {
        K::IsExpr | K::BinaryWithType => f.tree.first_child(n).is_some_and(|l| f.text(deparenthesize(f, l)) == name),
        K::When => f.tree.first_child(n).is_some_and(|s| f.text(s) == name) && f.tree.descendants(n).any(|c| f.tree.k(c) == K::WhenConditionIsPattern),
        _ => false,
    })
}
