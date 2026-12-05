//! detekt `UnusedPrivateFunction` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedPrivateFunction.kt
//! Default options: {"allowedNames": ""}
//!
//! A rule of the second pass. detekt collects the file's private named functions (not those
//! whose nearest enclosing `KtClass` is an interface) by name, and every reference of the file by
//! the name it is written with: a name reference (`foo`, in an expression, a type, an import or
//! the package directive alike), an operation (`+`, `in`, an infix `foo`), and an indexing
//! (`get`). Then, name by name:
//!
//! - **One function, not an operator**: reported when no reference has its name. Nothing is
//!   resolved, and here neither.
//! - **Several functions of that name, or an operator**: each reference is resolved, and a
//!   function no reference resolves to is reported. An operator's references include the
//!   operations that stand for it (`+` and `+=` for `plus`, `in` and `!in` for `contains`, the
//!   calls that resolve to an `invoke`, every property delegate for `getValue`, `setValue` and
//!   `provideDelegate`). `compareTo`, `equals`, `set`, `iterator` and `componentN` have no such
//!   operation in detekt's table, and are reported when only used through their operators.
//!
//! In the second case a reference here counts as one to a function unless it certainly means
//! something else (a type's name, an argument's name, a member of another class, a call whose
//! candidates do not include the function and whose arguments it cannot take); a reference this
//! code cannot resolve counts, and the function is not reported. detekt reports a function whose
//! references it fails to resolve (inside an `actual` class, for one); those are misses here.
//! The others need what the resolver does not do: choosing the most specific of overloads that
//! all fit (`invoke(Int)` over `invoke(Int?)`), a member winning over an extension of the same
//! signature (`1 - 2` and `Int.minus`), smart casts, a callable reference's expected type, the
//! type of an arithmetic argument, and what `by lazy { … }` delegates to.

use crate::rules::prelude::*;
use crate::sem::infer::{Cand as CallCand, Qual};
use crate::sem::ty::{cls, Null, Ty};
use crate::sem::Sem;
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnusedPrivateFunction",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["unused"],
};

pub struct Rule {
    allowed_names: Option<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_names: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

/// A reference detekt files under a name.
#[derive(Clone, Copy)]
enum Ref {
    /// A `KtNameReferenceExpression` of the tree.
    Name(u32),
    /// A name in an import directive (the directive), which may mean a top-level function.
    Import(u32),
    /// A name in the package directive: a package.
    Package,
    /// A `KtOperationReferenceExpression`: its node.
    Op(u32),
    /// `a[i]`, filed under `get`: the `ArrayAccess`.
    Index(u32),
    /// A call that may resolve to an `invoke` operator.
    Invoke(u32),
    /// A property delegate, for `getValue`, `setValue` and `provideDelegate`.
    Delegate(u32),
}

/// `OperatorConventions.getOperationSymbolForName`'s token for an operator's name, as text.
fn operation_of(name: &[u8]) -> Option<&'static [u8]> {
    Some(match name {
        b"times" => b"*",
        b"plus" | b"unaryPlus" => b"+",
        b"minus" | b"unaryMinus" => b"-",
        b"div" => b"/",
        b"rem" => b"%",
        b"rangeTo" => b"..",
        b"rangeUntil" => b"..<",
        b"inc" => b"++",
        b"dec" => b"--",
        b"not" => b"!",
        b"timesAssign" => b"*=",
        b"divAssign" => b"/=",
        b"remAssign" => b"%=",
        b"plusAssign" => b"+=",
        b"minusAssign" => b"-=",
        _ => return None,
    })
}

/// The class-like node whose private members `fun` is one of, as far as where it is seen goes:
/// a companion object's are seen in the class around it. `None`: the whole file.
fn visibility_scope(f: &KtFile, fun: u32) -> Option<u32> {
    let mut scope = super::unused_private_property::owner_of(f, fun)?;
    while f.tree.k(scope) == K::ObjectDeclaration && is_companion(f, scope) {
        match f.tree.ancestor(scope, &[K::Class, K::ObjectDeclaration, K::EnumEntry]) {
            Some(outer) => scope = outer,
            None => break,
        }
    }
    Some(scope)
}

/// `getStrictParentOfType<KtClass>()?.isInterface()`: the nearest class or enum entry around it
/// (objects are no `KtClass`) is an interface.
fn in_interface(f: &KtFile, fun: u32) -> bool {
    f.tree.ancestor(fun, &[K::Class, K::EnumEntry]).is_some_and(|c| f.tree.k(c) == K::Class && is_interface(f, c))
}

/// A private function of the file, and what is known of it.
struct Fun {
    node: u32,
    scope: Option<u32>,
}

impl Fun {
    fn in_scope(&self, f: &KtFile, n: u32) -> bool {
        self.scope.is_none_or(|s| f.tree.descendants(s).contains(&n))
    }
}

/// Whether a call of this shape can mean the function `fun` of the tree, by its parameters.
fn fits_shape(f: &KtFile, fun: u32, call: u32) -> bool {
    let params: Vec<u32> = value_params(f, fun).collect();
    let vararg = params.iter().any(|&p| f.has_modifier(p, Soft::Vararg));
    let mut given = 0;
    for a in value_args(f, call) {
        given += 1;
        if let Some(n) = f.tree.child(a, K::ValueArgumentName) {
            let name = unquote(f.text(n));
            if !params.iter().any(|&p| f.name(p).map(unquote) == Some(name)) {
                return false;
            }
        }
    }
    let trailing = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).count();
    given += trailing;
    if !vararg && given > params.len() {
        return false;
    }
    let required = params.iter().filter(|&&p| f.own_token(p, T::Eq).is_none() && !f.has_modifier(p, Soft::Vararg)).count();
    given >= required
}

/// The classes a constant can be: `1` is an `Int`, a `Long`, a `Short` or a `Byte`.
fn constant_classes(f: &KtFile, e: u32) -> Option<&'static [&'static str]> {
    let text = f.text(e);
    Some(match f.tree.k(e) {
        K::StringTemplate => &["kotlin.String"],
        K::BoolConst => &["kotlin.Boolean"],
        K::CharConst => &["kotlin.Char"],
        K::IntConst => {
            let lower = text.to_ascii_lowercase();
            if lower.ends_with(b"u") || lower.ends_with(b"ul") {
                return None;
            }
            if lower.ends_with(b"l") {
                &["kotlin.Long"]
            } else {
                &["kotlin.Int", "kotlin.Long", "kotlin.Short", "kotlin.Byte"]
            }
        }
        K::FloatConst => {
            if text.ends_with(b"f") || text.ends_with(b"F") {
                &["kotlin.Float"]
            } else {
                &["kotlin.Double"]
            }
        }
        _ => return None,
    })
}

/// Final classes: a value whose declared type is one of these is of that class, however it is
/// smart cast.
const FINAL: &[&str] = &["kotlin.String", "kotlin.Int", "kotlin.Long", "kotlin.Short", "kotlin.Byte", "kotlin.Boolean", "kotlin.Char", "kotlin.Double", "kotlin.Float", "kotlin.Unit"];

/// Whether an argument certainly cannot be passed as a parameter of type `p`.
fn arg_cannot_be(cx: &mut Sem, arg: u32, p: &Ty) -> bool {
    let f = cx.f;
    let Ty::Class { fq: pfq, null: pnull, .. } = p else { return false };
    let e = deparenthesize(f, arg);
    if f.tree.k(e) == K::Null {
        return *pnull == Null::NotNull;
    }
    let classes: Vec<String> = match constant_classes(f, e) {
        Some(c) => c.iter().map(|s| s.to_string()).collect(),
        None => match cx.type_of(e) {
            Ty::Class { fq, .. } if FINAL.contains(&&*fq) => vec![fq.to_string()],
            _ => return false,
        },
    };
    classes.iter().all(|c| cx.as_super(&cls(c), pfq).is_err())
}

/// Whether the call certainly cannot mean `fun`: an argument it cannot take.
fn certainly_inapplicable(cx: &mut Sem, fun: u32, call: u32) -> bool {
    let f = cx.f;
    let params: Vec<u32> = value_params(f, fun).collect();
    let mut index = 0usize;
    let mut positional = true;
    let args: Vec<u32> = value_args(f, call).collect();
    for a in args {
        let named = f.tree.child(a, K::ValueArgumentName);
        let spread = f.own_token(a, T::Mul).is_some();
        let param = match named {
            Some(n) => {
                positional = false;
                let name = unquote(f.text(n));
                params.iter().copied().find(|&p| f.name(p).map(unquote) == Some(name))
            }
            None if positional => {
                let i = index;
                index += 1;
                match params.iter().position(|&p| f.has_modifier(p, Soft::Vararg)) {
                    Some(v) if v <= i => params.get(v).copied(),
                    _ => params.get(i).copied(),
                }
            }
            None => None,
        };
        if spread {
            positional = false;
            continue;
        }
        let (Some(param), Some(e)) = (param, arg_expression(f, a)) else { continue };
        let Some(tr) = f.tree.child(param, K::TypeReference) else { continue };
        let pt = cx.type_of_ref(tr);
        if arg_cannot_be(cx, e, &pt) {
            return true;
        }
    }
    // A trailing lambda goes to the last parameter, which cannot be of a final class.
    if f.tree.child(call, K::LambdaArgument).is_some() {
        if let Some(tr) = params.last().and_then(|&p| f.tree.child(p, K::TypeReference)) {
            if let Ty::Class { fq, .. } = cx.type_of_ref(tr) {
                if FINAL.contains(&&*fq) {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether the value of `e` may be smart cast where it is: a stable name (`x`, `this`, `a.b`)
/// that the declaration around it checks with `is` or casts with `as` somewhere.
fn may_be_smart_cast(f: &KtFile, e: u32) -> bool {
    let e = deparenthesize(f, e);
    let stable = |n: u32| matches!(f.tree.k(n), K::NameRef | K::This);
    let ok = match f.tree.k(e) {
        K::NameRef | K::This => true,
        K::DotQualified | K::SafeQualified => f.tree.descendants(e).skip(1).all(|d| stable(d) || matches!(f.tree.k(d), K::DotQualified | K::SafeQualified | K::LabelQualifier)),
        _ => false,
    };
    if !ok {
        return false;
    }
    let text = f.text(e);
    let mut root = e;
    while let Some(p) = f.tree.parent_of(root) {
        if p == 0 {
            break;
        }
        root = p;
    }
    for n in f.tree.descendants(root) {
        match f.tree.k(n) {
            K::IsExpr | K::BinaryWithType => {
                if f.tree.first_child(n).is_some_and(|c| f.text(deparenthesize(f, c)) == text) {
                    return true;
                }
            }
            K::When => {
                let has_is = f.tree.children(n).any(|en| f.tree.k(en) == K::WhenEntry && f.tree.children(en).any(|c| f.tree.k(c) == K::WhenConditionIsPattern));
                if has_is {
                    match f.tree.first_child(n) {
                        Some(s) if f.tree.k(s) == K::Property => {
                            if f.name(s).map(unquote) == Some(unquote(text)) {
                                return true;
                            }
                        }
                        Some(s) if f.tree.k(s) != K::WhenEntry => {
                            if f.text(deparenthesize(f, s)) == text {
                                return true;
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    false
}

/// Whether a value of the expression `e`'s type certainly is no receiver `fun` can be called on:
/// its extension receiver, or the class it is a member of.
fn certainly_not_receiver(cx: &mut Sem, fun: u32, e: u32) -> bool {
    let f = cx.f;
    if may_be_smart_cast(f, e) {
        return false;
    }
    let t = cx.type_of(e);
    if !matches!(t, Ty::Class { .. }) {
        return false;
    }
    let (recv, _) = crate::sem::stub::receiver_and_type(f, fun);
    let target: Option<String> = match recv {
        Some(r) => match cx.type_of_ref(r) {
            Ty::Class { fq, .. } => Some(fq.to_string()),
            _ => return false,
        },
        None => match super::unused_private_property::owner_of(f, fun) {
            Some(owner) => match cx.class_fq_of_node(owner) {
                Some(fq) => Some(fq),
                // A local or anonymous class: a value of a named type is not one, statically.
                None => return true,
            },
            None => return false,
        },
    };
    match target {
        Some(fq) => cx.as_super(&t, &fq).is_err(),
        None => false,
    }
}

/// The types of a function's parameters, if all are written.
fn param_types(cx: &mut Sem, fun: u32) -> Option<Vec<Ty>> {
    let f = cx.f;
    let mut out = Vec::new();
    for p in value_params(f, fun).collect::<Vec<_>>() {
        if f.has_modifier(p, Soft::Vararg) {
            return None;
        }
        let tr = f.tree.child(p, K::TypeReference)?;
        let t = cx.type_of_ref(tr);
        if !matches!(t, Ty::Class { .. }) {
            return None;
        }
        out.push(t);
    }
    Some(out)
}

/// Whether the call `call` may resolve to the function `fun`.
fn call_may_mean(cx: &mut Sem, fun: &Fun, call: u32) -> bool {
    let f = cx.f;
    // Whatever the call means, it cannot pass these arguments to a function that does not take
    // as many, or cannot take one of them.
    if !fits_shape(f, fun.node, call) || certainly_inapplicable(cx, fun.node, call) {
        return false;
    }
    let cands: Vec<CallCand> = match cx.call_cands(call) {
        Ok(c) => c,
        Err(_) => return true,
    };
    let mut found = false;
    for c in &cands {
        match cx.node_of_sig(&c.sig) {
            Some(n) if n == fun.node => found = true,
            Some(_) => {}
            // A function read from its node (of a local or anonymous class, or of a class the
            // stubs do not place), or a value called, has no owner: a member may be it. (A
            // library's function has one.)
            None if c.sig.decl.is_none() && c.sig.owner.is_empty() && fun.scope.is_some() => return true,
            None => {}
        }
    }
    if found {
        return true;
    }
    if let Some(recv) = cx.call_receiver(call) {
        // Every member and extension the receiver's type has by that name was a candidate.
        return may_be_smart_cast(f, recv);
    }
    // The search stopped at a nearer scope than the function's: the compiler goes on only where
    // none there applies, and one that takes the same parameter types applies wherever this one
    // would.
    let Some(mine) = param_types(cx, fun.node) else { return true };
    !cands.iter().any(|c| c.sig.params.len() == mine.len() && !c.sig.params.iter().any(|p| p.vararg) && c.sig.params.iter().zip(&mine).all(|(p, m)| p.ty == *m))
}

/// The operand an operation dispatches on.
fn operand_of(f: &KtFile, op: u32) -> Option<u32> {
    let p = f.tree.parent_of(op)?;
    let operands: Vec<u32> = f.tree.children(p).filter(|&c| f.tree.k(c) != K::OperationRef).collect();
    match f.tree.k(p) {
        K::Binary => {
            if matches!(f.op_kind(p), T::In | T::NotIn) {
                operands.get(1).copied()
            } else {
                operands.first().copied()
            }
        }
        K::Prefix | K::Postfix | K::WhenConditionInRange => operands.first().copied(),
        _ => None,
    }
}

impl Rule {
    /// Whether the reference may mean the function.
    fn may_mean(&self, cx: &mut Sem, fun: &Fun, r: Ref) -> bool {
        let f = cx.f;
        match r {
            Ref::Package => false,
            Ref::Import(dir) => {
                // `import pkg.name` names a top-level function of `pkg`.
                if fun.scope.is_some() || f.tree.parent_of(fun.node) != Some(0) {
                    return false;
                }
                let text = String::from_utf8_lossy(f.text(dir)).to_string();
                let path = text.trim_start_matches("import").trim();
                let path = path.split(" as ").next().unwrap_or(path).trim();
                let pkg = path.rsplit_once('.').map(|(p, _)| p).unwrap_or("");
                let pkg: String = pkg.split('.').map(|s| s.trim().trim_matches('`')).collect::<Vec<_>>().join(".");
                pkg == *cx.fs.package
            }
            Ref::Name(n) => {
                if !fun.in_scope(f, n) {
                    return false;
                }
                let Some(p) = f.tree.parent_of(n) else { return true };
                match f.tree.k(p) {
                    K::UserType | K::ValueArgumentName => false,
                    K::Call if f.tree.first_child(p) == Some(n) => call_may_mean(cx, fun, p),
                    K::CallableRef => {
                        // `::name`, `recv::name`; the receiver of a callable reference is a value or a type.
                        if f.tree.last_child(p) != Some(n) {
                            return false;
                        }
                        let recv = f.tree.children(p).find(|&c| c != n);
                        match recv {
                            None => true,
                            Some(recv) => match f.tree.k(recv) {
                                K::This => !certainly_not_receiver(cx, fun.node, recv),
                                _ => match cx.qualifier(recv) {
                                    Qual::Value => !certainly_not_receiver(cx, fun.node, recv),
                                    _ => true,
                                },
                            },
                        }
                    }
                    // A property, a value, the receiver of a qualified expression: a function is
                    // referenced by calling it or by a callable reference only.
                    _ => false,
                }
            }
            Ref::Op(op) => {
                if !fun.in_scope(f, op) {
                    return false;
                }
                let Some(p) = f.tree.parent_of(op) else { return true };
                let Some(e) = operand_of(f, op) else { return true };
                // What the operation passes: the other operand of a binary one, nothing for a
                // unary one, the subject (not looked at) for `in x` in a `when`.
                let args: Vec<u32> = match f.tree.k(p) {
                    K::Binary => f.tree.children(p).filter(|&c| f.tree.k(c) != K::OperationRef && c != e).collect(),
                    _ => Vec::new(),
                };
                let params: Vec<u32> = value_params(f, fun.node).collect();
                let vararg = params.iter().any(|&p| f.has_modifier(p, Soft::Vararg) || f.own_token(p, T::Eq).is_some());
                if !vararg {
                    let given = if f.tree.k(p) == K::WhenConditionInRange { 1 } else { args.len() };
                    if given != params.len() {
                        return false;
                    }
                    for (&a, &prm) in args.iter().zip(&params) {
                        if let Some(tr) = f.tree.child(prm, K::TypeReference) {
                            let pt = cx.type_of_ref(tr);
                            if arg_cannot_be(cx, a, &pt) {
                                return false;
                            }
                        }
                    }
                }
                !certainly_not_receiver(cx, fun.node, e)
            }
            Ref::Index(a) => {
                if !fun.in_scope(f, a) {
                    return false;
                }
                let params: Vec<u32> = value_params(f, fun.node).collect();
                let vararg = params.iter().any(|&p| f.has_modifier(p, Soft::Vararg) || f.own_token(p, T::Eq).is_some());
                let indices: Vec<u32> = f.tree.child(a, K::Indices).map(|i| f.tree.children(i).collect()).unwrap_or_default();
                if !vararg {
                    if indices.len() != params.len() {
                        return false;
                    }
                    for (&i, &prm) in indices.iter().zip(&params) {
                        if let Some(tr) = f.tree.child(prm, K::TypeReference) {
                            let pt = cx.type_of_ref(tr);
                            if arg_cannot_be(cx, i, &pt) {
                                return false;
                            }
                        }
                    }
                }
                match f.tree.first_child(a) {
                    Some(e) => !certainly_not_receiver(cx, fun.node, e),
                    None => true,
                }
            }
            Ref::Invoke(call) => {
                if !fun.in_scope(f, call) || !fits_shape(f, fun.node, call) || certainly_inapplicable(cx, fun.node, call) {
                    return false;
                }
                let Some(callee) = f.tree.first_child(call) else { return true };
                if f.tree.k(callee) == K::NameRef {
                    return match cx.call_cands(call) {
                        Err(_) => true,
                        Ok(cands) => cands.iter().any(|c| match cx.node_of_sig(&c.sig) {
                            Some(n) => n == fun.node,
                            None => c.sig.decl.is_none() && c.sig.owner.is_empty() && fun.scope.is_some(),
                        }),
                    };
                }
                !certainly_not_receiver(cx, fun.node, callee)
            }
            Ref::Delegate(d) => fun.in_scope(f, d),
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_names = cfg.regex("allowedNames", "");
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        // The private functions, by name, in the order they are met.
        let mut groups: Vec<(&[u8], Vec<u32>)> = Vec::new();
        for n in 0..f.tree.len() {
            if f.tree.k(n) != K::Fun || !f.has_modifier(n, Soft::Private) || in_interface(f, n) {
                continue;
            }
            let Some(name) = f.name(n).map(unquote) else { continue };
            if self.allowed_names.as_ref().is_some_and(|r| r.matches(&String::from_utf8_lossy(name))) {
                continue;
            }
            match groups.iter_mut().find(|(g, _)| *g == name) {
                Some((_, v)) => v.push(n),
                None => groups.push((name, vec![n])),
            }
        }
        if groups.is_empty() {
            return;
        }
        // The names whose references are looked up below: each function's, and for an operator
        // the operations that stand for it. Only these are collected.
        let mut wanted: Vec<Vec<u8>> = Vec::new();
        for (name, funs) in &groups {
            wanted.push(name.to_vec());
            if funs.iter().any(|&n| f.has_modifier(n, Soft::Operator)) && *name != b"invoke" {
                if let Some(op) = operation_of(name) {
                    wanted.push(op.to_vec());
                    let mut assign = op.to_vec();
                    assign.push(b'=');
                    wanted.push(assign);
                }
                if *name == b"contains" {
                    wanted.push(b"in".to_vec());
                    wanted.push(b"!in".to_vec());
                }
            }
        }
        let wants = |name: &[u8]| wanted.iter().any(|w| w == name);
        let (want_calls, want_delegates) = (wants(b"invoke"), wanted.iter().any(|w| matches!(&w[..], b"getValue" | b"setValue" | b"provideDelegate")));
        // The references of the file to those names, by the name detekt files them under.
        let mut refs: HashMap<&[u8], Vec<Ref>> = HashMap::new();
        let mut calls: Vec<u32> = Vec::new();
        let mut delegates: Vec<u32> = Vec::new();
        for n in 0..f.tree.len() {
            match f.tree.k(n) {
                K::NameRef | K::OperationRef => {
                    let name = unquote(f.text(n));
                    if wants(name) {
                        refs.entry(name).or_default().push(if f.tree.k(n) == K::NameRef { Ref::Name(n) } else { Ref::Op(n) });
                    }
                }
                K::ArrayAccess if wants(b"get") => refs.entry(&b"get"[..]).or_default().push(Ref::Index(n)),
                K::Call if want_calls => calls.push(n),
                K::PropertyDelegate if want_delegates => delegates.push(n),
                K::ImportDirective | K::PackageDirective => {
                    // The names of the path, each a `KtNameReferenceExpression` in PSI; not an
                    // import's alias.
                    let package = f.tree.k(n) == K::PackageDirective;
                    for i in f.tok_range(n) {
                        let t = f.tok(i);
                        if t.kind == T::As {
                            break;
                        }
                        if t.kind != T::Ident {
                            continue;
                        }
                        let name = unquote(f.tok_text(i));
                        if !wants(name) {
                            continue;
                        }
                        // Not inside a child (a package directive's annotations).
                        if f.tree.children(n).any(|c| {
                            let (s, e) = f.span(c);
                            t.start as usize >= s as usize && (t.start as usize) < e as usize
                        }) {
                            continue;
                        }
                        let r = if package { Ref::Package } else { Ref::Import(n) };
                        refs.entry(name).or_default().push(r);
                    }
                }
                _ => {}
            }
        }
        for (name, funs) in &groups {
            let name_str = String::from_utf8_lossy(name).to_string();
            let operator = funs.iter().any(|&n| f.has_modifier(n, Soft::Operator));
            let direct: &[Ref] = refs.get(*name).map(|v| v.as_slice()).unwrap_or(&[]);
            if funs.len() == 1 && !operator {
                if direct.is_empty() {
                    out.name(f, funs[0], format!("Private function `{name_str}` is unused."));
                }
                continue;
            }
            // The references through an operation.
            let mut via: Vec<Ref> = Vec::new();
            if operator && *name != b"invoke" {
                if let Some(op) = operation_of(name) {
                    via.extend(refs.get(op).into_iter().flatten().copied());
                    // `+=` and the like for the token of `plus`, `minus`, `times`, `div`, `rem`,
                    // and of `unaryPlus` and `unaryMinus`, which is the same.
                    if matches!(op, b"+" | b"-" | b"*" | b"/" | b"%") {
                        let mut assign = op.to_vec();
                        assign.push(b'=');
                        via.extend(refs.get(&assign[..]).into_iter().flatten().copied());
                    }
                }
                if *name == b"contains" {
                    via.extend(refs.get(&b"in"[..]).into_iter().flatten().copied());
                    via.extend(refs.get(&b"!in"[..]).into_iter().flatten().copied());
                }
            } else if *name == b"invoke" {
                via.extend(calls.iter().map(|&c| Ref::Invoke(c)));
            }
            if matches!(*name, b"getValue" | b"setValue" | b"provideDelegate") {
                via.extend(delegates.iter().map(|&d| Ref::Delegate(d)));
            }
            for &node in funs {
                let fun = Fun { node, scope: visibility_scope(f, node) };
                let used = direct.iter().chain(&via).any(|&r| self.may_mean(cx, &fun, r));
                if !used {
                    out.name(f, node, format!("Private function `{name_str}` is unused."));
                }
            }
        }
    }
}
