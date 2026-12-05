//! detekt `InstanceOfCheckForException` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/InstanceOfCheckForException.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every `catch` section and looks at each expression
//! below its body: an `is` or `!is` check, or an unsafe cast `as` (not `as?`), whose left side is
//! a name with the text of the catch parameter's name (the name is not resolved: a variable of
//! that name that is something else counts too). It is reported when the checked type is a
//! subtype of the catch parameter's type (the same type is) and is not
//! `kotlinx.coroutines.CancellationException`, which is `java.util.concurrent.CancellationException`
//! where kotlinx-coroutines is on the classpath, and is no exception where it is not.
//!
//! detekt does not call `super` in `visitCatchSection`, so a `catch` section inside another one's
//! body is never visited as a section: the checks in its body belong to the outer section, and
//! to the outer parameter's name and type, alone.
//!
//! The one question for the resolver is whether a type is a subtype of another, answered yes, no
//! or unknown. Unknown is silent: a type that did not resolve, and a type parameter (whose
//! bound the resolver does not look at; `e is T` with `T : Exception`).

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "InstanceOfCheckForException",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const CANCELLATION_EXCEPTION: &str = "kotlinx.coroutines.CancellationException";

/// `rightType.isSubtypeOf(catchType) && !(rightType semanticallyEquals CancellationException)`:
/// yes, no, or unknown (`None`).
fn is_reported_type(cx: &mut Sem, right: &Ty, catch: &Ty) -> Option<bool> {
    let (Ty::Class { fq: rfq, null: rnull, .. }, Ty::Class { fq: cfq, null: cnull, .. }) = (right, catch) else { return None };
    if *rnull == Null::Platform || *cnull != Null::NotNull {
        return None;
    }
    // A nullable type is no subtype of a type that is not.
    let subtype = if *rnull == Null::Nullable {
        false
    } else if &**rfq == "kotlin.Nothing" {
        true
    } else {
        match cx.as_super(right, cfq) {
            Ok(Some(_)) => true,
            Err(()) => false,
            Ok(None) => return None,
        }
    };
    if !subtype {
        return Some(false);
    }
    // `findTypeAlias(CANCELLATION_EXCEPTION_CLASS_ID)?.defaultType`: null without the library.
    if cx.w.has_cp {
        if let Some(Ty::Class { fq, null: Null::NotNull, .. }) = cx.w.cp.typealias(CANCELLATION_EXCEPTION) {
            if fq == *rfq {
                return Some(false);
            }
        }
    }
    Some(true)
}

impl Rule {
    fn check(&self, cx: &mut Sem, catch: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(param) = f.tree.child(catch, K::ValueParameterList).and_then(|l| f.tree.child(l, K::ValueParameter)) else { return };
        let (Some(name), Some(catch_ref), Some(body)) = (f.name_node(param), f.tree.child(param, K::TypeReference), f.tree.last_child(catch).filter(|&b| f.tree.k(b) == K::Block)) else { return };
        let name = f.text(name);
        let mut catch_type: Option<Ty> = None;
        for d in f.tree.descendants(body) {
            let right = match f.tree.k(d) {
                K::IsExpr => f.tree.child(d, K::TypeReference),
                K::BinaryWithType if f.op_kind(d) == T::As => f.tree.child(d, K::TypeReference),
                _ => continue,
            };
            if !f.tree.first_child(d).is_some_and(|l| f.tree.k(l) == K::NameRef && f.text(l) == name) {
                continue;
            }
            let Some(right) = right else { continue };
            let catch_type = catch_type.get_or_insert_with(|| cx.type_of_ref(catch_ref)).clone();
            let right_type = cx.type_of_ref(right);
            if is_reported_type(cx, &right_type, &catch_type) == Some(true) {
                out.node(f, d, "Instead of catching for a general exception type and checking for a specific exception type, use multiple catch blocks.");
            }
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Catch]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        // Not visited as a section: see the head of the file.
        if cx.f.tree.ancestor(n, &[K::Catch]).is_some() {
            return;
        }
        self.check(cx, n, out);
    }
}
