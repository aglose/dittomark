//! lint's `CutPasteDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/CutPasteDetector.java`.
//! Issues:
//! - CutPasteId: Likely cut & paste mistakes (kotlin-syntactic)
//!
//! lint visits the calls named `findViewById` / `requireViewById` (any class: it checks only the
//! name) in the order its UAST visitor meets them and keeps, per method, the first call for each
//! id (`R.id.<id>`, any `R`), with the left-hand side it is assigned to and its receiver's text.
//! A later call for the same id is reported when its left-hand side differs, its receiver is the
//! same, lint's `ReachabilityVisitor` finds it reachable from the first one, and both calls are
//! assigned to variables (`getVariableElement`). The detector's state is reset whenever the
//! method changes (quirk: so a call in an object literal's method between two calls of one
//! method makes lint forget the first). This port follows each step on greenlight's tree, in source
//! order; Kotlin only (greenlight does not parse Java).
//!
//! What is left out, without reporting:
//! - calls inside a lambda, a local function or an anonymous function (all lambdas to UAST). For
//!   some of them lint takes the call to be in another method, which resets its state, and which
//!   ones depends on the types of the lambda's receiver and parameters (seen: lambdas of `run`,
//!   `let`, `also`, `apply`, `with(this)` and of a `forEach` over a list of the activity, but not
//!   of `kotlin.run`, `map` over a list of ints or a `() -> Unit` parameter). After such a call
//!   greenlight reports nothing more in that method;
//! - calls in an init block of a class with a secondary constructor or with several init blocks,
//!   and in a secondary constructor of a class with an init block (UAST copies init blocks into
//!   the constructors; lint then reports one finding twice);
//! - a left-hand side greenlight cannot name: a destructuring declaration (UAST's temporary variable),
//!   a property of a local or anonymous class; the method is likewise given up;
//! - an assignment to anything but a local variable: lint resolves it (a member property is not a
//!   variable to it, a top-level one may be); greenlight reports only assignments to locals.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static CUT_PASTE_ID: RuleMeta = RuleMeta {
    id: "CutPasteId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&CUT_PASTE_ID];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        if !f.src.windows(8).any(|w| w == b"ViewById") {
            return;
        }
        let tree = f.tree;
        let mut st = State { last_method: None, poisoned: false, ids: Vec::new() };
        for n in 0..tree.kind.len() as u32 {
            if tree.k(n) == K::Call && matches!(callee_name(f, n), Some(b"findViewById" | b"requireViewById")) {
                visit_call(f, n, &mut st, out);
            }
        }
    }
}

/// The detector's fields between calls of one file.
struct State<'a> {
    last_method: Option<u32>,
    /// greenlight cannot tell what lint's state is for the rest of this method.
    poisoned: bool,
    /// id → (first call, its left-hand side, its receiver's text).
    ids: Vec<(&'a [u8], u32, Lhs<'a>, &'a [u8])>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lhs<'a> {
    Text(&'a [u8]),
    /// UAST's temporary variable of an elvis expression: a name no other call shares.
    Temp(u32),
}

enum LhsResult<'a> {
    None,
    Some(Lhs<'a>),
    Unknown,
}

fn visit_call<'a>(f: &KtFile<'a>, call: u32, st: &mut State<'a>, out: &mut Sink) {
    let tree = f.tree;
    // "If it's in a comparison, don't do anything".
    if let Some(p) = skip_parens_up(f, tree.parent_of(call)) {
        if tree.k(p) == K::Binary && !is_assignment(f, p) && f.op_kind(p) != T::Elvis {
            return;
        }
    }
    let lhs = match get_lhs(f, call) {
        LhsResult::None => return,
        LhsResult::Some(l) => Some(l),
        LhsResult::Unknown => None,
    };
    let Some((method, in_lambda)) = method_of(f, call) else { return };
    if st.last_method != Some(method) {
        st.ids.clear();
        st.poisoned = false;
        st.last_method = Some(method);
    }
    let Some(lhs) = lhs else {
        st.poisoned = true;
        return;
    };
    if in_lambda {
        st.poisoned = true;
        return;
    }
    if st.poisoned {
        return;
    }
    let qualified = qualified_parent(f, call);
    let operand: &[u8] = match qualified {
        Some(q) => tree.first_child(q).map(|r| f.text(r)).unwrap_or(b""),
        None => b"",
    };
    let Some(arg) = value_args(f, call).next() else { return };
    let Some(first) = arg_expression(f, arg) else { return };
    // `first instanceof UReferenceExpression`, qualified by a reference whose name is `id`.
    if !matches!(tree.k(first), K::DotQualified | K::SafeQualified) {
        return;
    }
    let (Some(receiver), Some(selector)) = (tree.first_child(first), tree.last_child(first)) else { return };
    if tree.k(selector) != K::NameRef || reference_name(f, receiver) != Some(b"id") {
        return;
    }
    let id = f.text(selector);
    let Some(&(_, earlier, earlier_lhs, earlier_operand)) = st.ids.iter().find(|e| e.0 == id) else {
        st.ids.push((id, call, lhs, operand));
        return;
    };
    if lhs == earlier_lhs || operand != earlier_operand {
        return;
    }
    if let Some(m) = st.last_method {
        if !reachable(f, m, earlier, call) {
            return;
        }
    }
    if !is_variable(f, earlier) || !is_variable(f, call) {
        return;
    }
    let at = qualified.map_or(f.span(call).0, |q| f.span(q).0);
    out.report(
        &CUT_PASTE_ID,
        call,
        at,
        format!("The id `{}` has already been looked up in this method; possible cut & paste error?", String::from_utf8_lossy(f.text(first))),
    );
}

/// The resolved name of a reference: the last name of `a.b.id`, or the name itself.
fn reference_name<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
    match f.tree.k(n) {
        K::NameRef => Some(f.text(n)),
        K::DotQualified | K::SafeQualified => {
            let s = f.tree.last_child(n)?;
            (f.tree.k(s) == K::NameRef).then(|| f.text(s))
        }
        _ => None,
    }
}

/// The `a.b(…)` whose selector the call is.
fn qualified_parent(f: &KtFile, call: u32) -> Option<u32> {
    let p = f.tree.parent_of(call)?;
    (matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) && f.tree.last_child(p) == Some(call)).then_some(p)
}

fn skip_parens_up(f: &KtFile, mut p: Option<u32>) -> Option<u32> {
    while let Some(x) = p {
        if f.tree.k(x) != K::Parenthesized {
            break;
        }
        p = f.tree.parent_of(x);
    }
    p
}

/// `UastExpressionUtils.isAssignment`: `=` and the compound assignments.
fn is_assignment(f: &KtFile, n: u32) -> bool {
    f.tree.k(n) == K::Binary && matches!(f.op_kind(n), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq)
}

/// `getLhs`: from the call up to the nearest block, the first local variable or assignment.
fn get_lhs<'a>(f: &KtFile<'a>, call: u32) -> LhsResult<'a> {
    let tree = f.tree;
    let mut n = call;
    while let Some(p) = tree.parent_of(n) {
        match tree.k(p) {
            K::Block | K::File | K::FunctionLiteral | K::Lambda => return LhsResult::None,
            // An expression body: UAST wraps it in a block.
            K::Fun | K::PropertyAccessor => return LhsResult::None,
            K::Property if is_local(f, p) => match f.name_node(p) {
                Some(name) => return LhsResult::Some(Lhs::Text(f.text(name))),
                None => return LhsResult::Unknown,
            },
            K::DestructuringDeclaration => return LhsResult::Unknown,
            K::Binary if is_assignment(f, p) => {
                if let Some(left) = tree.first_child(p) {
                    match tree.k(left) {
                        K::NameRef | K::DotQualified | K::SafeQualified => return LhsResult::Some(Lhs::Text(f.text(left))),
                        K::ArrayAccess => {
                            if let Some(r) = tree.first_child(left) {
                                return LhsResult::Some(Lhs::Text(f.text(r)));
                            }
                        }
                        _ => {}
                    }
                }
            }
            K::Binary if f.op_kind(p) == T::Elvis && tree.first_child(p) == Some(n) => return LhsResult::Some(Lhs::Temp(p)),
            K::ClassBody => {
                // A property of a class: lint walks on, out of the class; if it is a local or
                // anonymous class, to whatever holds it.
                let mut a = tree.parent_of(p);
                while let Some(x) = a {
                    if tree.k(x) == K::Block {
                        return LhsResult::Unknown;
                    }
                    a = tree.parent_of(x);
                }
                return LhsResult::None;
            }
            _ => {}
        }
        n = p;
    }
    LhsResult::None
}

/// The method lint's `getParentOfType(call, UMethod)` finds, and whether a lambda (in UAST:
/// also a local or anonymous function) lies between.
fn method_of(f: &KtFile, call: u32) -> Option<(u32, bool)> {
    let tree = f.tree;
    let mut in_lambda = false;
    let mut n = call;
    while let Some(p) = tree.parent_of(n) {
        match tree.k(p) {
            K::Lambda | K::FunctionLiteral => in_lambda = true,
            K::Fun => {
                let local = tree.parent_of(p).map(|g| tree.k(g)) == Some(K::Block);
                if local || f.name(p).is_none() {
                    in_lambda = true;
                } else {
                    return Some((p, in_lambda));
                }
            }
            K::PropertyAccessor => return Some((p, in_lambda)),
            K::SecondaryConstructor | K::ClassInitializer => {
                // UAST puts init blocks into the constructors: with a secondary constructor lint
                // visits an init block's calls more than once, and with several init blocks they
                // share a method. Only the plain cases are followed.
                let body = tree.parent_of(p);
                let count = |k: K| body.map_or(0, |b| tree.children(b).filter(|&c| tree.k(c) == k).count());
                let plain = if tree.k(p) == K::ClassInitializer {
                    count(K::SecondaryConstructor) == 0 && count(K::ClassInitializer) == 1
                } else {
                    count(K::ClassInitializer) == 0
                };
                return Some((p, in_lambda || !plain));
            }
            K::Class | K::ObjectDeclaration | K::ClassBody | K::File | K::PrimaryConstructor => return None,
            _ => {}
        }
        n = p;
    }
    None
}

/// `getVariableElement(call, allowChainedCalls = true, allowFields = true) != null`, where greenlight
/// can tell: an assignment counts only to a local variable greenlight finds declared before it.
fn is_variable(f: &KtFile, call: u32) -> bool {
    let tree = f.tree;
    let mut from = qualified_parent(f, call).unwrap_or(call);
    let mut parent = skip_parens_up(f, tree.parent_of(from));
    // Chained calls: `val v = findViewById(…).foo().bar()`.
    while let Some(p) = parent {
        if !matches!(tree.k(p), K::DotQualified | K::SafeQualified) {
            break;
        }
        let pp = skip_parens_up(f, tree.parent_of(p));
        match pp.map(|x| tree.k(x)) {
            Some(K::DotQualified | K::SafeQualified) => {
                from = pp.unwrap();
                parent = skip_parens_up(f, tree.parent_of(from));
            }
            Some(K::Property | K::Binary) => {
                from = p;
                parent = pp;
                break;
            }
            _ => break,
        }
    }
    if let Some(p) = parent {
        if matches!(tree.k(p), K::BinaryWithType | K::IsExpr) {
            from = p;
            parent = skip_parens_up(f, tree.parent_of(p));
        }
    }
    let Some(p) = parent else { return false };
    match tree.k(p) {
        K::Property => true,
        // The left side of an elvis: UAST's temporary variable holds it.
        K::Binary if f.op_kind(p) == T::Elvis => tree.first_child(p) == Some(from),
        K::Binary if is_assignment(f, p) => match tree.first_child(p) {
            Some(left) if tree.k(left) == K::NameRef => is_local_variable(f, f.text(left), p),
            _ => false,
        },
        _ => false,
    }
}

/// Whether `name`, assigned at `at`, is a local variable declared earlier in an enclosing block.
fn is_local_variable(f: &KtFile, name: &[u8], at: u32) -> bool {
    let tree = f.tree;
    let start = f.span(at).0;
    let mut n = at;
    while let Some(p) = tree.parent_of(n) {
        match tree.k(p) {
            K::Block => {
                for s in tree.children(p) {
                    if f.span(s).0 >= start {
                        break;
                    }
                    if tree.k(s) == K::Property && f.name(s) == Some(name) {
                        return true;
                    }
                }
            }
            K::Fun | K::PropertyAccessor | K::ClassBody | K::File => return false,
            _ => {}
        }
        n = p;
    }
    false
}

/// `isReachableFrom(method, from, to)`: lint's `ReachabilityVisitor` over the method.
pub(super) fn reachable(f: &KtFile, method: u32, from: u32, target: u32) -> bool {
    let mut v = Reach { f, from, target, from_reached: false, reachable: false, finished: false, breaked: None, continued: None };
    v.accept(method);
    v.reachable
}

struct Reach<'f, 'a> {
    f: &'f KtFile<'a>,
    from: u32,
    target: u32,
    from_reached: bool,
    reachable: bool,
    finished: bool,
    breaked: Option<u32>,
    continued: Option<u32>,
}

impl Reach<'_, '_> {
    fn contains(&self, n: u32, x: u32) -> bool {
        n == x || self.f.tree.descendants(n).contains(&x)
    }

    /// `element.accept(visitor)`: `afterVisitElement` only runs when `visitElement` let the
    /// children be visited.
    fn accept(&mut self, n: u32) {
        if self.visit(n) {
            return;
        }
        let kids: Vec<u32> = self.f.tree.children(n).collect();
        for c in kids {
            self.accept(c);
        }
        if self.breaked == Some(n) {
            self.breaked = None;
        } else if self.continued == Some(n) {
            self.continued = None;
        }
    }

    fn wrapped(&self, n: u32) -> bool {
        let tree = self.f.tree;
        let Some(p) = tree.parent_of(n) else { return false };
        match tree.k(p) {
            K::Binary => self.f.op_kind(p) == T::Elvis && tree.last_child(p) == Some(n),
            K::WhenEntry => tree.last_child(p) == Some(n) && !matches!(tree.k(n), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard),
            K::Block => tree.last_child(p) == Some(n) && tree.parent_of(p).is_some_and(|g| tree.k(g) == K::WhenEntry),
            _ => false,
        }
    }

    /// The expression inside a container node (`Condition`, `Then`, `Body`, …).
    fn inner(&self, n: u32) -> Option<u32> {
        self.f.tree.first_child(n)
    }

    fn visit(&mut self, n: u32) -> bool {
        let tree = self.f.tree;
        if self.finished || self.breaked.is_some() || self.continued.is_some() {
            return true;
        }
        if n == self.from {
            self.from_reached = true;
        }
        if n == self.target {
            self.finished = true;
            if self.from_reached {
                self.reachable = true;
            }
            return true;
        }
        if self.from_reached {
            // UAST wraps some statements: the right side of an elvis is the `else` of an `if`, and
            // the last statement of a `when` branch is a yield. Neither is then a jump itself.
            let kind = if self.wrapped(n) { K::Parenthesized } else { tree.k(n) };
            match kind {
                K::Return => self.finished = true,
                K::Break => self.breaked = self.jump_target(n, true),
                K::Continue => {
                    let e = self.jump_target(n, false);
                    match e {
                        Some(e) if self.contains(e, self.target) => {
                            self.reachable = true;
                            self.finished = true;
                        }
                        _ => self.continued = e,
                    }
                }
                _ => {
                    if self.contains(n, self.target) {
                        self.reachable = true;
                        self.finished = true;
                    }
                }
            }
            return true;
        }
        match tree.k(n) {
            K::If => {
                if let Some(c) = tree.child(n, K::Condition).and_then(|c| self.inner(c)) {
                    self.accept(c);
                }
                let reached = self.from_reached;
                if let Some(t) = tree.child(n, K::Then).and_then(|c| self.inner(c)) {
                    self.accept(t);
                }
                if let Some(e) = tree.child(n, K::Else).and_then(|c| self.inner(c)) {
                    if reached == self.from_reached {
                        self.accept(e);
                    }
                }
                true
            }
            K::For | K::While | K::DoWhile => {
                // The header first (for a do-while too), then the body.
                let header = if tree.k(n) == K::For { tree.child(n, K::LoopRange) } else { tree.child(n, K::Condition) };
                if let Some(h) = header.and_then(|c| self.inner(c)) {
                    self.accept(h);
                }
                let reached = self.from_reached;
                if let Some(b) = tree.child(n, K::Body).and_then(|c| self.inner(c)) {
                    self.accept(b);
                }
                if reached != self.from_reached && self.contains(n, self.target) {
                    self.reachable = true;
                    self.finished = true;
                }
                true
            }
            K::When => {
                let kids: Vec<u32> = tree.children(n).collect();
                for &c in &kids {
                    if tree.k(c) != K::WhenEntry {
                        self.accept(c);
                    }
                }
                let reached = self.from_reached;
                // Kotlin: no fallthrough.
                for &c in &kids {
                    if tree.k(c) == K::WhenEntry && reached == self.from_reached {
                        self.accept(c);
                    }
                }
                if self.breaked == Some(n) {
                    self.breaked = None;
                }
                true
            }
            _ => false,
        }
    }

    /// `getBreakedExpression` / `getContinuedExpression`: the labelled expression, or else the
    /// nearest loop (for a `break`, also the nearest `when`: quirk, a Kotlin `break` in a `when`
    /// leaves the loop around it, but lint takes the `when`).
    fn jump_target(&self, n: u32, is_break: bool) -> Option<u32> {
        let tree = self.f.tree;
        let label = tree.child(n, K::LabelQualifier).map(|l| {
            let t = self.f.text(l);
            t.strip_prefix(b"@").unwrap_or(t)
        });
        let mut p = tree.parent_of(n);
        while let Some(x) = p {
            match label {
                Some(label) => {
                    if tree.k(x) == K::Labeled {
                        if let Some(q) = tree.child(x, K::LabelQualifier) {
                            let t = self.f.text(q);
                            if t.strip_suffix(b"@").unwrap_or(t) == label {
                                return tree.last_child(x);
                            }
                        }
                    }
                }
                None => {
                    if matches!(tree.k(x), K::For | K::While | K::DoWhile) || (is_break && tree.k(x) == K::When) {
                        return Some(x);
                    }
                }
            }
            p = tree.parent_of(x);
        }
        None
    }
}
