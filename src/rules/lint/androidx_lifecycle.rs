//! Androidx lifecycle lint (lifecycle-runtime, livedata, viewmodel-compose, runtime-compose): the checks that ship inside the library's AAR.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/lifecycle (`lifecycle-runtime-lint`,
//! `lifecycle-runtime-compose-lint`, `lifecycle-livedata-core-lint`,
//! `lifecycle-viewmodel-compose-lint`); measured against the 2.11.0 jars HomeSafe and Element X
//! load. Registries: LifecycleRuntimeIssueRegistry, LifecycleRuntimeComposeIssueRegistry,
//! LiveDataCoreIssueRegistry, LifecycleViewModelComposeIssueRegistry.
//! Issues:
//! - RepeatOnLifecycleWrongUsage (RepeatOnLifecycleDetector): in a Kotlin class that inherits from
//!   `androidx.fragment.app.Fragment` or `androidx.core.app.ComponentActivity`, lint walks the
//!   bodies of the class's methods named `onStart` and `onResume` (in declaration order) and, for
//!   each call, reports it if it resolves to `androidx.lifecycle.repeatOnLifecycle`, and otherwise
//!   walks the body of the method it resolves to, once per class (a method reached from `onStart`
//!   is not walked again from `onResume`); at the call, receiver included: "Wrong usage of
//!   repeatOnLifecycle from {class}.{onStart|onResume}." (`null` for an anonymous class).
//!
//! dittomark follows the calls it can resolve from the source: an unqualified (or `this.`) call of a
//! function the class itself declares once by that name, with no local function of that name in
//! scope. Calls lint resolves elsewhere (other classes, other files, top-level and extension
//! functions, overloads) are not followed: a `repeatOnLifecycle` only reachable through them is not
//! reported. The class hierarchy goes through the project's Kotlin classes and the library classes
//! of `androidx_activity_fragment::supers::LIBRARY`.

use crate::rules::lint::androidx_activity_fragment::supers;
use crate::rules::lint::hardware_id::{call_start, selector_parent};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static REPEAT_ON_LIFECYCLE_WRONG_USAGE: RuleMeta = RuleMeta {
    id: "RepeatOnLifecycleWrongUsage",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REPEAT_ON_LIFECYCLE_WRONG_USAGE];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("UnsafeLifecycleWhenUsage", "needs resolved calls: whether a call is suspend, whether a receiver's type extends android.view.View, and recursion into resolved methods"),
    ("LifecycleCurrentStateInComposition", "needs the receiver's type (Lifecycle.currentState) and whether an enclosing lambda is @Composable (the parameter type of the library function it is passed to)"),
    ("NullSafeMutableLiveData", "needs expression types and their nullability (receiver LiveData type arguments, smart casts, platform types)"),
    ("ViewModelConstructorInComposable", "needs whether an enclosing lambda is @Composable (the parameter type of the library function it is passed to) and the constructed class's hierarchy across libraries"),
];

/// A finding to report if its class inherits from Fragment or ComponentActivity (`a` = the class's
/// superclass, encoded by `supers::encode_superclass`; `c` = the message; `n` =
/// `supers::AMBIGUOUS`).
const WRONG_USAGE: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::TypeAlias]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        supers::record(f, n, out);
        if f.tree.k(n) == K::TypeAlias || (f.tree.k(n) == K::Class && is_interface(f, n)) {
            return;
        }
        // The class's methods named onStart / onResume, in declaration order.
        let lifecycle: Vec<u32> = members(f, n).filter(|&m| f.tree.k(m) == K::Fun && matches!(f.name(m), Some(b"onStart" | b"onResume"))).collect();
        if lifecycle.is_empty() {
            return;
        }
        let mut enc = Vec::new();
        let ambiguous = supers::encode_superclass(f, n, &mut enc);
        let class_name = match f.name(n) {
            Some(name) => String::from_utf8_lossy(name).into_owned(),
            None if f.tree.k(n) == K::ObjectDeclaration && is_companion(f, n) => "Companion".to_string(),
            None => "null".to_string(),
        };
        let mut visited: Vec<u32> = Vec::new();
        for m in lifecycle {
            let Some(body) = body_block(f, m).or_else(|| body_expression(f, m)) else { continue };
            let msg = format!("Wrong usage of repeatOnLifecycle from {class_name}.{}.", String::from_utf8_lossy(f.name(m).unwrap_or(b"")));
            walk(f, n, body, &msg, &mut visited, &enc, ambiguous, out);
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let found = p.own(WRONG_USAGE);
        if found.is_empty() {
            return;
        }
        let h = supers::Hierarchy::new(p);
        for c in found {
            // `applicableSuperClasses`: Fragment or androidx.core.app.ComponentActivity.
            let verdict = h.walk(p.s(c.a), c.n & supers::AMBIGUOUS != 0, |fq| match fq {
                b"androidx.fragment.app.Fragment" | b"androidx.core.app.ComponentActivity" => Some(true),
                _ => None,
            });
            if verdict == Some(true) {
                out.report(&REPEAT_ON_LIFECYCLE_WRONG_USAGE, c, p.str(c.c));
            }
        }
    }
}

/// `RecursiveMethodVisitor` over one body: every call, in or out of lambdas and local classes.
#[allow(clippy::too_many_arguments)]
fn walk(f: &KtFile, class: u32, body: u32, msg: &str, visited: &mut Vec<u32>, enc: &[u8], ambiguous: bool, out: &mut Sink) {
    for d in f.tree.descendants(body) {
        if f.tree.k(d) != K::Call {
            continue;
        }
        let Some(name) = callee_name(f, d) else { continue };
        let qualifier = selector_parent(f, d).and_then(|q| f.tree.first_child(q));
        if name == b"repeatOnLifecycle" {
            if is_repeat_on_lifecycle(f, d, class) {
                let flags = if ambiguous { supers::AMBIGUOUS } else { 0 };
                out.fact(WRONG_USAGE, d, call_start(f, d), enc, b"", msg.as_bytes(), flags);
            }
            continue;
        }
        // A call of a function of this class: walk its body once.
        let unqualified = match qualifier {
            None => true,
            Some(q) => f.tree.k(q) == K::This && f.tree.child(q, K::LabelQualifier).is_none(),
        };
        if !unqualified || local_function_in_scope(f, d, name) || nearest_class(f, d) != Some(class) {
            continue;
        }
        let mut target = members(f, class).filter(|&m| f.tree.k(m) == K::Fun && f.name(m) == Some(name));
        let (Some(t), None) = (target.next(), target.next()) else { continue };
        if visited.contains(&t) {
            continue;
        }
        visited.push(t);
        if let Some(b) = body_block(f, t).or_else(|| body_expression(f, t)) {
            walk(f, class, b, msg, visited, enc, ambiguous, out);
        }
    }
}

/// Whether a call named `repeatOnLifecycle` is `androidx.lifecycle.RepeatOnLifecycleKt`'s: imported
/// so, and not a function of the class or a local function of that name.
fn is_repeat_on_lifecycle(f: &KtFile, call: u32, class: u32) -> bool {
    refers_to(f, b"repeatOnLifecycle", "androidx.lifecycle.repeatOnLifecycle")
        && !local_function_in_scope(f, call, b"repeatOnLifecycle")
        && !members(f, class).any(|m| f.tree.k(m) == K::Fun && f.name(m) == Some(b"repeatOnLifecycle"))
}

/// The nearest class or object around a node.
fn nearest_class(f: &KtFile, n: u32) -> Option<u32> {
    f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration])
}

/// Whether a local function of this name is declared in a block around the node.
fn local_function_in_scope(f: &KtFile, n: u32, name: &[u8]) -> bool {
    let mut p = f.tree.parent_of(n);
    while let Some(a) = p {
        if f.tree.k(a) == K::Block && f.tree.children(a).any(|s| f.tree.k(s) == K::Fun && f.name(s) == Some(name)) {
            return true;
        }
        if matches!(f.tree.k(a), K::Class | K::ObjectDeclaration) {
            return false;
        }
        p = f.tree.parent_of(a);
    }
    false
}
