//! detekt `ErrorUsageWithThrowable` (exceptions).
//!
//! detekt source: detekt-rules-exceptions/src/main/kotlin/dev/detekt/rules/exceptions/ErrorUsageWithThrowable.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression, asks the compiler whether it
//! resolves to the function `kotlin.error` (whatever name it is called by: an `import kotlin.error
//! as fail` counts, and the import hides the name `error`), and reports the first argument
//! (named or not, in parentheses or not) when its type, or one of the supertypes of its type, is
//! `kotlin.Throwable` or `java.lang.Throwable`, nullable or not.
//!
//! Two questions for the resolver, each answered yes, no or unknown; unknown is silent:
//! which function the call is, and whether the argument's type is a subtype of `Throwable`.
//! What the resolver does not say today is a type parameter's bounds and a smart cast, so
//! `error(t)` with `t: T` where `T : Throwable`, and `if (a is Throwable) error(a)`, are misses.
//! A Java declaration's `Throwable!` is not decided either.

use crate::rules::prelude::*;
use crate::sem::ty::{Null, Ty};
use crate::sem::{Sem, SigKind};
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ErrorUsageWithThrowable",
    origin: Origin::Detekt,
    set: "exceptions",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const THROWABLE: &str = "kotlin.Throwable";

/// The names a call to `kotlin.error` may be written with in this file: `error`, and the alias
/// of every import of a function called `error`.
fn names(f: &KtFile) -> HashSet<Vec<u8>> {
    let mut set: HashSet<Vec<u8>> = HashSet::new();
    set.insert(b"error".to_vec());
    let Some(list) = f.tree.child(0, K::ImportList) else { return set };
    for n in f.tree.descendants(list) {
        if f.tree.k(n) != K::ImportDirective {
            continue;
        }
        let text = f.text_str(n);
        let words: Vec<&str> = text.split_whitespace().collect();
        if let [.., path, "as", alias] = words.as_slice() {
            if path.rsplit('.').next().map(|s| s.trim_matches('`')) == Some("error") {
                set.insert(alias.trim_matches('`').as_bytes().to_vec());
            }
        }
    }
    set
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        let names = names(f);
        for n in 0..f.tree.len() {
            if f.tree.k(n) != K::Call {
                continue;
            }
            let Some(callee) = callee_name(f, n) else { continue };
            if !names.contains(callee.strip_prefix(b"`").and_then(|c| c.strip_suffix(b"`")).unwrap_or(callee)) {
                continue;
            }
            // `valueArguments.getOrNull(0)?.getArgumentExpression()`: a trailing lambda is the
            // first argument when there are no others, and is no `Throwable`.
            let Some(arg) = value_args(f, n).next() else { continue };
            let Some(e) = arg_expression(f, arg) else { continue };
            match cx.type_of(e) {
                Ty::Class { null: Null::Platform, .. } => continue,
                t @ Ty::Class { .. } => {
                    if !matches!(cx.as_super(&t, THROWABLE), Ok(Some(_))) {
                        continue;
                    }
                }
                _ => continue,
            }
            let Ok(cands) = cx.call_cands(n) else { continue };
            if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin" && &*c.sig.name == "error") {
                continue;
            }
            out.node(f, e, "Passing `Throwable` in `error` method is ambiguous. Use `error(throwable.message ?: \"No error message provided\")` instead.");
        }
    }
}
