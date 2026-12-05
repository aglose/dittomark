//! detekt `ExplicitCollectionElementAccessMethod` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ExplicitCollectionElementAccessMethod.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every `a.b(...)` (a `.`, not a `?.`) whose selector is a
//! call, and reports the whole qualified expression when the call is
//!
//! - `get(...)` with at least one value argument (a trailing lambda is one), none of them a spread,
//!   resolving to an operator function that can be called with that many arguments (the number of
//!   parameters without a default or a `vararg`, up to the number of parameters, or any number
//!   with a `vararg`), every type parameter of which is the type of some parameter (written
//!   exactly, not nullable); or
//! - `set(...)` with at least two value arguments, with the same conditions; or
//! - `put(...)` with exactly two value arguments, resolving to a member of a class that is a
//!   subtype of `kotlin.collections.Map`,
//!
//! and, for `set` and `put`, the result is not used: the qualified expression is a statement of a
//! block (not the body of an `if` or `when` branch without braces) and is not the last statement
//! of a lambda, unless that lambda returns Unit.
//!
//! A function of Java is an operator for the compiler when it has an operator's name and shape,
//! but detekt only suggests the index for `java.util.ArrayList`, `HashMap` and `LinkedHashMap`;
//! Kotlin libraries and sources say themselves which functions are operators. The resolver
//! answers which functions the call may mean and the types of parameters; the rule reports on yes
//! alone.
//!
//! Two things it does not do: it does not know when a lambda returns Unit unless the function it is
//! the last argument of says so in its signature (`action: () -> Unit`), and it does not know
//! Java sources.

use crate::rules::prelude::*;
use crate::sem::infer::Cand;
use crate::sem::stub::flag;
use crate::sem::ty::Ty;
use crate::sem::{Sem, SigKind};
use crate::classpath::Null;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ExplicitCollectionElementAccessMethod",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

const MESSAGE: &str = "Prefer usage of the indexed access operator [] for map element access or insert methods.";

/// The Java classes whose `get` and `set` detekt suggests the index for.
const JAVA_COLLECTIONS: &[&str] = &["java.util.ArrayList", "java.util.HashMap", "java.util.LinkedHashMap"];

fn is_spread(f: &KtFile, arg: u32) -> bool {
    let first = f.tok(f.tree.tok_start[arg as usize]).kind;
    if first == T::Mul {
        return true;
    }
    is_named_arg(f, arg) && f.own_token(arg, T::Mul).is_some()
}

/// The functions the call may mean, when it is certain they are all of one kind: a member's if
/// there is one (a member wins over an extension), else the extensions'.
fn functions(cx: &mut Sem, call: u32) -> Option<Vec<Cand>> {
    let cands = cx.call_cands(call).ok()?;
    let members: Vec<Cand> = cands.iter().filter(|c| c.sig.member).cloned().collect();
    let chosen = if members.is_empty() { cands } else { members };
    (!chosen.is_empty() && chosen.iter().all(|c| c.sig.kind == SigKind::Fun)).then_some(chosen)
}

/// `canReplace` and `shouldReplace` for one function and `count` arguments.
fn can_replace(c: &Cand, count: usize) -> bool {
    let s = &c.sig;
    // `isOperator`; of Java, only the three classes pass `shouldReplace` (and for them the
    // compiler says operator).
    let operator = if s.flags & flag::OPERATOR != 0 { true } else { JAVA_COLLECTIONS.contains(&&*s.owner) };
    if !operator {
        return false;
    }
    let required = s.params.iter().filter(|p| !p.vararg && !p.has_default).count();
    let max = if s.params.iter().any(|p| p.vararg) { usize::MAX } else { s.params.len() };
    if count < required || count > max {
        return false;
    }
    // `paramTypeNames.containsAll(typeParameterNames)`.
    s.tparams.iter().all(|t| s.params.iter().any(|p| matches!(&p.ty, Ty::Param { name, null: Null::NotNull } if **name == **t)))
}

/// The `unusedReturnValue` of detekt: `Some(true)` when the value is not used.
fn unused_return_value(cx: &mut Sem, qualified: u32) -> Option<bool> {
    let f = cx.f;
    let block = f.tree.parent_of(qualified).filter(|&b| f.tree.k(b) == K::Block);
    let Some(block) = block else { return Some(false) };
    let Some(lit) = f.tree.parent_of(block).filter(|&l| f.tree.k(l) == K::FunctionLiteral) else { return Some(true) };
    if f.tree.last_child(block) != Some(qualified) {
        return Some(true);
    }
    // The last statement of a lambda: used unless the lambda returns Unit.
    let lambda = f.tree.parent_of(lit)?;
    let arg = f.tree.parent_of(lambda)?;
    if f.tree.k(arg) != K::LambdaArgument {
        return None;
    }
    let call = f.tree.parent_of(arg)?;
    if f.tree.k(call) != K::Call {
        return None;
    }
    let cands = cx.call_cands(call).ok()?;
    let mut answer = None;
    for c in &cands {
        // A trailing lambda is the last parameter's.
        let p = c.sig.params.last()?;
        let r = match &p.ty {
            Ty::Class { fq, args, .. } if fq.starts_with("kotlin.Function") || fq.starts_with("kotlin.coroutines.SuspendFunction") => match args.last()?.ty.clone() {
                Ty::Class { fq, .. } => &*fq == "kotlin.Unit",
                _ => return None,
            },
            _ => return None,
        };
        if answer.is_some_and(|a| a != r) {
            return None;
        }
        answer = Some(r);
    }
    answer
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::DotQualified]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some((_, call)) = qualified_parts(f, n) else { return };
        if f.tree.k(call) != K::Call {
            return;
        }
        let name = match callee_name(f, call) {
            Some(b"get") => "get",
            Some(b"set") => "set",
            Some(b"put") => "put",
            _ => return,
        };
        let args: Vec<u32> = value_args(f, call).collect();
        let lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
        let count = args.len() + lambdas;
        match name {
            "get" => {
                if count == 0 || args.iter().any(|&a| is_spread(f, a)) {
                    return;
                }
                let Some(fs) = functions(cx, call) else { return };
                if !fs.iter().all(|c| &*c.sig.name == "get" && can_replace(c, count)) {
                    return;
                }
            }
            "set" => {
                if count < 2 {
                    return;
                }
                let Some(fs) = functions(cx, call) else { return };
                if !fs.iter().all(|c| &*c.sig.name == "set" && can_replace(c, count)) {
                    return;
                }
                if unused_return_value(cx, n) != Some(true) {
                    return;
                }
            }
            _ => {
                if count != 2 {
                    return;
                }
                let Some(fs) = functions(cx, call) else { return };
                if !fs.iter().all(|c| c.sig.member && &*c.sig.name == "put") {
                    return;
                }
                for c in &fs {
                    let t = cx.self_type(&c.sig.owner);
                    if !matches!(cx.as_super(&t, "kotlin.collections.Map"), Ok(Some(_))) {
                        return;
                    }
                }
                if unused_return_value(cx, n) != Some(true) {
                    return;
                }
            }
        }
        out.node(f, n, MESSAGE);
    }
}
