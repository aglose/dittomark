//! Androidx compose foundation lint: the checks that ship inside the library's AAR
//! (`FoundationIssueRegistry`), as shipped in compose foundation 1.13.0.
//!
//! Source: https://github.com/androidx/androidx/tree/androidx-main/compose/foundation/foundation-lint/src/main/java/androidx/compose/foundation/lint
//! (`NonLambdaOffsetModifierDetector`, `BoxWithConstraintsDetector`, `TextFieldBufferAppendDetector`),
//! checked against the 1.13.0 `lint.jar`, the oracle of every fixture here (`lint-args` beside each).
//! Issues ported: UseOfNonLambdaOffsetOverload. The rest are in `UNPORTED`.
//!
//! Kotlin only. lint resolves the call and the declarations the arguments name, and asks for their
//! types; greenlight reads the types where the source spells them out or where a library function with
//! a known return type produces them (see `UseOfNonLambdaOffsetOverload` below), and leaves the
//! rest out (a miss, never a guess).

use super::compose_runtime::shadowed;
use super::compose_ui::resolve_local_exact as resolve_local;
use super::types::Typed;
use crate::rules::lint::chrome_os_source::type_name;
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::ty::{self, Ty};
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static USE_OF_NON_LAMBDA_OFFSET_OVERLOAD: RuleMeta = RuleMeta {
    id: "UseOfNonLambdaOffsetOverload",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static UNUSED_BOX_WITH_CONSTRAINTS_SCOPE: RuleMeta = RuleMeta {
    id: "UnusedBoxWithConstraintsScope",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static TEXT_FIELD_BUFFER_INTERNAL_APPEND: RuleMeta = RuleMeta {
    id: "TextFieldBufferInternalAppend",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &USE_OF_NON_LAMBDA_OFFSET_OVERLOAD,
    &UNUSED_BOX_WITH_CONSTRAINTS_SCOPE,
    &TEXT_FIELD_BUFFER_INTERNAL_APPEND,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const LAYOUT: &str = "androidx.compose.foundation.layout";
const BOX_WITH_CONSTRAINTS_SCOPE: &str = "androidx.compose.foundation.layout.BoxWithConstraintsScope";
const TEXT_FIELD_BUFFER: &str = "androidx.compose.foundation.text.input.TextFieldBuffer";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, call: u32, out: &mut Sink) {
        let Some(name @ (b"offset" | b"absoluteOffset")) = callee_name(f, call) else { return };
        non_lambda_offset(f, call, name, out);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        match callee_name(cx.f, call) {
            Some(b"BoxWithConstraints") if out.is_enabled(&UNUSED_BOX_WITH_CONSTRAINTS_SCOPE) => {
                unused_box_with_constraints_scope(cx, call, out);
            }
            Some(b"append") if out.is_enabled(&TEXT_FIELD_BUFFER_INTERNAL_APPEND) => {
                text_field_buffer_internal_append(cx, call, out);
            }
            _ => {}
        }
    }
}

/// `NonLambdaOffsetModifierDetector`: `Modifier.offset(x, y)` / `absoluteOffset(x, y)` (the `Dp`
/// overloads, not the `Density.() -> IntOffset` ones) whose arguments name something
/// "state backed": a local variable delegated (`by`) to a `State`, or a variable or parameter
/// whose type is a `State` or an `Animatable` (lint also counts a member of those classes, such as
/// `.value`, which needs its receiver's type: greenlight sees it through the receiver when that is a
/// name it can type).
///
/// Types greenlight knows: a declared type naming `State`, `MutableState`, their primitive
/// specialisations (`IntState`, `MutableFloatState`, …) or `Animatable`; and an initializer (or
/// delegate) that is a call of a compose function returning one of them (`mutableStateOf`,
/// `derivedStateOf`, `animate*AsState`, `Transition.animate*`, `collectAsState`, `Animatable`, …),
/// possibly inside `remember { }`, or a name of such a variable. Any other name is taken as not
/// state backed, which can only make greenlight miss a finding.
fn non_lambda_offset(f: &KtFile, call: u32, name: &[u8], out: &mut Sink) {
    // The lambda overload takes a lambda; the `Dp` one cannot.
    if f.tree.child(call, K::LambdaArgument).is_some() {
        return;
    }
    let args: Vec<u32> = value_args(f, call).filter_map(|a| arg_expression(f, a)).collect();
    if args.is_empty() || args.iter().any(|&e| f.tree.k(deparenthesize(f, e)) == K::Lambda) {
        return;
    }
    let state_backed = args.iter().any(|&e| f.tree.descendants(e).chain(std::iter::once(e)).any(|n| is_state_backed_reference(f, n)));
    if !state_backed {
        return;
    }
    if !is_call_to(f, call, name, LAYOUT) || !on_modifier(f, call) {
        return;
    }
    out.report(&USE_OF_NON_LAMBDA_OFFSET_OVERLOAD, call, f.span(call).0, "State backed values should use the lambda overload of Modifier.offset");
}

/// Whether the receiver of `offset(…)` is a `Modifier`, which lint asks of the function it
/// resolves to. On a receiver of another type the call is that type's member (`Rect.offset(dx,
/// dy)`, measured: not reported), so the receiver must be known to be a `Modifier`: the `Modifier`
/// companion, a name declared `Modifier` (a parameter or variable around), or a chain of calls
/// starting from one of those (`Modifier.padding(…).offset(…)`: what a modifier's factory or
/// member returns is a `Modifier`). Without a receiver, the implicit one is taken to be (a member
/// `offset` of this file is ruled out by `shadowed`).
fn on_modifier(f: &KtFile, call: u32) -> bool {
    let Some(parent) = f.tree.parent_of(call).filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)) else { return true };
    let Some((mut recv, sel)) = qualified_parts(f, parent) else { return false };
    if sel != call {
        return true;
    }
    if f.text(recv) == LAYOUT.as_bytes() {
        return true;
    }
    loop {
        recv = deparenthesize_only(f, recv);
        match f.tree.k(recv) {
            K::DotQualified | K::SafeQualified => {
                let Some((r, s)) = qualified_parts(f, recv) else { return false };
                if f.tree.k(s) != K::Call {
                    // `Modifier.Companion`, `androidx.compose.ui.Modifier`
                    return is_modifier_name(f, recv);
                }
                recv = r;
            }
            K::Call => return false,
            K::NameRef => return is_modifier_name(f, recv),
            _ => return false,
        }
    }
}

/// `Modifier` (the companion, as the file's imports make it compose's), written out in full, or a
/// variable or parameter declared with the type `Modifier`.
fn is_modifier_name(f: &KtFile, e: u32) -> bool {
    const MODIFIER: &str = "androidx.compose.ui.Modifier";
    let text = f.text(e);
    if text == MODIFIER.as_bytes() || text == b"androidx.compose.ui.Modifier.Companion" {
        return true;
    }
    if f.tree.k(e) == K::DotQualified {
        // `Modifier.Companion`
        let Some((r, s)) = qualified_parts(f, e) else { return false };
        return f.text(s) == b"Companion" && f.tree.k(r) == K::NameRef && is_modifier_name(f, r);
    }
    if f.tree.k(e) != K::NameRef {
        return false;
    }
    match resolve_local(f, e, text) {
        Some(d) => matches!(f.tree.k(d), K::Property | K::ValueParameter)
            && declared_type(f, d).and_then(|t| type_name(f, t)).is_some_and(|n| n == MODIFIER.as_bytes() || (n == b"Modifier" && refers_to_type(f, n, MODIFIER))),
        None => text == b"Modifier" && refers_to_type(f, text, MODIFIER),
    }
}

/// `skipParenthesizedExprDown`: parentheses only.
fn deparenthesize_only(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        match f.tree.last_child(e) {
            Some(c) => e = c,
            None => break,
        }
    }
    e
}

/// Whether a call of `name` is the top-level (extension) function `package.name`: by the file's
/// imports, or written with the package in front.
fn is_call_to(f: &KtFile, call: u32, name: &[u8], package: &str) -> bool {
    if let Some(p) = f.tree.parent_of(call).filter(|&p| matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)) {
        if let Some((r, s)) = qualified_parts(f, p) {
            if s == call && f.text(r) == package.as_bytes() {
                return true;
            }
        }
    }
    refers_to(f, name, &format!("{package}.{}", String::from_utf8_lossy(name))) && !shadowed(f, call, name)
}

/// A `USimpleNameReferenceExpression` UAST visits in an argument whose declaration is state
/// backed. UAST does not visit a callee, a type's name or a named argument's name as one; a
/// selector (`x.name`) is looked up only after `this.`, where it is a member of the class around.
fn is_state_backed_reference(f: &KtFile, n: u32) -> bool {
    if f.tree.k(n) != K::NameRef {
        return false;
    }
    let Some(parent) = f.tree.parent_of(n) else { return false };
    match f.tree.k(parent) {
        K::Call if f.tree.first_child(parent) == Some(n) => return false,
        K::UserType | K::ValueArgumentName => return false,
        K::DotQualified | K::SafeQualified => {
            if let Some((recv, sel)) = qualified_parts(f, parent) {
                if sel == n {
                    if !(f.tree.k(recv) == K::This && f.tree.child(recv, K::LabelQualifier).is_none()) {
                        return false;
                    }
                    // `this.x`: a member of the class whose `this` it is, never a local `x`.
                    return this_member(f, parent, f.text(n)).is_some_and(|d| decl_is_state(f, d, 0));
                }
            }
        }
        _ => {}
    }
    let Some(decl) = resolve_local(f, n, f.text(n)) else { return false };
    decl_is_state(f, decl, 0)
}

/// The property `this.name` reads, where `this` is known to be the class around: inside a member
/// function (without a receiver), an accessor, an initializer or a property's initializer of the
/// class, with no lambda in between (a lambda may have a receiver, which would be `this`).
fn this_member(f: &KtFile, from: u32, name: &[u8]) -> Option<u32> {
    let mut cur = f.tree.parent_of(from);
    while let Some(n) = cur {
        match f.tree.k(n) {
            K::FunctionLiteral | K::ObjectLiteral => return None,
            K::Fun if is_local(f, n) || f.name_node(n).is_none() || receiver_type(f, n).is_some() => return None,
            K::ClassBody => {
                let member = f.tree.children(n).find(|&m| f.tree.k(m) == K::Property && f.name(m) == Some(name));
                if member.is_some() {
                    return member;
                }
                let ctor = f.tree.parent_of(n).and_then(|c| f.tree.child(c, K::PrimaryConstructor))?;
                return value_params(f, ctor)
                    .find(|&p| f.name(p) == Some(name) && (f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some()));
            }
            K::File => return None,
            _ => {}
        }
        cur = f.tree.parent_of(n);
    }
    None
}

/// `isDelegateOfState() || isStateOrAnimatableVariable()` for a declaration greenlight found.
fn decl_is_state(f: &KtFile, decl: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    match f.tree.k(decl) {
        K::Property => {
            if let Some(delegate) = f.tree.child(decl, K::PropertyDelegate) {
                // A delegated variable's type is the value's; only a local one counts, by its
                // delegate's type (`ULocalVariable`).
                return is_local(f, decl) && f.tree.first_child(delegate).is_some_and(|e| expr_is_state(f, e, depth + 1));
            }
            match declared_type(f, decl) {
                Some(t) => type_is_state(f, t),
                None => initializer(f, decl).is_some_and(|e| expr_is_state(f, e, depth + 1)),
            }
        }
        K::ValueParameter => declared_type(f, decl).is_some_and(|t| type_is_state(f, t)),
        _ => false,
    }
}

const RUNTIME: &str = "androidx.compose.runtime";
const ANIMATION_CORE: &str = "androidx.compose.animation.core";
const ANIMATION: &str = "androidx.compose.animation";

/// The classes whose type (or subtype) makes a variable state backed, by package.
const STATE_TYPES: &[(&str, &[&str])] = &[
    (
        RUNTIME,
        &[
            "State", "MutableState", "IntState", "MutableIntState", "FloatState", "MutableFloatState", "LongState", "MutableLongState",
            "DoubleState", "MutableDoubleState",
        ],
    ),
    (ANIMATION_CORE, &["Animatable"]),
];

/// Functions that return a `State` (or a subtype) or an `Animatable`, by package.
const STATE_FACTORIES: &[(&str, &[&str])] = &[
    (
        RUNTIME,
        &[
            "mutableStateOf", "mutableIntStateOf", "mutableFloatStateOf", "mutableLongStateOf", "mutableDoubleStateOf", "derivedStateOf",
            "rememberUpdatedState", "produceState", "collectAsState",
        ],
    ),
    (
        ANIMATION_CORE,
        &[
            "Animatable", "animateDpAsState", "animateFloatAsState", "animateIntAsState", "animateOffsetAsState", "animateSizeAsState",
            "animateIntOffsetAsState", "animateIntSizeAsState", "animateRectAsState", "animateValueAsState", "animateFloat", "animateDp",
            "animateOffset", "animateSize", "animateIntOffset", "animateInt", "animateIntSize", "animateRect", "animateValue",
        ],
    ),
    (ANIMATION, &["animateColorAsState", "animateColor"]),
    ("androidx.lifecycle.compose", &["collectAsStateWithLifecycle"]),
];

/// The functions whose value is their lambda's: `remember { mutableStateOf(…) }` is a
/// `MutableState`.
const REMEMBER: &[(&str, &str)] = &[(RUNTIME, "remember"), ("androidx.compose.runtime.saveable", "rememberSaveable")];

fn type_is_state(f: &KtFile, typeref: u32) -> bool {
    let Some(name) = type_name(f, typeref) else { return false };
    STATE_TYPES.iter().any(|(pkg, names)| {
        names.iter().any(|n| {
            let fq = format!("{pkg}.{n}");
            if name.contains(&b'.') {
                name == fq.as_bytes()
            } else {
                name == n.as_bytes() && refers_to_type(f, name, &fq)
            }
        })
    })
}

/// Whether an expression's type is known to be a `State` or an `Animatable`.
fn expr_is_state(f: &KtFile, e: u32, depth: u32) -> bool {
    if depth > 8 {
        return false;
    }
    let e = deparenthesize(f, e);
    // A call, possibly the selector of `receiver.call()` (an extension such as `collectAsState`).
    let call = match f.tree.k(e) {
        K::Call => e,
        K::DotQualified | K::SafeQualified => match qualified_parts(f, e) {
            Some((_, s)) if f.tree.k(s) == K::Call => s,
            _ => return false,
        },
        K::NameRef => {
            return resolve_local(f, e, f.text(e)).is_some_and(|d| decl_is_state(f, d, depth + 1));
        }
        _ => return false,
    };
    let Some(name) = callee_name(f, call) else { return false };
    let name_str = std::str::from_utf8(name).unwrap_or("");
    let calls = |pkg: &str| is_call_to(f, call, name, pkg);
    if STATE_FACTORIES.iter().any(|(pkg, names)| names.contains(&name_str) && calls(pkg)) {
        return true;
    }
    if REMEMBER.iter().any(|(pkg, n)| *n == name_str && calls(pkg)) {
        // The trailing lambda's last statement.
        let lambda = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument).last().and_then(|a| f.tree.first_child(a));
        let last = lambda
            .filter(|&l| f.tree.k(l) == K::Lambda)
            .and_then(|l| f.tree.child(l, K::FunctionLiteral))
            .and_then(|fl| f.tree.child(fl, K::Block))
            .and_then(|b| f.tree.last_child(b));
        return last.is_some_and(|s| expr_is_state(f, s, depth + 1));
    }
    false
}

// --- BoxWithConstraintsDetector (UnusedBoxWithConstraintsScope) --------------------------------

/// `BoxWithConstraintsDetector`: `androidx.compose.foundation.layout.BoxWithConstraints` whose
/// `content` lambda never uses `BoxWithConstraintsScope` (`this`, a property declared on or
/// extending `BoxWithConstraintsScope`, a call whose receiver inherits from
/// `BoxWithConstraintsScope`, or invoking a function type whose receiver/first parameter inherits
/// from `BoxWithConstraintsScope`).
fn unused_box_with_constraints_scope(cx: &mut Typed, call: u32, out: &mut Sink) {
    let Ok(callees) = cx.callees(call) else { return };
    if callees.is_empty()
        || !callees.iter().all(|c| !c.sig.member && &*c.sig.owner == LAYOUT && &*c.sig.name == "BoxWithConstraints")
    {
        return;
    }
    // Find the argument mapped to the `content` parameter across all callees.
    let mut content_arg: Option<u32> = None;
    for c in &callees {
        let Some(args) = cx.arguments(call, c) else { return };
        let Some(&(expr, _)) = args.iter().find(|&&(_, idx)| c.sig.params.get(idx).is_some_and(|p| &*p.name == "content")) else {
            return;
        };
        match content_arg {
            None => content_arg = Some(expr),
            Some(prev) if prev == expr => {}
            Some(_) => return,
        }
    }
    let Some(content_expr) = content_arg else { return };
    let lambda = deparenthesize_only(cx.f, content_expr);
    let is_lambda = matches!(cx.f.tree.k(lambda), K::Lambda)
        || (cx.f.tree.k(lambda) == K::Fun && cx.f.name_node(lambda).is_none());
    if !is_lambda {
        return;
    }

    let f = cx.f;
    let tree = f.tree;
    let mut uncertain = false;
    for n in tree.descendants(lambda) {
        match tree.k(n) {
            K::This => return,
            K::Call => match call_uses_box_scope(cx, n) {
                Some(true) => return,
                Some(false) => {}
                None => uncertain = true,
            },
            K::NameRef => {
                if skip_name_ref(f, n) {
                    continue;
                }
                match name_ref_uses_box_scope(cx, n) {
                    Some(true) => return,
                    Some(false) => {}
                    None => uncertain = true,
                }
            }
            _ => {}
        }
    }
    if uncertain {
        return;
    }
    out.report(&UNUSED_BOX_WITH_CONSTRAINTS_SCOPE, call, f.span(lambda).0, "BoxWithConstraints scope is not used");
}

fn skip_name_ref(f: &KtFile, n: u32) -> bool {
    let Some(p) = f.tree.parent_of(n) else { return true };
    match f.tree.k(p) {
        K::Call if f.tree.first_child(p) == Some(n) => true,
        K::UserType | K::ValueArgumentName | K::LabelQualifier => true,
        _ => false,
    }
}

fn type_uses_box_scope(cx: &mut Typed, ty: &Ty) -> Option<bool> {
    match ty {
        Ty::Class { fq, .. } => {
            if cx.is_subclass_of(fq, BOX_WITH_CONSTRAINTS_SCOPE) {
                return Some(true);
            }
            if let Some((recv, params, _)) = ty::fn_parts(ty) {
                if let Some(r) = recv {
                    return match ty::fq_of(r) {
                        Some(rfq) => Some(cx.is_subclass_of(rfq, BOX_WITH_CONSTRAINTS_SCOPE)),
                        None => None,
                    };
                }
                if let Some(first) = params.first() {
                    return match ty::fq_of(first) {
                        Some(pfq) => Some(cx.is_subclass_of(pfq, BOX_WITH_CONSTRAINTS_SCOPE)),
                        None => None,
                    };
                }
            }
            Some(false)
        }
        Ty::Param { .. } => Some(false),
        Ty::Unknown => None,
    }
}

fn call_uses_box_scope(cx: &mut Typed, call: u32) -> Option<bool> {
    // Check explicit receiver first.
    if let Some(recv) = cx.sem.call_receiver(call) {
        match cx.sem.qualifier(recv) {
            Qual::Class(_) | Qual::Package(_) => return Some(false),
            Qual::Unknown(_) => return None,
            Qual::Value => {
                let rty = cx.sem.type_of(recv);
                return type_uses_box_scope(cx, &rty);
            }
        }
    }
    // Unqualified call: check if invoking a function-typed local/member/top-level variable
    // (e.g. `customContent()` where `customContent: @Composable BoxWithConstraintsScope.() -> Unit`).
    if let Some(callee) = cx.f.tree.first_child(call).filter(|&c| cx.f.tree.k(c) == K::NameRef) {
        match cx.sem.resolve_value(callee, cx.f.text(callee)) {
            Val::Local(l) => {
                let lt = cx.sem.local_type(l);
                if type_uses_box_scope(cx, &lt)? {
                    return Some(true);
                }
            }
            Val::Member(m) => {
                let mt = ty::subst(&m.sig.ret, &m.env);
                if type_uses_box_scope(cx, &mt)? {
                    return Some(true);
                }
            }
            Val::Top(sigs) => {
                for s in &sigs {
                    if s.kind == SigKind::Prop && type_uses_box_scope(cx, &s.ret)? {
                        return Some(true);
                    }
                }
            }
            _ => {}
        }
    }
    let Ok(cands) = cx.sem.call_cands(call) else { return None };
    if cands.is_empty() {
        return None;
    }
    for c in &cands {
        if let Some(ref rt) = c.recv {
            if type_uses_box_scope(cx, rt)? {
                return Some(true);
            }
        }
    }
    Some(false)
}

fn name_ref_uses_box_scope(cx: &mut Typed, n: u32) -> Option<bool> {
    let f = cx.f;
    let tree = f.tree;
    if let Some(p) = tree.parent_of(n).filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified)) {
        if let Some((recv, sel)) = qualified_parts(f, p) {
            if sel == n {
                return match cx.sem.qualifier(recv) {
                    Qual::Class(_) | Qual::Package(_) => Some(false),
                    Qual::Unknown(_) => None,
                    Qual::Value => {
                        let rty = cx.sem.type_of(recv);
                        let Some(rfq) = ty::fq_of(&rty) else { return None };
                        if !cx.is_subclass_of(rfq, BOX_WITH_CONSTRAINTS_SCOPE) {
                            return Some(false);
                        }
                        let name = std::str::from_utf8(f.text(n)).unwrap_or("").trim_matches('`');
                        let (mems, complete) = cx.sem.members(&rty, name);
                        if mems.iter().any(|m| m.sig.kind == SigKind::Prop && &*m.sig.owner == BOX_WITH_CONSTRAINTS_SCOPE) {
                            return Some(true);
                        }
                        if !complete {
                            return None;
                        }
                        // Check extension properties with receiver `BoxWithConstraintsScope`.
                        let sc = cx.sem.scan_scopes(cx.sem.fs, name);
                        if sc.levels.iter().flat_map(|l| l.iter()).any(|s| {
                            s.kind == SigKind::Prop
                                && s.recv.as_ref().and_then(ty::fq_of) == Some(BOX_WITH_CONSTRAINTS_SCOPE)
                        }) {
                            return Some(true);
                        }
                        if sc.unknown_explicit || sc.unknown_star {
                            return None;
                        }
                        Some(false)
                    }
                };
            }
        }
    }
    match cx.sem.resolve_value(n, f.text(n)) {
        Val::Local(_) | Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) | Val::NodeMember(_) => Some(false),
        Val::Member(m) => Some(m.sig.kind == SigKind::Prop && &*m.sig.owner == BOX_WITH_CONSTRAINTS_SCOPE),
        Val::Top(sigs) => Some(sigs.iter().any(|s| {
            s.kind == SigKind::Prop
                && s.recv.as_ref().and_then(ty::fq_of) == Some(BOX_WITH_CONSTRAINTS_SCOPE)
        })),
        Val::Unknown(_) => None,
    }
}

// --- TextFieldBufferAppendDetector (TextFieldBufferInternalAppend) -----------------------------

/// `TextFieldBufferAppendDetector`: any `append(...)` call whose receiver type inherits from
/// `androidx.compose.foundation.text.input.TextFieldBuffer`, inside a file whose package starts
/// with `androidx.compose.foundation`.
fn text_field_buffer_internal_append(cx: &mut Typed, call: u32, out: &mut Sink) {
    if !cx.sem.fs.package.starts_with("androidx.compose.foundation") {
        return;
    }
    let Ok(cands) = cx.sem.call_cands(call) else { return };
    if cands.is_empty() {
        return;
    }
    let on_buffer = cands.iter().all(|c| {
        c.recv
            .as_ref()
            .and_then(ty::fq_of)
            .is_some_and(|fq| cx.is_subclass_of(fq, TEXT_FIELD_BUFFER))
    });
    if !on_buffer {
        return;
    }
    let at = match cx.f.tree.parent_of(call) {
        Some(p) if matches!(cx.f.tree.k(p), K::DotQualified | K::SafeQualified) && cx.f.tree.last_child(p) == Some(call) => {
            cx.f.span(p).0
        }
        _ => cx.f.span(call).0,
    };
    out.report(
        &TEXT_FIELD_BUFFER_INTERNAL_APPEND,
        call,
        at,
        "Do not use `append` on TextFieldBuffer internally as it swallows the hardware source tracking information. Use the internal `replace` overload instead.",
    );
}
