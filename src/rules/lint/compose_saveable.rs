//! Androidx compose runtime-saveable lint: the checks that ship inside the library's AAR.
//!
//! `RuntimeSaveableIssueRegistry`, as lint 9.6 loads it from `androidx.compose.runtime:runtime-saveable`
//! 1.13.0. Source:
//! https://github.com/androidx/androidx/tree/androidx-main/compose/runtime/runtime-saveable-lint/src/main/java/androidx/compose/runtime/saveable/lint
//! Issues: RememberSaveableSaverParameter (`RememberSaveableDetector`), ported for Kotlin.
//!
//! The detector reports a call of `rememberSaveable` that passes exactly one argument to its
//! vararg `inputs` when that argument's type is a `Saver`: it was meant for the `saver` parameter,
//! which comes after the vararg and must be named. greenlight knows the argument is a `Saver` when it
//! is a call of one of the library's factories, `Saver(…)`, `listSaver(…)`, `mapSaver(…)`,
//! `autoSaver()`, or an object literal that names `Saver` among its supertypes; a property or a
//! function of the project's holding a saver (`rememberSaveable(MySaver) { … }`) is the known gap.
//! The message does not depend on which overload is called (only lint's quick fix does).

use super::compose_runtime::{for_aliased_calls, last_segment, resolve_call, shadowed, Callee};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

/// `Category.CORRECTNESS`, priority 3, `Severity.ERROR`, scope `JAVA_FILE` and `TEST_SOURCES`.
pub static REMEMBER_SAVEABLE_SAVER_PARAMETER: RuleMeta = RuleMeta {
    id: "RememberSaveableSaverParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&REMEMBER_SAVEABLE_SAVER_PARAMETER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SAVER: &str = "androidx.compose.runtime.saveable.Saver";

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
        if callee_name(f, n) == Some(b"rememberSaveable") {
            call(f, n, b"rememberSaveable", out);
        }
    }

    /// Calls through an aliased import (`import …rememberSaveable as rs`).
    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for_aliased_calls(f, &[Callee::RememberSaveable], |f, n, name, out| call(f, n, name, out), out);
    }
}

fn call(f: &KtFile, n: u32, name: &[u8], out: &mut Sink) {
    if resolve_call(f, n, name) != Some(Callee::RememberSaveable) {
        return;
    }
    // The arguments mapped to the vararg `inputs`: the positional ones (a named argument ends
    // them, and the trailing lambda is `init`). `inputs = …` is an array: no `Saver`.
    let mut input = None;
    let mut inputs = 0;
    for a in value_args(f, n) {
        match f.tree.child(a, K::ValueArgumentName).map(|c| f.text(c)) {
            Some(b"inputs") => return,
            Some(_) => {}
            None => {
                inputs += 1;
                input = Some(a);
            }
        }
    }
    // Several inputs: "the developer knows what they are doing".
    let (1, Some(arg)) = (inputs, input) else { return };
    // `*array` is mapped to `inputs` too, and is an array.
    if f.own_token(arg, T::Mul).is_some() {
        return;
    }
    let Some(mut e) = arg_expression(f, arg) else { return };
    // UAST drops an argument's annotations: the argument is what they annotate, and is reported
    // there (measured: `rememberSaveable(@A autoSaver<Int>())` at `autoSaver`).
    while f.tree.k(e) == K::Annotated {
        let Some(inner) = f.tree.last_child(e) else { return };
        e = inner;
    }
    if is_saver(f, e) && !shadowed(f, n, name) {
        // `context.getLocation(argument)`: the argument expression, parentheses included.
        out.report(&REMEMBER_SAVEABLE_SAVER_PARAMETER, n, f.span(e).0, "Passing `Saver` instance to vararg `inputs`");
    }
}

/// Whether an expression's type, as written, is a `Saver`: a call of one of the library's
/// factories, or an object literal that implements `Saver`.
fn is_saver(f: &KtFile, mut e: u32) -> bool {
    while f.tree.k(e) == K::Parenthesized {
        let Some(inner) = f.tree.last_child(e) else { return false };
        e = inner;
    }
    match f.tree.k(e) {
        K::DotQualified => {
            let Some((_, selector)) = qualified_parts(f, e) else { return false };
            f.tree.k(selector) == K::Call && is_factory_call(f, selector)
        }
        K::Call => is_factory_call(f, e),
        K::ObjectLiteral => {
            let Some(list) = f.tree.child(e, K::ObjectDeclaration).and_then(|o| f.tree.child(o, K::SuperTypeList)) else { return false };
            f.tree.children(list).any(|entry| {
                f.tree.child(entry, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)).is_some_and(|user| names_saver(f, user))
            })
        }
        _ => false,
    }
}

fn is_factory_call(f: &KtFile, call: u32) -> bool {
    let Some(name) = callee_name(f, call) else { return false };
    matches!(resolve_call(f, call, name), Some(Callee::Saver | Callee::ListSaver | Callee::MapSaver | Callee::AutoSaver)) && !shadowed(f, call, name)
}

/// Whether a supertype names `androidx.compose.runtime.saveable.Saver`, simply (through the
/// file's imports) or qualified.
fn names_saver(f: &KtFile, user: u32) -> bool {
    match f.tree.first_child(user) {
        Some(c) if f.tree.k(c) == K::NameRef => {
            let simple = f.text(c);
            match imported(f, simple) {
                Some(path) => path == SAVER.as_bytes(),
                None => simple == last_segment(SAVER) && refers_to_type(f, simple, SAVER),
            }
        }
        Some(q) if f.tree.k(q) == K::UserType => {
            f.text(q) == b"androidx.compose.runtime.saveable" && f.tree.children(user).nth(1).is_some_and(|n| f.text(n) == b"Saver")
        }
        _ => false,
    }
}
