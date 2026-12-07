//! detekt `UnnecessaryApply` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/UnnecessaryApply.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every call expression written `apply`, and reports it
//! (at the callee) when all three hold:
//!
//! - it resolves to `kotlin.apply`;
//! - `hasOnlyOneMemberAccessStatement`: its first trailing lambda (labelled or annotated or not;
//!   `apply({ ... })` has none) has one statement, which is `this`, a name, a call, an index
//!   access or a `.` expression (a `?.` expression, a prefix or postfix operator, parentheses and
//!   any other operator are none of them), or an assignment (`=`, `+=`, `-=`, `*=`, `/=`, `%=`),
//!   of which the left side is looked at instead; and exactly one of the names in that expression
//!   (every simple name below it, the `this` of `this.x` counting as one and the name of a type
//!   or an argument not) is the use of an implicit receiver that is the lambda's own: `foo()` and
//!   `foo` meaning a member or an extension of the receiver of the `apply`, with no receiver
//!   written, or `this` meaning it;
//! - `!receiverIsUsed()`: the call is part of a qualified expression (`.` or `?.`, as selector or
//!   as receiver), which is a statement of a block, whose value is not used. A statement is used
//!   when it is the last of a block that is the value of something that is used: the lambda that
//!   returns anything but Unit, the branch of an `if` or `when` or a `try` that is, but not the
//!   body of a function, a constructor, an initializer or an accessor, nor a loop.
//!
//! The message is `apply can be replaced with let or an if` for a `?.` and `apply expression can be
//! omitted` otherwise.
//!
//! What the resolver is asked: which function the call is, and for each name below the statement
//! which receiver it comes from: the lambda's own (the innermost, whose type the resolver gives
//! for the lambda) or not. A name it cannot place, or one whose place depends on a nested lambda's
//! receiver it does not know, makes the rule say nothing. Whether a lambda returns Unit is known
//! only for the trailing lambda of a call whose last parameter is a function type, and for the
//! initializer of a property with a function type written; otherwise the rule says nothing.

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::ty::Ty;
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryApply",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_qualified(f: &KtFile, n: u32) -> bool {
    matches!(f.tree.k(n), K::DotQualified | K::SafeQualified)
}

/// The labels a lambda can be named by in `this@label`: its own, or else the name of the function
/// it is passed to.
fn lambda_labels(f: &KtFile, lambda: u32) -> Vec<Vec<u8>> {
    let mut top = lambda;
    if let Some(p) = f.tree.parent_of(lambda) {
        if f.tree.k(p) == K::Labeled {
            if let Some(q) = f.tree.child(p, K::LabelQualifier) {
                return vec![f.text(q).iter().copied().filter(|&b| b != b'@').collect()];
            }
            top = p;
        }
    }
    let call = f.tree.parent_of(top).and_then(|p| if f.tree.k(p) == K::LambdaArgument { f.tree.parent_of(p) } else { None });
    call.filter(|&c| f.tree.k(c) == K::Call).and_then(|c| callee_name(f, c)).map(|n| vec![n.to_vec()]).unwrap_or_default()
}

/// Whether a lambda returns Unit, which makes its last statement not a value: `Some(true)`, or
/// `Some(false)` when it returns something, or `None` when that is not known.
fn lambda_returns_unit(cx: &mut Sem, lambda: u32) -> Option<bool> {
    let f = cx.f;
    let mut top = lambda;
    while let Some(p) = f.tree.parent_of(top) {
        if matches!(f.tree.k(p), K::Labeled | K::Annotated) {
            top = p;
        } else {
            break;
        }
    }
    let p = f.tree.parent_of(top)?;
    let result_of = |t: &Ty| -> Option<bool> {
        match t {
            Ty::Class { fq, args, .. } if fq.starts_with("kotlin.Function") || fq.starts_with("kotlin.coroutines.SuspendFunction") => match &args.last()?.ty {
                Ty::Class { fq, .. } => Some(&**fq == "kotlin.Unit"),
                // A type parameter is what the lambda's body gives, which is not Unit.
                Ty::Param { .. } => Some(false),
                Ty::Unknown => None,
            },
            _ => None,
        }
    };
    match f.tree.k(p) {
        K::LambdaArgument => {
            let call = f.tree.parent_of(p).filter(|&c| f.tree.k(c) == K::Call)?;
            let cands = cx.call_cands(call).ok()?;
            let mut answer = None;
            for c in &cands {
                let r = result_of(&c.sig.params.last()?.ty)?;
                if answer.is_some_and(|a| a != r) {
                    return None;
                }
                answer = Some(r);
            }
            answer
        }
        K::Property => {
            let t = f.tree.child(p, K::TypeReference)?;
            let ty = cx.type_of_ref(t);
            result_of(&ty)
        }
        _ => None,
    }
}

/// Whether the value of `e` (a statement of a block, or a branch) is used as an expression.
pub(crate) fn used_as_expression(cx: &mut Sem, e: u32, depth: u32) -> Option<bool> {
    let f = cx.f;
    if depth > 8 {
        return None;
    }
    let p = f.tree.parent_of(e)?;
    match f.tree.k(p) {
        K::Block => {
            if f.tree.last_child(p) != Some(e) {
                return Some(false);
            }
            let owner = f.tree.parent_of(p)?;
            match f.tree.k(owner) {
                K::Fun | K::PropertyAccessor | K::SecondaryConstructor | K::ClassInitializer => Some(false),
                K::Body => Some(false),
                K::FunctionLiteral => {
                    let lambda = f.tree.parent_of(owner)?;
                    lambda_returns_unit(cx, lambda).map(|unit| !unit)
                }
                K::Then | K::Else => {
                    let iff = f.tree.parent_of(owner)?;
                    used_as_expression(cx, iff, depth + 1)
                }
                K::WhenEntry => {
                    let when = f.tree.parent_of(owner)?;
                    used_as_expression(cx, when, depth + 1)
                }
                K::Finally => Some(false),
                K::Catch => {
                    let t = f.tree.parent_of(owner)?;
                    used_as_expression(cx, t, depth + 1)
                }
                K::Try => used_as_expression(cx, owner, depth + 1),
                _ => None,
            }
        }
        // `else if`: the branch of the outer `if`.
        K::Then | K::Else => {
            let iff = f.tree.parent_of(p)?;
            used_as_expression(cx, iff, depth + 1)
        }
        _ => None,
    }
}

/// Where a name comes from, as far as the lambda's receiver `t` is concerned: `Some(true)` when it
/// is the use of that receiver, `Some(false)` when it certainly is not, `None` when that cannot be
/// told.
fn uses_receiver(cx: &mut Sem, r: u32, t: &Ty) -> Option<bool> {
    let f = cx.f;
    let p = f.tree.parent_of(r)?;
    match f.tree.k(p) {
        K::UserType | K::ValueArgumentName => return Some(false),
        K::DotQualified | K::SafeQualified if f.tree.first_child(p) != Some(r) => return Some(false),
        K::CallableRef => return None,
        K::Call if f.tree.first_child(p) == Some(r) => {
            let qualified = f.tree.parent_of(p).filter(|&q| is_qualified(f, q));
            if qualified.is_some_and(|q| f.tree.first_child(q) != Some(p)) {
                return Some(false);
            }
            let cands = cx.call_cands(p).ok()?;
            if cands.is_empty() {
                return None;
            }
            let mut answer = None;
            for c in &cands {
                let one = match (&c.recv, c.sig.kind) {
                    (_, SigKind::Prop) => return None,
                    (None, _) => false,
                    // A member extension has two receivers, and the dispatch one is the answer.
                    (Some(_), _) if c.sig.member && c.sig.recv.is_some() => return None,
                    (Some(rt), _) => rt == t,
                };
                if answer.is_some_and(|a| a != one) {
                    return None;
                }
                answer = Some(one);
            }
            answer
        }
        _ => {
            let name = f.text(r);
            let name = name.strip_prefix(b"`").and_then(|n| n.strip_suffix(b"`")).unwrap_or(name);
            match cx.resolve_value(r, name) {
                Val::Local(Local::Fun(_)) => None,
                Val::Local(_) => Some(false),
                Val::Member(m) => {
                    let (mems, complete) = cx.members(t, &String::from_utf8_lossy(name));
                    if mems.iter().any(|x| x.sig.kind == SigKind::Prop && x.sig.owner == m.sig.owner && x.sig.name == m.sig.name) {
                        Some(true)
                    } else if complete {
                        Some(false)
                    } else {
                        None
                    }
                }
                Val::Top(sigs) if sigs.iter().all(|s| s.recv.is_none()) => Some(false),
                Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) => Some(false),
                _ => None,
            }
        }
    }
}

/// Whether a lambda between the name `d` and the `apply`'s own has a receiver of the type `t`:
/// the name found at a level of that type is then that lambda's, not the `apply`'s. `None` when a
/// lambda in between is not known.
fn nested_receiver_is(cx: &mut Sem, d: u32, lambda: u32, t: &Ty) -> Option<bool> {
    let f = cx.f;
    let mut a = f.tree.parent_of(d);
    while let Some(x) = a {
        if x == lambda {
            return Some(false);
        }
        if f.tree.k(x) == K::Lambda {
            let sig = cx.lambda_sig(x);
            if !sig.known {
                return None;
            }
            if sig.recv.as_ref() == Some(t) {
                return Some(true);
            }
        }
        a = f.tree.parent_of(x);
    }
    Some(false)
}

/// How many names below `root` are the use of the lambda's receiver, or `None` when one cannot be
/// placed.
fn count_receiver_uses(cx: &mut Sem, root: u32, lambda: u32, t: &Ty) -> Option<u32> {
    let f = cx.f;
    let mut count = 0;
    let nodes: Vec<u32> = std::iter::once(root).chain(f.tree.descendants(root)).collect();
    for d in nodes {
        match f.tree.k(d) {
            K::NameRef => {
                // The name of a type or an annotation.
                if f.tree.ancestor(d, &[K::TypeReference, K::Annotation, K::AnnotationEntry]).is_some_and(|a| a > root || a == root) {
                    continue;
                }
                if uses_receiver(cx, d, t)? && !nested_receiver_is(cx, d, lambda, t)? {
                    count += 1;
                }
            }
            K::Super => return None,
            K::This => {
                if let Some(q) = f.tree.child(d, K::LabelQualifier) {
                    let label: Vec<u8> = f.text(q).iter().copied().filter(|&b| b != b'@').collect();
                    if lambda_labels(f, lambda).iter().any(|l| *l == label) {
                        count += 1;
                        continue;
                    }
                    // The label of a class around: not the lambda's receiver.
                    let mut a = f.tree.parent_of(lambda);
                    let mut found = false;
                    while let Some(x) = a {
                        if matches!(f.tree.k(x), K::Class | K::ObjectDeclaration) && f.name(x) == Some(&label[..]) {
                            found = true;
                            break;
                        }
                        a = f.tree.parent_of(x);
                    }
                    if !found {
                        return None;
                    }
                    continue;
                }
                // An unlabelled `this` is the innermost receiver: the lambda's, unless something
                // between sets another up.
                let mut a = f.tree.parent_of(d);
                while let Some(x) = a {
                    if x == root || d == root {
                        break;
                    }
                    if matches!(f.tree.k(x), K::Lambda | K::ObjectLiteral | K::Class | K::ObjectDeclaration | K::Fun) {
                        return None;
                    }
                    a = f.tree.parent_of(x);
                }
                count += 1;
            }
            _ => {}
        }
    }
    Some(count)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if callee_name(f, n) != Some(b"apply") {
            return;
        }
        // `hasOnlyOneMemberAccessStatement`, the syntax of it.
        let Some(arg) = f.tree.children(n).find(|&c| f.tree.k(c) == K::LambdaArgument) else { return };
        let mut lambda = match f.tree.first_child(arg) {
            Some(l) => l,
            None => return,
        };
        while matches!(f.tree.k(lambda), K::Labeled | K::Annotated) {
            let Some(l) = f.tree.last_child(lambda) else { return };
            lambda = l;
        }
        if f.tree.k(lambda) != K::Lambda {
            return;
        }
        let Some(body) = f.tree.first_child(lambda).and_then(|lit| f.tree.child(lit, K::Block)) else { return };
        let mut stmts = f.tree.children(body);
        let (Some(statement), None) = (stmts.next(), stmts.next()) else { return };
        let root = if f.tree.k(statement) == K::Binary {
            if !matches!(f.op_kind(statement), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq) {
                return;
            }
            match f.tree.first_child(statement) {
                Some(l) => l,
                None => return,
            }
        } else if matches!(f.tree.k(statement), K::This | K::NameRef | K::Call | K::ArrayAccess | K::CollectionLiteral | K::DotQualified) {
            statement
        } else {
            return;
        };
        // `receiverIsUsed`, the syntax of it: a qualified expression that is a statement of a block.
        let Some(qualified) = f.tree.parent_of(n).filter(|&q| is_qualified(f, q)) else { return };
        let Some(scope) = f.tree.parent_of(qualified) else { return };
        if f.tree.k(scope) != K::Block {
            return;
        }
        // Which function it is.
        let Ok(cands) = cx.call_cands(n) else { return };
        if cands.is_empty() || !cands.iter().all(|c| c.sig.kind == SigKind::Fun && !c.sig.member && c.sig.recv.is_some() && &*c.sig.owner == "kotlin" && &*c.sig.name == "apply") {
            return;
        }
        let sig = cx.lambda_sig(lambda);
        let (true, Some(t)) = (sig.known, sig.recv.clone()) else { return };
        if count_receiver_uses(cx, root, lambda, &t) != Some(1) {
            return;
        }
        if used_as_expression(cx, qualified, 0) != Some(false) {
            return;
        }
        let message = if f.tree.k(qualified) == K::SafeQualified { "apply can be replaced with let or an if" } else { "apply expression can be omitted" };
        out.node(f, n, message);
    }
}
