//! What `NamedArguments` and `UnnamedParameterUse` ask of a call: which function or constructor
//! it resolves to (`resolveToCall()?.singleFunctionCallOrNull()`), whether that one's parameter
//! names are stable (`hasStableParameterNames`: not a Java declaration, not the `invoke` of a
//! function type), and which parameter each argument in the parentheses is mapped to
//! (`valueArgumentMapping`). Also detekt's `FunctionMatcher`, which their ignore lists are.
//!
//! The resolver gives every function a call can mean by name, receiver and argument count, and
//! an answer here is given only when all of those agree on everything a rule looks at. Where
//! they do not, or the call is not resolved, the answer is unknown and the rules say nothing.

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::infer::Cand;
use crate::sem::stub::flag;
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Sem, Sig, SigKind};

/// The parameter an argument is mapped to.
#[derive(Clone, Debug, PartialEq)]
pub struct Param {
    pub name: Box<str>,
    pub vararg: bool,
}

/// A call resolved as far as these rules need.
pub struct Resolved {
    /// The candidates, all of which agree on what follows.
    pub cands: Vec<Cand>,
    /// `hasStableParameterNames`.
    pub stable: bool,
    /// A Java declaration (`KaSymbolOrigin.JAVA_SOURCE` or `JAVA_LIBRARY`).
    pub java: bool,
    /// For each argument in the parentheses, in order, its parameter (`None`: none).
    pub params: Vec<Option<Param>>,
}

/// What one candidate says. `None` when it cannot be told.
fn facts(cx: &mut Sem, c: &Cand, args: &[u32]) -> Option<(bool, bool, Vec<Option<Param>>)> {
    let sig = &c.sig;
    // A function type's `invoke`, called as `block(…)` or `block.invoke(…)`.
    if sig.flags & flag::FN_INVOKE != 0 || (sig.member && ty::is_fn_class(&sig.owner)) {
        return Some((false, false, Vec::new()));
    }
    let java = match cx.class(&sig.owner) {
        Some(Cls::Lib(l)) => l.origin == cp::Origin::Java,
        Some(Cls::Proj(id)) => {
            // A SAM constructor of a project interface: not a declaration of the project's.
            if sig.kind == SigKind::Ctor && sig.decl.is_none() && cx.w.decl(id).kind == crate::sem::stub::DeclKind::Interface {
                return None;
            }
            false
        }
        // A top-level function (its owner is a package), or a local one.
        None => {
            if sig.member {
                return None;
            }
            false
        }
    };
    if sig.kind == SigKind::Ctor && sig.decl.is_none() && !java {
        // A SAM constructor of a library interface is made up by the resolver.
        if let Some(Cls::Lib(l)) = cx.class(&sig.owner) {
            if l.kind == cp::ClassKind::Interface {
                return None;
            }
        }
    }
    let params = map_args(cx.f, sig, args)?;
    Some((!java, java, params))
}

/// `valueArgumentMapping` for the arguments in the parentheses. `None` for a call that does not
/// compile as written (a positional argument after a named one out of its place, a name the
/// function does not have, too many arguments): the compiler's mapping of those is not followed.
pub fn map_args(f: &KtFile, sig: &Sig, args: &[u32]) -> Option<Vec<Option<Param>>> {
    let mut out = Vec::with_capacity(args.len());
    let mut idx = 0usize;
    let mut out_of_place = false;
    for &a in args {
        let p = match f.tree.child(a, K::ValueArgumentName) {
            Some(n) => {
                let name = crate::sem::name_str(f.text(n));
                let i = sig.params.iter().position(|p| &*p.name == name)?;
                if i == idx && !sig.params[i].vararg {
                    idx += 1;
                } else {
                    out_of_place = true;
                }
                &sig.params[i]
            }
            None => {
                if out_of_place {
                    return None;
                }
                let v = sig.params.iter().position(|p| p.vararg);
                let p = match v {
                    Some(v) if v <= idx => &sig.params[v],
                    _ => sig.params.get(idx)?,
                };
                idx += 1;
                p
            }
        };
        out.push(Some(Param { name: p.name.clone(), vararg: p.vararg }));
    }
    Some(out)
}

/// The call resolved, when every candidate agrees on whether its names are stable, whether it is
/// Java, and the parameter of every argument in the parentheses.
pub fn resolve(cx: &mut Sem, call: u32) -> Option<Resolved> {
    let cands = cx.call_cands(call).ok()?;
    let f = cx.f;
    let args: Vec<u32> = value_args(f, call).collect();
    let mut agreed: Option<(bool, bool, Vec<Option<Param>>)> = None;
    for c in &cands {
        let x = facts(cx, c, &args)?;
        match &agreed {
            None => agreed = Some(x),
            Some(a) if *a == x => {}
            Some(_) => return None,
        }
    }
    let (stable, java, params) = agreed?;
    let all = cx.call_fitting(call)?;
    if all.len() > 1 && !decidable(cx, &all, &args, 0) {
        return None;
    }
    Some(Resolved { cands, stable, java, params })
}

/// Whether the compiler, given several candidates (before the resolver chose among them by the
/// arguments' types), can choose one: every argument where their parameter types differ has a
/// type it certainly knows too. An argument it cannot type (a name of generated code that
/// is not there) leaves the call ambiguous, and no call is resolved; the resolver's own unknown
/// types are taken as such, which loses some but never reports what the compiler did not.
pub fn decidable(cx: &mut Sem, cands: &[Cand], args: &[u32], depth: u32) -> bool {
    let f = cx.f;
    for (i, &a) in args.iter().enumerate() {
        let mut first: Option<Ty> = None;
        let mut differ = false;
        for c in cands {
            let Some(mapped) = map_args(f, &c.sig, args) else { return false };
            let Some(Some(p)) = mapped.get(i) else { return false };
            let Some(sp) = c.sig.params.iter().find(|x| x.name == p.name) else { return false };
            let t = crate::sem::ty::subst(&sp.ty, &c.env);
            match &first {
                None => first = Some(t),
                Some(x) if *x == t => {}
                Some(_) => differ = true,
            }
        }
        if differ {
            let Some(e) = arg_expression(f, a) else { return false };
            if matches!(cx.type_of(e), Ty::Unknown) || !robust(cx, e, depth + 1) {
                return false;
            }
        }
    }
    true
}

/// Whether the compiler certainly has the type the resolver gives an expression. The resolver
/// types a call whose candidates all return the same type even where the compiler cannot choose
/// between them (an argument of generated code that is not there), so a type is taken only where
/// it comes from declarations along a path the compiler resolves too: literals, names, members
/// and properties of such, a lambda's parameters where the call it is passed to is such, and
/// calls of one function, or of several the compiler can choose between, whose type does not
/// depend on arguments that are not such.
pub fn robust(cx: &mut Sem, e: u32, depth: u32) -> bool {
    use crate::sem::infer::Val;
    use crate::sem::Local;
    if depth > 8 {
        return false;
    }
    let f = cx.f;
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::This | K::IsExpr | K::ClassLiteral | K::BinaryWithType => true,
        K::Prefix => match f.tree.last_child(e) {
            Some(c) => robust(cx, c, depth + 1),
            None => false,
        },
        K::Postfix => f.op_kind(e) == T::ExclExcl && f.tree.first_child(e).is_some_and(|c| robust(cx, c, depth + 1)),
        K::Binary => match f.op_kind(e) {
            T::EqEq | T::ExclEq | T::EqEqEq | T::ExclEqEq | T::Lt | T::Gt | T::LtEq | T::GtEq | T::AndAnd | T::OrOr | T::In | T::NotIn => true,
            _ => {
                let operands: Vec<u32> = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef).collect();
                operands.into_iter().all(|c| robust(cx, c, depth + 1))
            }
        },
        K::If => {
            let branches: Vec<u32> = f.tree.children(e).filter(|&c| matches!(f.tree.k(c), K::Then | K::Else)).collect();
            branches.len() == 2 && branches.into_iter().all(|b| branch_robust(cx, b, depth + 1))
        }
        K::ArrayAccess => {
            let mut parts: Vec<u32> = f.tree.first_child(e).into_iter().collect();
            if let Some(idx) = f.tree.child(e, K::Indices) {
                parts.extend(f.tree.children(idx));
            }
            parts.into_iter().all(|c| robust(cx, c, depth + 1))
        }
        K::NameRef => match cx.resolve_value(e, f.text(e)) {
            Val::Local(Local::Var(n)) => {
                if declared_type(f, n).is_some() {
                    return true;
                }
                match f.tree.k(n) {
                    K::Property => match initializer(f, n) {
                        Some(i) => robust(cx, i, depth + 1),
                        None => false,
                    },
                    // A lambda's parameter without a type: its type comes from the call.
                    K::ValueParameter => {
                        let lambda = f.tree.parent_of(n).and_then(|l| f.tree.parent_of(l)).and_then(|lit| f.tree.parent_of(lit));
                        lambda.is_some_and(|l| f.tree.k(l) == K::Lambda && lambda_robust(cx, l, depth + 1))
                    }
                    _ => false,
                }
            }
            Val::Local(Local::It(l)) => lambda_robust(cx, l, depth + 1),
            Val::Local(Local::CtorParam(n)) => declared_type(f, n).is_some(),
            Val::Member(_) | Val::Top(_) | Val::EnumEntry(_) | Val::Classifier(_) => true,
            _ => false,
        },
        K::Call => call_robust(cx, e, depth + 1),
        K::DotQualified | K::SafeQualified => {
            let Some((recv, sel)) = qualified_parts(f, e) else { return false };
            if !qualifier_robust(cx, recv, depth + 1) {
                return false;
            }
            match f.tree.k(sel) {
                K::Call => call_robust(cx, sel, depth + 1),
                K::NameRef => true,
                _ => false,
            }
        }
        _ => false,
    }
}

/// A receiver: a class or package name, or an expression that is `robust`.
fn qualifier_robust(cx: &mut Sem, recv: u32, depth: u32) -> bool {
    matches!(cx.qualifier(recv), crate::sem::infer::Qual::Class(_) | crate::sem::infer::Qual::Package(_)) || robust(cx, recv, depth)
}

/// The last expression of an `if` branch.
fn branch_robust(cx: &mut Sem, b: u32, depth: u32) -> bool {
    let f = cx.f;
    let Some(e) = f.tree.children(b).find(|&c| is_expression(f.tree.k(c))) else { return false };
    if f.tree.k(e) == K::Block {
        return match statements(f, e).last() {
            Some(s) => is_expression(f.tree.k(s)) && robust(cx, s, depth),
            None => false,
        };
    }
    robust(cx, e, depth)
}

/// A lambda's parameters have types the compiler knows when the call it is passed to is
/// resolved as surely, with its receiver.
fn lambda_robust(cx: &mut Sem, lambda: u32, depth: u32) -> bool {
    let f = cx.f;
    let mut p = f.tree.parent_of(lambda);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Labeled | K::Annotated | K::Parenthesized | K::LambdaArgument | K::ValueArgument | K::ValueArgumentList => p = f.tree.parent_of(a),
            _ => break,
        }
    }
    let Some(call) = p.filter(|&c| f.tree.k(c) == K::Call) else { return false };
    if !call_robust(cx, call, depth) {
        return false;
    }
    match cx.call_receiver(call) {
        Some(r) => qualifier_robust(cx, r, depth + 1),
        None => true,
    }
}

/// A call's type: its candidates' declared return types, or with type parameters inferred from
/// arguments (and lambda results) that are themselves such.
fn call_robust(cx: &mut Sem, call: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let Ok(cands) = cx.call_cands(call) else { return false };
    if cands.is_empty() {
        return false;
    }
    let f = cx.f;
    let args: Vec<u32> = value_args(f, call).collect();
    let mut own_generic = false;
    for c in &cands {
        if c.sig.kind == SigKind::Prop {
            return false;
        }
        if let Some(id) = c.sig.decl {
            // A function of the project without a declared type: its body's, not followed.
            if c.sig.kind == SigKind::Fun && matches!(cx.w.decl(id).ret, crate::sem::stub::Hint::None | crate::sem::stub::Hint::CallOf(_)) {
                return false;
            }
        }
        if !c.sig.tparams.is_empty() && (c.sig.kind == SigKind::Ctor || crate::sem::solve::mentions_param(&c.sig.ret)) {
            own_generic = true;
        }
    }
    if own_generic {
        // Type arguments inferred from what is passed.
        for &a in &args {
            let Some(e) = arg_expression(f, a) else { return false };
            let d = deparenthesize(f, e);
            let ok = if f.tree.k(d) == K::Lambda { lambda_result_robust(cx, d, depth + 1) } else { robust(cx, e, depth + 1) };
            if !ok {
                return false;
            }
        }
        if let Some(la) = f.tree.child(call, K::LambdaArgument) {
            let lam = f.tree.descendants(la).find(|&n| f.tree.k(n) == K::Lambda);
            if !lam.is_some_and(|l| lambda_result_robust(cx, l, depth + 1)) {
                return false;
            }
        }
    }
    match cx.call_fitting(call) {
        // Several candidates: an argument the compiler cannot type leaves even ones that differ
        // only in a `vararg` unchosen, so every argument must be such.
        Some(all) if all.len() > 1 => {
            for &a in &args {
                let Some(e) = arg_expression(f, a) else { return false };
                if matches!(cx.type_of(e), Ty::Unknown) || !robust(cx, e, depth + 1) {
                    return false;
                }
            }
            decidable(cx, &all, &args, depth + 1)
        }
        Some(_) => true,
        None => false,
    }
}

/// What a lambda gives: its last statement.
fn lambda_result_robust(cx: &mut Sem, lambda: u32, depth: u32) -> bool {
    let f = cx.f;
    let Some(body) = f.tree.child(lambda, K::FunctionLiteral).and_then(|l| f.tree.child(l, K::Block)) else { return false };
    match statements(f, body).last() {
        Some(s) => is_expression(f.tree.k(s)) && robust(cx, s, depth),
        None => true,
    }
}

/// detekt's `FunctionMatcher`, from a signature as its options write it: `pkg.Class.fn` for every
/// function of that name, `pkg.fn(kotlin.String, vararg kotlin.Int)` for one signature
/// (the receiver of an extension first), `pkg.Class.<init>` for constructors.
#[derive(Clone, Debug)]
pub struct Matcher {
    name: String,
    params: Option<Vec<String>>,
}

fn split_params(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        if c == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            if c == '(' {
                depth += 1;
            }
            if c == ')' {
                depth -= 1;
            }
            cur.push(c);
        }
    }
    let last = cur.trim();
    if !last.is_empty() {
        out.push(last.to_string());
    }
    out
}

/// `changeIfLambda`: a function type written as a parameter is `kotlin.FunctionN`.
fn lambda_param(p: &str) -> Option<String> {
    let inner = if let Some(rest) = p.strip_prefix('(') {
        rest.to_string()
    } else {
        let i = p.find(".(").filter(|&i| i > 0)?;
        format!("{}, {}", &p[..i], &p[i + 2..])
    };
    // The parameters run to the `)` that closes the first `(`.
    let mut depth = 0i32;
    let mut end = None;
    for (i, c) in inner.char_indices() {
        if c == '(' {
            depth += 1;
        }
        if c == ')' {
            if depth == 0 {
                end = Some(i);
                break;
            }
            depth -= 1;
        }
    }
    let end = end?;
    if !inner[end + 1..].trim().starts_with("->") {
        return None;
    }
    Some(format!("kotlin.Function{}", split_params(&inner[..end]).len()))
}

impl Matcher {
    pub fn parse(sig: &str) -> Matcher {
        let (name, params) = match sig.find('(') {
            Some(i) if sig.ends_with(')') => (&sig[..i], Some(&sig[i + 1..sig.len() - 1])),
            _ => (sig, None),
        };
        Matcher { name: name.replace('`', ""), params: params.map(|p| split_params(p).into_iter().map(|x| lambda_param(&x).unwrap_or(x)).collect()) }
    }

    /// Whether the candidate is the function this names (`None`: cannot be told).
    pub fn matches(&self, c: &Cand) -> Option<bool> {
        let sig = &c.sig;
        if sig.flags & flag::FN_INVOKE != 0 || sig.owner.is_empty() {
            return None;
        }
        let fq = if sig.kind == SigKind::Ctor { format!("{}.<init>", sig.owner) } else { format!("{}.{}", sig.owner, sig.name) };
        let fq = fq.trim_start_matches('.');
        if fq != self.name {
            return Some(false);
        }
        let Some(want) = &self.params else { return Some(true) };
        let mut have = Vec::new();
        if let Some(r) = &sig.recv {
            have.push(type_name(r)?);
        }
        for p in &sig.params {
            let t = type_name(&p.ty)?;
            have.push(if p.vararg { format!("vararg {t}") } else { t });
        }
        Some(&have == want)
    }
}

/// `KaType.asFqNameString()`: a class's qualified name, a type parameter's name.
fn type_name(t: &Ty) -> Option<String> {
    match t {
        Ty::Param { name, .. } => Some(name.to_string()),
        Ty::Class { .. } => ty::fq_of(t).map(str::to_string),
        Ty::Unknown => None,
    }
}

/// Whether any of the matchers matches the call (`None`: cannot be told).
pub fn any_matches(ms: &[Matcher], r: &Resolved) -> Option<bool> {
    if ms.is_empty() {
        return Some(false);
    }
    let mut verdict = None;
    for c in &r.cands {
        let mut hit = false;
        for m in ms {
            if m.matches(c)? {
                hit = true;
            }
        }
        match verdict {
            None => verdict = Some(hit),
            Some(v) if v == hit => {}
            Some(_) => return None,
        }
    }
    verdict
}
