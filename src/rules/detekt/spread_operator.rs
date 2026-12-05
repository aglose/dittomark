//! detekt `SpreadOperator` (performance).
//!
//! detekt source: detekt-rules-performance/src/main/kotlin/dev/detekt/rules/performance/SpreadOperator.kt
//! Default options: {}
//!
//! A rule of the second pass. For every `*expression` in a value argument list (a call's, a
//! super type call's, an enum entry's, a delegation call's, an annotation's), detekt asks the
//! compiler what the expression resolves to, and does not report only when that is
//!
//! - a name that is a `vararg` value parameter (`fun f(vararg a: Int) = g(*a)`: Kotlin does not
//!   copy it again);
//! - a call of a constructor (`*IntArray(3)`, `*Array(2) { "" }`, a typealias's too);
//! - a call of `kotlin.arrayOf`, `emptyArray`, `arrayOfNulls`, or one of the primitive and
//!   unsigned arrays' `...ArrayOf` functions.
//!
//! Everything else is reported, including an expression that does not resolve and one the
//! compiler gives no call (a parenthesized expression, `if`, `when`, `try`, `a ?: b`, `a!!`, a
//! cast, an index): that is where the exact reading comes from, and a finding is at the start of
//! the argument list, once per spread argument in it.
//!
//! The resolver's questions are two: which declaration a name means, and which function or
//! constructor a call is. The rule reports when the answer is known not to be one of the three
//! above, and is silent when it is not known. Two readings of the compiler that were found by
//! the real tool, not by its source: a primary constructor's `vararg val x` is the *property*
//! in an initializer or a body (reported), and the parameter in the arguments of the super type
//! call (not); and a lambda's or a local function's parameter of the same name hides the
//! `vararg` one.

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "SpreadOperator",
    origin: Origin::Detekt,
    set: "performance",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `ArrayFqNames.ARRAY_CALL_FQ_NAMES` and `kotlin.arrayOfNulls`, all in the package `kotlin`.
const ARRAY_FUNCTIONS: &[&str] = &[
    "arrayOf",
    "emptyArray",
    "arrayOfNulls",
    "booleanArrayOf",
    "byteArrayOf",
    "charArrayOf",
    "doubleArrayOf",
    "floatArrayOf",
    "intArrayOf",
    "longArrayOf",
    "shortArrayOf",
    "ubyteArrayOf",
    "uintArrayOf",
    "ulongArrayOf",
    "ushortArrayOf",
];

/// Whether a value argument is `*expression`.
fn is_spread(f: &KtFile, arg: u32) -> bool {
    let first = f.tok(f.tree.tok_start[arg as usize]).kind;
    if first == T::Mul {
        return true;
    }
    is_named_arg(f, arg) && f.own_token(arg, T::Mul).is_some()
}

/// Whether the argument expression is copied for detekt (`Some(true)`: reported), is not, or
/// cannot be told (`None`).
fn copies(cx: &mut Sem, e: u32) -> Option<bool> {
    let f = cx.f;
    match f.tree.k(e) {
        K::NameRef => name_copies(cx, e),
        K::Call => call_copies(cx, e),
        K::DotQualified | K::SafeQualified => {
            let selector = f.tree.last_child(e)?;
            match f.tree.k(selector) {
                K::Call => call_copies(cx, selector),
                // A property, whatever its qualifier: never a parameter.
                K::NameRef => Some(true),
                _ => None,
            }
        }
        // The compiler gives these no call to a constructor or an array function.
        K::Parenthesized | K::If | K::When | K::Try | K::Binary | K::Postfix | K::BinaryWithType | K::ArrayAccess => Some(true),
        _ => None,
    }
}

/// A name: reported unless it is a `vararg` value parameter.
fn name_copies(cx: &mut Sem, e: u32) -> Option<bool> {
    let f = cx.f;
    let name = f.text(e);
    match cx.resolve_value(e, name) {
        Val::Local(Local::Var(node)) => Some(!(f.tree.k(node) == K::ValueParameter && f.has_modifier(node, Soft::Vararg))),
        Val::Local(Local::CtorParam(p)) => {
            if !f.has_modifier(p, Soft::Vararg) {
                return Some(true);
            }
            // A `vararg val`: the property, except in the super type call's arguments.
            let is_property = f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some();
            let in_super_call = f.tree.ancestor(e, &[K::SuperTypeCallEntry, K::EnumEntry]).is_some();
            Some(is_property && !in_super_call)
        }
        Val::Local(Local::It(_) | Local::Field) => Some(true),
        Val::Member(_) | Val::NodeMember(_) | Val::Top(_) => Some(true),
        _ => None,
    }
}

/// A call: not reported when it is a constructor or an array function.
fn call_copies(cx: &mut Sem, call: u32) -> Option<bool> {
    let cands = cx.call_cands(call).ok()?;
    if cands.is_empty() {
        return None;
    }
    let mut verdict: Option<bool> = None;
    for c in &cands {
        let skips = match c.sig.kind {
            SigKind::Ctor => true,
            SigKind::Fun => !c.sig.member && &*c.sig.owner == "kotlin" && ARRAY_FUNCTIONS.contains(&&*c.sig.name),
            SigKind::Prop => return None,
        };
        match verdict {
            None => verdict = Some(!skips),
            Some(v) if v == !skips => {}
            Some(_) => return None,
        }
    }
    verdict
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::ValueArgument]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if !is_spread(f, n) {
            return;
        }
        let Some(list) = f.tree.parent_of(n).filter(|&p| f.tree.k(p) == K::ValueArgumentList) else { return };
        let Some(e) = arg_expression(f, n) else { return };
        if copies(cx, e) == Some(true) {
            out.node(f, list, "Used in this way a spread operator causes a full copy of the array to be created before calling a method. This may result in a performance penalty.");
        }
    }
}
