//! detekt `MissingUseCall` (standard-library).
//!
//! detekt source: detekt-rules-standard-library/src/main/kotlin/dev/detekt/rules/standardlibrary/MissingUseCall.kt
//! Default options: {"ignoreClass": ["java.io.ByteArrayInputStream", "java.io.ByteArrayOutputStream"]}
//!
//! A rule of the second pass. detekt visits every call and object literal, children before their
//! parent, and looks at those that make a `Closeable`: a call whose function's declared return
//! type (a constructor's class) is a class with `java.io.Closeable` or `java.lang.AutoCloseable`
//! among its supertypes (the class itself does not count, nor a type parameter; `ignoreClass`
//! names classes that are not looked at), or an object literal with such a supertype. Then it
//! climbs from the expression through `.`/`?.` chains and `!!` to the top of the chain, and
//! reports the expression unless
//!
//! - the top is the initializer of a property in a class body, or of a property one of whose
//!   following siblings is (or returns, or initializes) `<name>.use { … }`;
//! - the top is a chain: it is not reported when it ends with `kotlin.io.use`/`kotlin.use`, and
//!   otherwise only when its first receiver that is a call is one whose function some earlier
//!   chain of the file had as its receiver (`usedReferences`, which every chain looked at adds
//!   its receiver's symbol to: so the order of the file matters);
//! - it is the last expression of an `if` branch, and the nearest chain or property around it
//!   ends with or is used with `use`;
//! - the nearest named function around it (not through a lambda, an initializer or a class body)
//!   returns a `Closeable`;
//! - it is an argument of a call whose type is a `Closeable`.
//!
//! A Java method's return type is flexible (`T!`), and a flexible type has no class for detekt:
//! a call of one, or a function whose inferred type is one, is never a `Closeable` to it.
//!
//! The finding is at the expression, named by its first name.
//!
//! Everything detekt adds to `usedReferences` that the resolver can name is added here in the
//! same order; what cannot be named is not, which can only lose a finding. Wherever a question
//! that decides the outcome cannot be answered, the expression is not reported and the walk of
//! the questions after it stops, as their side effects would not be known either.

use crate::rules::prelude::*;
use crate::sem::infer::{Cand, Val};
use crate::sem::stub::flag;
use crate::sem::ty::{self, Ty};
use crate::classpath::Null;
use crate::sem::{Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MissingUseCall",
    origin: Origin::Detekt,
    set: "standard-library",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub struct Rule {
    ignore_class: Vec<String>,
}

impl Default for Rule {
    fn default() -> Rule {
        Rule { ignore_class: vec!["java.io.ByteArrayInputStream".into(), "java.io.ByteArrayOutputStream".into()] }
    }
}

const CLOSEABLES: [&str; 2] = ["java.lang.AutoCloseable", "java.io.Closeable"];

/// One file's walk.
struct Walk<'r> {
    rule: &'r Rule,
    /// `usedReferences`: the symbols added so far that can be named.
    used: Vec<String>,
}

/// A name for a declaration: the same for every reference to it.
fn sig_key(c: &Cand) -> String {
    match c.sig.decl {
        Some(d) => format!("d{}:{}", d.0, d.1),
        None => {
            let params: Vec<String> = c.sig.params.iter().map(|p| p.ty.to_string()).collect();
            format!("{:?}:{}.{}:{}({})", c.sig.kind, c.sig.owner, c.sig.name, c.sig.recv.as_ref().map(|r| r.to_string()).unwrap_or_default(), params.join(","))
        }
    }
}

/// The one function a call resolves to (`singleFunctionCallOrNull()`), when it is certain: the
/// compiler can choose it among the candidates as the resolver did.
fn single_cand(cx: &mut Sem, call: u32) -> Option<Cand> {
    let cands = cx.call_cands(call).ok()?;
    if cands.len() != 1 {
        return None;
    }
    let all = cx.call_fitting(call)?;
    if all.len() > 1 {
        let args: Vec<u32> = value_args(cx.f, call).collect();
        if !super::call_args::decidable(cx, &all, &args, 0) {
            return None;
        }
    }
    cands.into_iter().next()
}

impl Walk<'_> {
    /// Whether a class is a `Closeable` for detekt (`isChildOfCloseable(symbol)`).
    fn closeable_class(&self, cx: &mut Sem, fq: &str) -> Option<bool> {
        if self.rule.ignore_class.iter().any(|c| c == fq) {
            return Some(false);
        }
        let lin = cx.lin(fq);
        if lin.items.iter().any(|t| ty::fq_of(t).is_some_and(|s| s != fq && CLOSEABLES.contains(&s))) {
            return Some(true);
        }
        if lin.complete {
            Some(false)
        } else {
            None
        }
    }

    /// The class of a type, for `isChildOfCloseable(type.symbol)`: a type parameter has none.
    fn closeable_type(&self, cx: &mut Sem, t: &Ty) -> Option<bool> {
        match t {
            // A Java declaration's type is flexible (`T!`), which is no class type.
            Ty::Class { null: Null::Platform, .. } => Some(false),
            Ty::Class { fq, .. } => {
                let fq = fq.to_string();
                self.closeable_class(cx, &fq)
            }
            Ty::Param { .. } => Some(false),
            Ty::Unknown => None,
        }
    }

    /// Whether the declared return type of the function a call resolves to is a `Closeable`.
    fn call_makes_closeable(&self, cx: &mut Sem, call: u32) -> Option<bool> {
        let c = single_cand(cx, call)?;
        if c.sig.flags & flag::FN_INVOKE != 0 {
            // `Function0<R>.invoke` returns `R`.
            return Some(false);
        }
        match c.sig.kind {
            SigKind::Ctor => {
                let owner = c.sig.owner.to_string();
                self.closeable_class(cx, &owner)
            }
            SigKind::Fun => {
                // A project function without a declared type: its type is the body's, which the
                // resolver reads from a call by name only (`= Name(…)`, an import's alias
                // included), and is not taken.
                if let Some(id) = c.sig.decl {
                    if matches!(cx.w.decl(id).ret, crate::sem::stub::Hint::None | crate::sem::stub::Hint::CallOf(_)) {
                        return None;
                    }
                }
                self.closeable_type(cx, &c.sig.ret)
            }
            SigKind::Prop => None,
        }
    }

    /// The supertypes of an object literal make it a `Closeable`.
    fn object_closeable(&self, cx: &mut Sem, lit: u32) -> Option<bool> {
        let f = cx.f;
        let decl = f.tree.child(lit, K::ObjectDeclaration)?;
        let (supers, complete) = cx.node_supers(decl);
        let mut all_known = complete;
        for s in &supers {
            let Some(fq) = ty::fq_of(s).map(str::to_string) else {
                all_known = false;
                continue;
            };
            if CLOSEABLES.contains(&fq.as_str()) {
                return Some(true);
            }
            match self.closeable_class(cx, &fq) {
                Some(true) => return Some(true),
                Some(false) => {}
                None => all_known = false,
            }
        }
        if all_known {
            Some(false)
        } else {
            None
        }
    }

    /// `isChildOfCloseable(expression)`.
    fn expr_closeable(&self, cx: &mut Sem, e: u32) -> Option<bool> {
        let f = cx.f;
        if f.tree.k(e) == K::ObjectLiteral {
            return self.object_closeable(cx, e);
        }
        let d = deparenthesize(f, e);
        match f.tree.k(d) {
            K::Call => self.call_makes_closeable(cx, d),
            K::DotQualified | K::SafeQualified => {
                let sel = f.tree.last_child(d)?;
                match f.tree.k(sel) {
                    K::Call => self.call_makes_closeable(cx, sel),
                    K::NameRef => Some(false),
                    _ => None,
                }
            }
            K::NameRef | K::This | K::StringTemplate | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null | K::Lambda | K::Property | K::Fun | K::Class | K::ObjectDeclaration | K::Return | K::Throw | K::Break | K::Continue | K::ObjectLiteral => Some(false),
            _ => None,
        }
    }

    /// The symbol a receiver resolves to as a call (`successfulCallOrNull<KaCallableMemberCall>`):
    /// a variable or a function. `None` when it cannot be named (and so is not added).
    fn receiver_key(&self, cx: &mut Sem, e: u32) -> Option<String> {
        let f = cx.f;
        match f.tree.k(e) {
            K::NameRef => match cx.resolve_value(e, f.text(e)) {
                Val::Local(Local::Var(n)) => Some(format!("v{n}")),
                Val::Local(Local::CtorParam(n)) => Some(format!("c{n}")),
                Val::Local(Local::It(n)) => Some(format!("it{n}")),
                Val::Member(m) => Some(sig_key(&Cand { sig: m.sig, env: Vec::new(), recv: None })),
                Val::Top(v) if v.len() == 1 => Some(sig_key(&Cand { sig: v[0].clone(), env: Vec::new(), recv: None })),
                _ => None,
            },
            K::Call => single_cand(cx, e).filter(|c| c.sig.flags & flag::FN_INVOKE == 0).map(|c| sig_key(&c)),
            K::DotQualified | K::SafeQualified => {
                let sel = f.tree.last_child(e)?;
                match f.tree.k(sel) {
                    K::Call => single_cand(cx, sel).filter(|c| c.sig.flags & flag::FN_INVOKE == 0).map(|c| sig_key(&c)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `doesEndWithUse()`, with its side effect.
    fn ends_with_use(&mut self, cx: &mut Sem, q: u32) -> Option<bool> {
        let f = cx.f;
        let (recv, sel) = qualified_parts(f, q)?;
        if let Some(k) = self.receiver_key(cx, recv) {
            self.used.push(k);
        }
        match f.tree.k(sel) {
            K::NameRef => Some(false),
            K::Call => {
                let name = callee_name(f, sel)?;
                let aliased = cx.fs.imports.iter().any(|i| i.aliased && matches!(&*i.path, "kotlin.io.use" | "kotlin.use"));
                if crate::sem::name_str(name) != "use" && !aliased {
                    return Some(false);
                }
                let cands = cx.call_cands(sel).ok()?;
                if cands.is_empty() {
                    return None;
                }
                let is_use = |c: &Cand| !c.sig.member && c.sig.kind == SigKind::Fun && &*c.sig.name == "use" && matches!(&*c.sig.owner, "kotlin.io" | "kotlin");
                if cands.iter().all(is_use) {
                    Some(true)
                } else if cands.iter().any(is_use) || cands.len() > 1 {
                    None
                } else {
                    Some(false)
                }
            }
            _ => None,
        }
    }

    /// Whether `resolveToCall()?.singleFunctionCallOrNull()` is not null.
    fn callable(&self, cx: &mut Sem, e: u32) -> Option<bool> {
        let f = cx.f;
        match f.tree.k(e) {
            K::Call => single_cand(cx, e).map(|_| true),
            K::DotQualified | K::SafeQualified => {
                let sel = f.tree.last_child(e)?;
                match f.tree.k(sel) {
                    K::Call => single_cand(cx, sel).map(|_| true),
                    K::NameRef => Some(false),
                    _ => None,
                }
            }
            K::NameRef | K::This | K::StringTemplate | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null | K::Lambda => Some(false),
            // `a!!` is no function call.
            K::Postfix if f.op_kind(e) == T::ExclExcl => Some(false),
            _ => None,
        }
    }

    /// `firstCallableReceiverOrNull()`: `Some(None)` for null.
    fn first_callable_receiver(&self, cx: &mut Sem, q: u32) -> Option<Option<u32>> {
        let f = cx.f;
        let (recv, _) = qualified_parts(f, q)?;
        if !self.callable(cx, recv)? {
            return Some(None);
        }
        let mut e = recv;
        if matches!(f.tree.k(e), K::DotQualified | K::SafeQualified) && self.callable(cx, q)? {
            while matches!(f.tree.k(e), K::DotQualified | K::SafeQualified) {
                e = f.tree.first_child(e)?;
            }
        }
        Some(Some(e))
    }

    /// `isCloseableNotUsed()`: certainly true, or not.
    fn closeable_not_used(&self, cx: &mut Sem, e: Option<u32>) -> bool {
        let Some(e) = e else { return true };
        let f = cx.f;
        let call = match f.tree.k(e) {
            K::Call => e,
            K::DotQualified | K::SafeQualified => match f.tree.last_child(e) {
                Some(s) if f.tree.k(s) == K::Call => s,
                _ => return false,
            },
            _ => return false,
        };
        match single_cand(cx, call) {
            Some(c) => {
                let k = sig_key(&c);
                self.used.contains(&k)
            }
            None => false,
        }
    }

    /// `extractQualifiedExpression()`.
    fn extract_qualified(f: &KtFile, n: u32) -> Option<u32> {
        let d = if is_expression(f.tree.k(n)) || f.tree.k(n) == K::Property { deparenthesize(f, n) } else { n };
        match f.tree.k(d) {
            K::DotQualified | K::SafeQualified => Some(d),
            K::Return => {
                let e = f.tree.children(d).find(|&c| is_expression(f.tree.k(c)))?;
                Self::extract_qualified(f, e)
            }
            K::Property => Self::extract_qualified(f, initializer(f, d)?),
            _ => None,
        }
    }

    /// `isPropertyUsedWithUse()`, with its side effects.
    fn property_used_with_use(&mut self, cx: &mut Sem, prop: u32) -> Option<bool> {
        let f = cx.f;
        let name = crate::sem::name_str(f.name(prop)?);
        let parent = f.tree.parent_of(prop)?;
        let siblings: Vec<u32> = f.tree.children(parent).filter(|&s| s > prop).collect();
        for s in siblings {
            let Some(q) = Self::extract_qualified(f, s) else { continue };
            if self.ends_with_use(cx, q)? {
                let recv = f.tree.first_child(q)?;
                if f.text(deparenthesize(f, recv)) == name.as_bytes() {
                    return Some(true);
                }
            }
        }
        Some(false)
    }

    /// `isExpressionUsedOnSameOrNextLine()`.
    fn used_on_same_or_next_line(&mut self, cx: &mut Sem, x: u32) -> Option<bool> {
        let f = cx.f;
        let mut p = f.tree.parent_of(x);
        while let Some(a) = p {
            match f.tree.k(a) {
                K::DotQualified | K::SafeQualified => return self.ends_with_use(cx, a),
                K::Property => return self.property_used_with_use(cx, a),
                _ => {}
            }
            p = f.tree.parent_of(a);
        }
        Some(false)
    }

    /// `isPartOfIfElseExpressionReturningCloseable()`.
    fn part_of_if_else(&self, cx: &mut Sem, x: u32) -> Option<bool> {
        let f = cx.f;
        let mut p = f.tree.parent_of(x);
        while let Some(a) = p {
            if f.tree.k(a) != K::Parenthesized {
                break;
            }
            p = f.tree.parent_of(a);
        }
        let Some(after) = p else { return Some(false) };
        let container = |k: K| matches!(k, K::Then | K::Else | K::Body);
        let (if_expr, contained) = if container(f.tree.k(after)) {
            (f.tree.parent_of(after), f.tree.children(after).find(|&c| is_expression(f.tree.k(c))))
        } else {
            match f.tree.parent_of(after) {
                Some(c) if container(f.tree.k(c)) => (f.tree.parent_of(c), f.tree.children(c).find(|&c| is_expression(f.tree.k(c)))),
                _ => return Some(false),
            }
        };
        if if_expr.map(|i| f.tree.k(i)) != Some(K::If) {
            return Some(false);
        }
        let Some(contained) = contained else { return Some(false) };
        let last = if f.tree.k(contained) == K::Block { statements(f, contained).last() } else { Some(contained) };
        let Some(last) = last else { return Some(false) };
        self.expr_closeable(cx, last)
    }

    /// `isParentFunctionReturnsCloseable()`.
    fn parent_function_returns_closeable(&self, cx: &mut Sem, x: u32) -> Option<bool> {
        let f = cx.f;
        let mut p = f.tree.parent_of(x);
        while let Some(a) = p {
            match f.tree.k(a) {
                K::Fun => {
                    let t = match return_type(f, a) {
                        Some(r) => cx.type_of_ref(r),
                        None => match (body_block(f, a), body_expression(f, a)) {
                            (Some(_), _) => return Some(false),
                            (None, Some(b)) => cx.type_of(b),
                            (None, None) => return Some(false),
                        },
                    };
                    return self.closeable_type(cx, &t);
                }
                K::Lambda | K::ClassInitializer | K::ClassBody => return Some(false),
                _ => {}
            }
            p = f.tree.parent_of(a);
        }
        Some(false)
    }

    /// `isParamForClosableOrFunReturningClosable()`.
    fn param_of_closeable(&self, cx: &mut Sem, x: u32) -> Option<bool> {
        let f = cx.f;
        let Some(arg) = f.tree.parent_of(x).filter(|&a| f.tree.k(a) == K::ValueArgument) else { return Some(false) };
        let call = f.tree.parent_of(arg).and_then(|l| f.tree.parent_of(l));
        let Some(call) = call.filter(|&c| f.tree.k(c) == K::Call) else { return Some(false) };
        let t = cx.type_of(call);
        self.closeable_type(cx, &t)
    }

    /// `shouldReport()`.
    fn should_report(&mut self, cx: &mut Sem, x: u32) -> Option<bool> {
        let f = cx.f;
        // `getParentChainExpression()`.
        let mut top = x;
        loop {
            let Some(p) = f.tree.parent_of(top) else { break };
            match f.tree.k(p) {
                K::DotQualified | K::SafeQualified => top = p,
                K::Postfix if f.op_kind(p) == T::ExclExcl => match f.tree.parent_of(p) {
                    Some(pp) => top = pp,
                    None => break,
                },
                _ => break,
            }
        }
        let ignored = match f.tree.parent_of(top) {
            Some(prop) if f.tree.k(prop) == K::Property => {
                if f.tree.parent_of(prop).is_some_and(|pp| f.tree.k(pp) == K::ClassBody) {
                    true
                } else {
                    self.property_used_with_use(cx, prop)?
                }
            }
            _ => false,
        };
        if ignored {
            return Some(false);
        }
        if matches!(f.tree.k(top), K::DotQualified | K::SafeQualified) {
            if self.ends_with_use(cx, top)? {
                return Some(false);
            }
            let e = self.first_callable_receiver(cx, top)?;
            return Some(self.closeable_not_used(cx, e));
        }
        if self.part_of_if_else(cx, x)? {
            return Some(!self.used_on_same_or_next_line(cx, x)?);
        }
        if self.parent_function_returns_closeable(cx, x)? {
            return Some(false);
        }
        if self.param_of_closeable(cx, x)? {
            return Some(false);
        }
        Some(true)
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_class = cfg.list("ignoreClass", &["java.io.ByteArrayInputStream", "java.io.ByteArrayOutputStream"]);
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        // Calls and object literals, children before their parent.
        let mut nodes: Vec<u32> = (0..f.tree.len()).filter(|&n| matches!(f.tree.k(n), K::Call | K::ObjectLiteral)).collect();
        if nodes.is_empty() {
            return;
        }
        nodes.sort_by_key(|&n| (f.tree.end[n as usize], std::cmp::Reverse(n)));
        let mut walk = Walk { rule: self, used: Vec::new() };
        for x in nodes {
            let closeable = if f.tree.k(x) == K::ObjectLiteral { walk.object_closeable(cx, x) } else { walk.call_makes_closeable(cx, x) };
            if closeable != Some(true) {
                continue;
            }
            if walk.should_report(cx, x) == Some(true) {
                let name = f.tree.descendants(x).find(|&d| f.tree.k(d) == K::NameRef).unwrap_or(x);
                out.node(f, x, format!("{} doesn't call `use` to access the `Closeable`", f.text_str(name)));
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's options, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. Needs `GREENLIGHT_TEST_CLASSPATH`, as the fixture test does.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("missing_use_call::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/MissingUseCall");
        for (name, allowed) in [("no-ignore", 2)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["MissingUseCall".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["MissingUseCall"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
