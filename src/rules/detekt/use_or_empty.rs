//! detekt `UseOrEmpty` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UseOrEmpty.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every `a ?: b` and reports it when
//!
//! - `b` is a call (a bare one: `kotlin.collections.emptyList()` is no call expression) that the
//!   compiler resolves to `kotlin.collections.emptyList`, `emptySet`, `emptyMap`,
//!   `kotlin.sequences.emptySequence` or `kotlin.emptyArray`, or to `listOf`, `setOf`, `mapOf`,
//!   `sequenceOf`, `arrayOf` with no argument at all (a lambda is one), or is a string with no
//!   entry (`""`, `""""""`);
//! - the type of `a` is marked nullable;
//! - `a`, in parentheses or not, is not an indexing call to an operator function with type
//!   parameters (`c["key"]` where `operator fun <T> get(key: String): List<T>?`);
//! - the type of `a` is a subtype of the class of `b`'s type (`List` for `emptyList()`, `String`
//!   for `""`, nullability not looked at): a `MutableList?` is, a `Collection?` and an `Any?` are
//!   not.
//!
//! The resolver answers each of those with yes, no or unknown, and the rule reports on yes alone.
//! Three things are decided here that the resolver does not do:
//!
//! - the type of an indexing expression `a[i]` is the result of the one `get` that fits (member
//!   functions only: with an extension `get` the compiler may have meant, nothing is said); an
//!   argument whose type is known and is not the parameter's is taken as a sign that an extension
//!   (`Map<out K, V>.get`, which has type parameters) was meant, and nothing is said either;
//! - a name smart cast to a non-null type has that type for the compiler (`if (x != null) x ?:
//!   emptyList()` is not reported; detekt's `expressionType` is the smart cast one): a name that
//!   is tested for `null` or with `is`, assigned, `!!`ed or named in a call with a contract of the
//!   standard library, before it in the function around, is not reported. This looks at syntax
//!   only and says "maybe smart cast" for any such mention, where the compiler follows the flow;
//! - a `Platform` type (from Java) has no mark, so is silent.

use crate::rules::prelude::*;
use crate::sem::infer::Cand;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::{Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseOrEmpty",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `(name, package, class of the result, takes no arguments only)`.
const FUNCTIONS: &[(&str, &str, &str, bool)] = &[
    ("emptyList", "kotlin.collections", "kotlin.collections.List", false),
    ("emptySet", "kotlin.collections", "kotlin.collections.Set", false),
    ("emptyMap", "kotlin.collections", "kotlin.collections.Map", false),
    ("emptySequence", "kotlin.sequences", "kotlin.sequences.Sequence", false),
    ("emptyArray", "kotlin", "kotlin.Array", false),
    ("listOf", "kotlin.collections", "kotlin.collections.List", true),
    ("setOf", "kotlin.collections", "kotlin.collections.Set", true),
    ("mapOf", "kotlin.collections", "kotlin.collections.Map", true),
    ("sequenceOf", "kotlin.sequences", "kotlin.sequences.Sequence", true),
    ("arrayOf", "kotlin", "kotlin.Array", true),
];

/// `isEmptyElement`: the class of the empty value the right side makes, when it is certainly one.
fn empty_class(cx: &mut Sem, right: u32) -> Option<&'static str> {
    let f = cx.f;
    match f.tree.k(right) {
        K::StringTemplate => {
            if f.tree.children(right).next().is_none() {
                Some("kotlin.String")
            } else {
                None
            }
        }
        K::Call => {
            let name = std::str::from_utf8(callee_name(f, right)?).ok()?;
            let &(_, pkg, class, _) = FUNCTIONS.iter().find(|e| e.0 == name)?;
            // `valueArguments` holds the trailing lambda too, and any other argument is no empty
            // call for either kind of function.
            if value_args(f, right).next().is_some() || f.tree.children(right).any(|c| f.tree.k(c) == K::LambdaArgument) {
                return None;
            }
            let cands: Vec<Cand> = cx.call_cands(right).ok()?;
            if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == pkg && &*c.sig.name == name) {
                return None;
            }
            Some(class)
        }
        _ => None,
    }
}

/// The type of an indexing expression `a[i, ...]`, or unknown: that of the one `get` member that
/// fits. A candidate whose parameter is certainly not the argument's type is not one.
fn index_type(cx: &mut Sem, access: u32) -> Option<Ty> {
    let f = cx.f;
    let array = f.tree.first_child(access)?;
    let indices = f.tree.child(access, K::Indices)?;
    let args: Vec<u32> = f.tree.children(indices).collect();
    if args.iter().any(|&a| !is_expression(f.tree.k(a))) {
        return None;
    }
    let recv = cx.type_of(array);
    if !matches!(recv, Ty::Class { null: Null::NotNull, .. }) {
        return None;
    }
    let arg_types: Vec<Ty> = args.iter().map(|&a| cx.type_of(a)).collect();
    let (mems, _) = cx.members(&recv, "get");
    let mut found: Option<(Vec<Ty>, Ty)> = None;
    for m in mems.iter().filter(|m| m.sig.kind == SigKind::Fun && m.sig.recv.is_none() && m.sig.params.len() == args.len() && !m.sig.params.iter().any(|p| p.vararg)) {
        let params: Vec<Ty> = m.sig.params.iter().map(|p| ty::subst(&p.ty, &m.env)).collect();
        let mut fits = true;
        for (at, p) in arg_types.iter().zip(&params) {
            if let (Ty::Class { .. }, Ty::Class { fq, .. }) = (at, p) {
                if cx.as_super(&ty::with_null(at.clone(), Null::NotNull), fq).is_err() {
                    fits = false;
                }
            }
        }
        if !fits {
            continue;
        }
        // A type parameter of the function itself: detekt says "no report".
        if !m.sig.tparams.is_empty() {
            return None;
        }
        let ret = ty::subst(&m.sig.ret, &m.env);
        match &found {
            None => found = Some((params, ret)),
            Some((p, r)) if *p == params && *r == ret => {}
            Some(_) => return None,
        }
    }
    match found?.1 {
        t @ Ty::Class { .. } => Some(t),
        _ => None,
    }
}

/// The type of `a?.let { ... }` when the lambda's last expression has a known type that is not
/// nullable: that type, nullable (the safe call makes it so). The resolver does not infer a type
/// from a lambda's result. `let` is the standard library's, which the resolver says by its name
/// and the lambda argument; a `return` inside the lambda may give another result, so any is
/// refused.
fn let_type(cx: &mut Sem, e: u32) -> Option<Ty> {
    let f = cx.f;
    if f.tree.k(e) != K::SafeQualified {
        return None;
    }
    let call = f.tree.last_child(e).filter(|&c| f.tree.k(c) == K::Call)?;
    if callee_name(f, call)? != b"let" || value_args(f, call).next().is_some() {
        return None;
    }
    let mut lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument);
    let (arg, None) = (lambdas.next()?, lambdas.next()) else { return None };
    let lambda = f.tree.first_child(arg).filter(|&l| f.tree.k(l) == K::Lambda)?;
    if f.tree.descendants(lambda).any(|d| f.tree.k(d) == K::Return) {
        return None;
    }
    let block = f.tree.child(f.tree.first_child(lambda)?, K::Block)?;
    let last = f.tree.last_child(block).filter(|&l| is_expression(f.tree.k(l)))?;
    let cands = cx.call_cands(call).ok()?;
    if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && &*c.sig.owner == "kotlin" && &*c.sig.name == "let") {
        return None;
    }
    match cx.type_of(last) {
        t @ Ty::Class { null: Null::NotNull, .. } => Some(ty::with_null(t, Null::Nullable)),
        _ => None,
    }
}

/// Callees that carry a contract about nullability: after a call to one, a name in its arguments
/// or receiver may have been smart cast.
const CONTRACT_CALLEES: &[&str] = &[
    "require", "check", "assert", "requireNotNull", "checkNotNull", "isNullOrEmpty", "isNullOrBlank", "assertNotNull", "assertNull", "assertTrue", "assertFalse", "assumeTrue", "assumeFalse",
];

/// Whether `left` may have been smart cast to a type that is not nullable by what comes before
/// it in the function around (or the file): the compiler's type of the name is then the smart
/// cast one. Any earlier mention of the name that can bring one counts: compared with `==`, `!=`
/// or assigned, tested with `is`, `!!`, the left side of `?: return`, or in a call to a function with a
/// contract of the standard library (`requireNotNull(x)`, `x.isNullOrEmpty()`). A function of
/// the project with a contract about it is not looked for.
pub(crate) fn may_be_smart_cast(f: &KtFile, left: u32) -> bool {
    let left = deparenthesize(f, left);
    // A call is not stable, so it is never smart cast; neither is an indexing expression.
    if matches!(f.tree.k(left), K::Call | K::ArrayAccess) || (matches!(f.tree.k(left), K::DotQualified | K::SafeQualified) && f.tree.last_child(left).is_some_and(|c| f.tree.k(c) == K::Call)) {
        return false;
    }
    let outer = f.tree.ancestor(left, &[K::Fun, K::PropertyAccessor, K::ClassInitializer, K::SecondaryConstructor]);
    let name = f.text(left);
    let same = |n: u32| f.text(deparenthesize(f, n)) == name;
    // What lies wholly before the expression: flow goes forward, but for a loop's second round,
    // which the compiler does not carry smart casts into.
    for n in outer.unwrap_or(0)..left {
        if f.tree.end[n as usize] > left {
            continue;
        }
        match f.tree.k(n) {
            K::Binary => {
                let op = f.op_kind(n);
                // `x ?: return` leaves `x` not null; `x ?: emptyList()` leaves it as it was.
                let jumps = op == T::Elvis && f.tree.last_child(n).is_some_and(|r| matches!(f.tree.k(r), K::Return | K::Throw | K::Break | K::Continue) || (f.tree.k(r) == K::Call && callee_name(f, r).is_some_and(|c| matches!(c, b"error" | b"TODO" | b"fail"))));
                if (jumps || matches!(op, T::EqEq | T::ExclEq | T::EqEqEq | T::ExclEqEq | T::Eq)) && f.tree.children(n).any(|c| f.tree.k(c) != K::OperationRef && same(c)) {
                    return true;
                }
            }
            K::IsExpr | K::Postfix | K::BinaryWithType => {
                if f.tree.first_child(n).is_some_and(same) {
                    return true;
                }
            }
            K::WhenConditionIsPattern => return true,
            K::When => {
                if f.tree.children(n).any(|c| f.tree.k(c) != K::WhenEntry && same(c)) {
                    return true;
                }
            }
            K::Call => {
                let Some(callee) = callee_name(f, n) else { continue };
                if !CONTRACT_CALLEES.iter().any(|c| c.as_bytes() == callee) {
                    continue;
                }
                let mut carriers: Vec<u32> = value_args(f, n).collect();
                if let Some(q) = f.tree.parent_of(n).filter(|&q| matches!(f.tree.k(q), K::DotQualified | K::SafeQualified)) {
                    carriers.extend(f.tree.first_child(q).filter(|&r| r != n));
                }
                // Any mention counts, in an argument or in a condition it holds.
                let first = name.split(|&b| b == b'.' || b == b'?').next().unwrap_or(name);
                if carriers.iter().any(|&c| f.tree.descendants(c).chain(std::iter::once(c)).any(|d| f.tree.k(d) == K::NameRef && f.text(d) == first)) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.op_kind(n) != T::Elvis {
            return;
        }
        let mut kids = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
        let (Some(left), Some(right)) = (kids.next(), kids.next()) else { return };
        let Some(class) = empty_class(cx, right) else { return };
        let inner = deparenthesize(f, left);
        let left_ty = if f.tree.k(inner) == K::ArrayAccess {
            let Some(t) = index_type(cx, inner) else { return };
            t
        } else {
            match cx.type_of(left) {
                Ty::Unknown => let_type(cx, inner).unwrap_or(Ty::Unknown),
                t => t,
            }
        };
        if !matches!(left_ty, Ty::Class { null: Null::Nullable, .. }) {
            return;
        }
        if may_be_smart_cast(f, left) {
            return;
        }
        if !matches!(cx.as_super(&ty::with_null(left_ty, Null::NotNull), class), Ok(Some(_))) {
            return;
        }
        out.node(f, n, format!("This '?: {}' can be replaced with 'orEmpty()' call", f.text_str(right)));
    }
}
