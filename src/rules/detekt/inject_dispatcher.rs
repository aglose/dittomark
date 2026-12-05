//! detekt `InjectDispatcher` (coroutines).
//!
//! detekt source: detekt-rules-coroutines/src/main/kotlin/dev/detekt/rules/coroutines/InjectDispatcher.kt
//! Default options: {"dispatcherNames": ["IO", "Default", "Unconfined"]}
//!
//! A rule of the second pass. detekt visits every simple name whose text is one of
//! `dispatcherNames` and asks the compiler for the name's type: a subtype of
//! `kotlinx.coroutines.CoroutineDispatcher` (nullable or not: `isSubtypeOf(ClassId)` does not
//! look at nullability) is reported, unless
//!
//! - the name is anywhere inside a parameter (a default value, a lambda in one, an object in one)
//!   or a constructor delegation call (`constructor() : this(Dispatchers.IO)`);
//! - the name has a receiver whose text is the name of a parameter of the class around (a
//!   property parameter, else any constructor's) or of the function around, and that
//!   parameter's type is written as the receiver's fully qualified class name
//!   (`dispatchers: com.example.MyDispatchers`). The short name never matches, so this is rare.
//!
//! Here the name's type is known or the name is not reported. The names the compiler gives no
//! expression type (an import's, a type's, an argument's name, a callable reference's, a callee)
//! are not asked about. Where the receiver exemption may apply and this code cannot tell that it
//! does not, nothing is reported.

use crate::rules::prelude::*;
use crate::sem::ty::{self, Null, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "InjectDispatcher",
    origin: Origin::Detekt,
    set: "coroutines",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const COROUTINE_DISPATCHER: &str = "kotlinx.coroutines.CoroutineDispatcher";

pub struct Rule {
    names: Vec<Vec<u8>>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { names: Vec::new() };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// `getReferencedName()`: the name without backticks.
fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

/// Whether the compiler gives the name `n` an expression type at all: not in an import or the
/// package directive, not a type's or an annotation's name, not an argument's name, not in a
/// callable reference or class literal, not a call's callee, not the target of an assignment.
fn is_value(f: &KtFile, n: u32) -> bool {
    if f.tree.ancestor(n, &[K::ImportDirective, K::PackageDirective]).is_some() {
        return false;
    }
    let Some(p) = f.tree.parent_of(n) else { return false };
    match f.tree.k(p) {
        K::UserType | K::ValueArgumentName | K::CallableRef | K::ClassLiteral | K::LabelQualifier => false,
        K::Call => f.tree.first_child(p) != Some(n),
        _ => !is_assigned(f, n),
    }
}

/// Whether `n` (or the qualified expression it ends) is the left side of an assignment.
fn is_assigned(f: &KtFile, n: u32) -> bool {
    let mut e = n;
    if let Some(p) = f.tree.parent_of(n) {
        if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(n) {
            e = p;
        }
    }
    let Some(b) = f.tree.parent_of(e) else { return false };
    f.tree.k(b) == K::Binary
        && f.tree.first_child(b) == Some(e)
        && matches!(f.op_kind(b), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq)
}

/// `getStrictParentOfType<KtParameter>() != null || getStrictParentOfType<KtConstructorDelegationCall>() != null`.
fn is_used_as_parameter(f: &KtFile, n: u32) -> bool {
    f.tree.ancestor(n, &[K::ValueParameter, K::ConstructorDelegationCall]).is_some()
}

/// The type of the expression the name is: `a.IO` is the property's type (the qualified
/// expression's, which is the same class), `IO` alone what it resolves to.
fn type_of_name(cx: &mut Sem, n: u32) -> Ty {
    let f = cx.f;
    match f.tree.parent_of(n) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.first_child(p) != Some(n) => cx.type_of(p),
        _ => cx.type_of(n),
    }
}

/// Yes, no, or unknown (`None`): whether a type is a subtype of `CoroutineDispatcher`.
fn is_dispatcher(cx: &mut Sem, t: &Ty) -> Option<bool> {
    let t = ty::with_null(t.clone(), Null::NotNull);
    match t {
        Ty::Class { .. } => match cx.as_super(&t, COROUTINE_DISPATCHER) {
            Ok(Some(_)) => Some(true),
            Err(()) => Some(false),
            Ok(None) => None,
        },
        _ => None,
    }
}

/// The type text of a parameter, as `KtTypeReference.getTypeText()` gives it (without blanks).
fn type_text(f: &KtFile, param: u32) -> Option<Vec<u8>> {
    let tr = f.tree.child(param, K::TypeReference)?;
    Some(f.text(tr).iter().copied().filter(|b| !b.is_ascii_whitespace()).collect())
}

/// The parameters detekt's `isReceiverNotInjected` compares with: in the class around, the
/// property `findPropertyByName(receiver)` finds if it is a parameter, and the first constructor
/// parameter of that name; in the function around, its parameter of that name.
fn receiver_params(f: &KtFile, n: u32, receiver: &[u8]) -> Vec<u32> {
    let mut out = Vec::new();
    let named = |p: &u32| f.name_node(*p).map(|nm| f.text(nm)) == Some(receiver);
    if let Some(class) = f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration, K::EnumEntry]) {
        let body = f.tree.child(class, K::ClassBody);
        let primary = f.tree.child(class, K::PrimaryConstructor);
        let body_prop = body.is_some_and(|b| f.tree.children(b).any(|d| f.tree.k(d) == K::Property && f.name_node(d).map(|nm| f.text(nm)) == Some(receiver)));
        if !body_prop {
            if let Some(pc) = primary {
                out.extend(value_params(f, pc).filter(|p| named(p) && (f.own_token(*p, T::Val).is_some() || f.own_token(*p, T::Var).is_some())).take(1));
            }
        }
        let ctors = primary.into_iter().chain(body.into_iter().flat_map(|b| f.tree.children(b).filter(|&d| f.tree.k(d) == K::SecondaryConstructor)));
        if let Some(p) = ctors.into_iter().find_map(|c| value_params(f, c).find(named)) {
            out.push(p);
        }
    }
    if let Some(fun) = f.tree.ancestor(n, &[K::Fun]) {
        out.extend(value_params(f, fun).find(named));
    }
    out
}

/// Whether the receiver exemption may apply: `None` is "cannot tell".
fn receiver_injected(cx: &mut Sem, n: u32) -> Option<bool> {
    let f = cx.f;
    let p = f.tree.parent_of(n)?;
    if !matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) || f.tree.first_child(p) == Some(n) {
        return Some(false);
    }
    let recv = f.tree.first_child(p)?;
    let params = receiver_params(f, n, f.text(recv));
    if params.is_empty() {
        return Some(false);
    }
    let rt = cx.type_of(recv);
    let fq = ty::fq_of(&rt).map(|s| s.as_bytes().to_vec());
    for &param in &params {
        let Some(text) = type_text(f, param) else { continue };
        match &fq {
            Some(fq) if *fq == text => return Some(true),
            // A qualified name that is not the class this code found may still be the one the
            // compiler finds (an alias, a nested class written otherwise).
            Some(_) if text.contains(&b'.') => return None,
            Some(_) => {}
            None => return None,
        }
    }
    Some(false)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.names = cfg.list("dispatcherNames", &["IO", "Default", "Unconfined"]).into_iter().map(String::into_bytes).collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::NameRef]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let name = unquote(f.text(n));
        if !self.names.iter().any(|d| d == name) || !is_value(f, n) || is_used_as_parameter(f, n) {
            return;
        }
        let t = type_of_name(cx, n);
        if is_dispatcher(cx, &t) != Some(true) {
            return;
        }
        if receiver_injected(cx, n) != Some(false) {
            return;
        }
        out.node(f, n, format!("Dispatcher {} is used without dependency injection.", String::from_utf8_lossy(name)));
    }
}
