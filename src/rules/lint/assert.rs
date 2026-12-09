//! lint's `AssertDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/AssertDetector.kt`.
//! Issues:
//! - ExpensiveAssertion: Expensive Assertions (off by default)
//! - AssertionSideEffect: Assertions with Side Effects
//!
//! Kotlin only: the detector's Java branch (`assert` statements) is not ported because greenlight
//! does not parse Java. In Kotlin it visits calls of the standard library's `assert` and
//! inspects the condition (the first argument; the last one when the first is a lambda).
//!
//! **What lint resolves, and how greenlight decides it.** Both issues walk the condition's syntax,
//! which greenlight has, except at a call: lint resolves the call and either reads the called
//! function's body (a function declared in the project's Kotlin sources) or goes by the
//! function's name (and, for `AssertionSideEffect`, its package) when it comes from a library.
//! greenlight cannot resolve, so it decides a call only where its name settles it:
//!
//! - A call whose name nothing in the project declares (no function, class, object, type alias,
//!   property or parameter of that name in any analysed Kotlin file) cannot reach a source
//!   function, so it is a library call (in compiled code every call resolves). Every such name is
//!   noted with `Sink::mention` while files go by, under a prefix no `.name` mention can have,
//!   and checked in `finish`.
//! - `ExpensiveAssertion`: a library call is cheap if its name is `isEmpty`, `isNotEmpty` or
//!   `contains`, else expensive.
//! - `AssertionSideEffect`: a library call has a side effect only if its name is `add`,
//!   `remove`, `put`, `delete`, `mkdir`, `mkdirs` or `setX` *and* its package is not `kotlin…`.
//!   The package needs the receiver's type, so a call with one of those names is undecided.
//!
//! A finding that depends on a call greenlight cannot decide is not reported (a missed finding,
//! never a wrong one); see `known gaps` in the port report. The call `assert` itself is the
//! standard library's when the file does not import another `assert` and nothing in the project
//! declares one (or it is written `kotlin.assert`).
//!
//! The walks reproduce lint's, quirks included: an `else ->` when-branch counts as "within an
//! assertion status check" (an empty `caseValues.all { }` is true); a side effect is looked for
//! neither under `!`/`-`/`!!` nor in an elvis, `when`, lambda, labeled expression or a local
//! declaration's initializer; a string template is a polyadic expression whose entries are one
//! level deeper; a side effect found in a block is reported at the outermost block on the way.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static EXPENSIVE_ASSERTION: RuleMeta = RuleMeta {
    id: "ExpensiveAssertion",
    origin: Origin::Lint,
    set: "Performance",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ASSERTION_SIDE_EFFECT: RuleMeta = RuleMeta {
    id: "AssertionSideEffect",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&EXPENSIVE_ASSERTION, &ASSERTION_SIDE_EFFECT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A finding that holds unless one of the call names it went by is declared in the project:
/// a = message, b = the names, space-separated; n = 0 for ExpensiveAssertion, 1 for
/// AssertionSideEffect.
const FINDING: u16 = 1;

/// Prefix of this check's mentions: a name declared in the project. No Kotlin name after a dot
/// (the engine's own mentions) starts with a NUL byte.
const DECLARED: &[u8] = b"\0assert-declared:";

/// lint's limits on the command line (`LintClient.isStudio` is false).
const MAX_RECURSION_DEPTH: u32 = 10;
const MAX_STATEMENT_COUNT: usize = 20;
/// `isExpensive` gives up (and says expensive) at this depth.
const EXPENSIVE_DEPTH: u32 = 4;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun, K::Class, K::ObjectDeclaration, K::TypeAlias, K::Property, K::ValueParameter, K::DestructuringEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) != K::Call {
            if let Some(name) = f.name(n) {
                with_key(name, |k| out.mention(k));
            }
            return;
        }
        if callee_name(f, n) != Some(b"assert") {
            return;
        }
        check_assert(f, n, out);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(FINDING) {
            let names = p.s(fact.b);
            if names.split(|&b| b == b' ').any(|name| !name.is_empty() && with_key(name, |k| p.mentioned(k))) {
                continue;
            }
            let issue = if fact.n == 0 { &EXPENSIVE_ASSERTION } else { &ASSERTION_SIDE_EFFECT };
            out.report(issue, fact, p.str(fact.a));
        }
    }
}

/// `DECLARED` followed by the name, without allocating for names of usual length.
fn with_key<R>(name: &[u8], g: impl FnOnce(&[u8]) -> R) -> R {
    let mut buf = [0u8; 96];
    let len = DECLARED.len() + name.len();
    if len <= buf.len() {
        buf[..DECLARED.len()].copy_from_slice(DECLARED);
        buf[DECLARED.len()..len].copy_from_slice(name);
        g(&buf[..len])
    } else {
        let mut v = DECLARED.to_vec();
        v.extend_from_slice(name);
        g(&v)
    }
}

/// The names of the calls a result went by, to be checked against the project's declarations
/// in `finish`.
struct Names<'a> {
    calls: [&'a [u8]; 16],
    len: usize,
    /// More calls than fit: the result is not used.
    overflow: bool,
}

impl<'a> Names<'a> {
    fn new() -> Names<'a> {
        Names { calls: [b""; 16], len: 0, overflow: false }
    }

    fn push(&mut self, name: &'a [u8]) {
        if self.len == self.calls.len() {
            self.overflow = true;
        } else {
            self.calls[self.len] = name;
            self.len += 1;
        }
    }
}

/// The name of the function a call reaches if it is a library call: the callee's name, or
/// `invoke` for a callee that is not a name (`(f)()`, `{ … }()`). `None` when the name does not
/// settle it: `it` (a lambda parameter of unknown type) or an import alias (lint goes by the
/// declared name).
fn call_name<'a>(f: &KtFile<'a>, call: u32) -> Option<&'a [u8]> {
    let Some(name) = callee_name(f, call) else { return Some(b"invoke") };
    if name == b"it" || imports(f).any(|i| i.alias == Some(name)) {
        return None;
    }
    Some(name)
}

/// The names the walks went by, space-separated, with `assert` unless the call is known to be
/// the standard library's.
fn names_text(names: &Names, assert_name: bool) -> Vec<u8> {
    let mut v = Vec::new();
    if assert_name {
        v.extend_from_slice(b"assert");
    }
    for name in &names.calls[..names.len] {
        v.push(b' ');
        v.extend_from_slice(name);
    }
    v
}

fn check_assert(f: &KtFile, call: u32, out: &mut Sink) {
    // Which `assert`: lint requires the standard library's (kotlin.PreconditionsKt…).
    let assert_name = match f.tree.parent_of(call) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) => {
            let Some((receiver, selector)) = qualified_parts(f, p) else { return };
            if selector != call || f.tree.k(receiver) != K::NameRef || f.text(receiver) != b"kotlin" || f.tree.k(p) != K::DotQualified {
                return;
            }
            false
        }
        _ => {
            match imported(f, b"assert") {
                Some(b"kotlin.assert") => false,
                // Another `assert` imported by name: not the standard library's (or, when that
                // one does not apply, a fallback greenlight cannot tell).
                Some(_) => return,
                None => true,
            }
        }
    };

    // The arguments as UAST lists them: value arguments, then trailing lambdas.
    let mut first = None;
    let mut last = None;
    if let Some(list) = f.tree.child(call, K::ValueArgumentList) {
        for a in f.tree.children(list).filter(|&a| f.tree.k(a) == K::ValueArgument) {
            let Some(e) = arg_expression(f, a) else { return };
            first.get_or_insert(e);
            last = Some(e);
        }
    }
    for a in f.tree.children(call).filter(|&a| f.tree.k(a) == K::LambdaArgument) {
        let Some(e) = f.tree.first_child(a) else { return };
        first.get_or_insert(e);
        last = Some(e);
    }
    let Some(first) = first else { return };
    let first = skip_parens(f, first);
    // `skipParenthesizedExprDown()` on the first; the last as it is when the first is a lambda.
    let condition = if f.tree.k(first) == K::Lambda { last.unwrap_or(first) } else { first };

    // ExpensiveAssertion.
    let mut names = Names::new();
    if expensive(f, condition, 0, &mut names) == Ev::True && !names.overflow && !within_assertion_status_check(f, call) {
        let mut msg = String::from("Kotlin assertion arguments are always evaluated, even when assertions are off");
        // `getParentOfType(UClass)` has a source element unless the call is in a top-level
        // function or property (the file facade).
        if f.tree.ancestor(call, &[K::Class, K::ObjectDeclaration, K::EnumEntry]).is_some() {
            msg.push_str(". Consider surrounding assertion with `if (javaClass.desiredAssertionStatus()) { assert(...) }`");
        }
        let text = names_text(&names, assert_name);
        out.fact(FINDING, call, span_start(f, condition), msg.as_bytes(), &text, b"", 0);
    }

    // AssertionSideEffect.
    let mut names = Names::new();
    if let Se::Found(at, text_node) = side_effect(f, condition, 0, &mut names) {
        if !names.overflow {
            let msg = format!("Assertion condition has a side effect: {}", f.text_str(text_node));
            let text = names_text(&names, assert_name);
            out.fact(FINDING, condition, span_start(f, at), msg.as_bytes(), &text, b"", 1);
        }
    }
}

fn span_start(f: &KtFile, n: u32) -> u32 {
    f.span(n).0
}

/// `skipParenthesizedExprDown`: parentheses only. (An annotated expression is its base
/// expression in UAST, so it is skipped as well.)
fn skip_parens(f: &KtFile, mut n: u32) -> u32 {
    loop {
        match f.tree.k(n) {
            K::Parenthesized | K::Annotated => match f.tree.last_child(n) {
                Some(c) => n = c,
                None => return n,
            },
            _ => return n,
        }
    }
}

/// The expression a container node (`Condition`, `Then`, `Else`, `Body`) holds.
fn contained(f: &KtFile, container: Option<u32>) -> Option<u32> {
    f.tree.first_child(container?)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Ev {
    True,
    False,
    /// lint's answer needs what greenlight does not know.
    Unknown,
}

/// lint's `isExpensive(argument, depth)`. A call counts as a library call; the names of the
/// calls a `True` went by are left in `names` (the others are dropped: an OR is true whatever
/// they turn out to be).
fn expensive<'a>(f: &KtFile<'a>, n: u32, depth: u32, names: &mut Names<'a>) -> Ev {
    if depth == EXPENSIVE_DEPTH {
        return Ev::True;
    }
    match f.tree.k(n) {
        // ULiteralExpression, UInstanceExpression.
        K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null | K::This | K::Super => Ev::False,
        K::IsExpr => Ev::False,
        K::BinaryWithType => match f.tree.first_child(n) {
            Some(e) => expensive(f, e, depth + 1, names),
            None => Ev::True,
        },
        // An elvis is not a UPolyadicExpression (it is a UExpressionList): "method invocations etc".
        K::Binary if f.op_kind(n) == T::Elvis => Ev::True,
        K::Binary => {
            let operands = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
            any_expensive(f, operands, depth + 1, names)
        }
        // A string template is a polyadic expression of its entries; `""` has one empty literal.
        K::StringTemplate => {
            if depth + 1 == EXPENSIVE_DEPTH {
                return Ev::True;
            }
            let operands = f.tree.children(n).filter_map(|e| match f.tree.k(e) {
                K::LongTemplateEntry | K::ShortTemplateEntry => f.tree.first_child(e),
                _ => None,
            });
            any_expensive(f, operands, depth + 1, names)
        }
        // Not +1: "cheap and want to allow parenthesis mode tests". An annotated expression is
        // its base expression in UAST.
        K::Parenthesized | K::Annotated => match f.tree.last_child(n) {
            Some(e) => expensive(f, e, depth, names),
            None => Ev::True,
        },
        K::Prefix => match f.tree.last_child(n) {
            Some(e) if f.tree.k(e) != K::OperationRef => expensive(f, e, depth + 1, names),
            _ => Ev::True,
        },
        K::Postfix => match f.tree.first_child(n) {
            Some(e) if f.tree.k(e) != K::OperationRef => expensive(f, e, depth + 1, names),
            _ => Ev::True,
        },
        K::NameRef => Ev::False,
        K::DotQualified | K::SafeQualified => Ev::False,
        K::Call => {
            let Some(name) = call_name(f, n) else { return Ev::Unknown };
            names.push(name);
            if name == b"isEmpty" || name == b"isNotEmpty" || name == b"contains" {
                Ev::False
            } else {
                Ev::True
            }
        }
        K::ArrayAccess => match f.tree.child(n, K::Indices) {
            Some(ix) => any_expensive(f, f.tree.children(ix), depth + 1, names),
            None => Ev::False,
        },
        // "Method invocations etc".
        _ => Ev::True,
    }
}

fn any_expensive<'a>(f: &KtFile<'a>, operands: impl Iterator<Item = u32>, depth: u32, names: &mut Names<'a>) -> Ev {
    let mut unknown = false;
    for o in operands {
        let mark = names.len;
        match expensive(f, o, depth, names) {
            Ev::True => return Ev::True,
            Ev::False => names.len = mark,
            Ev::Unknown => {
                names.len = mark;
                unknown = true;
            }
        }
    }
    if unknown {
        Ev::Unknown
    } else {
        Ev::False
    }
}

/// lint's `isWithinAssertionStatusCheck`: an enclosing `if` whose condition, or `when` branch
/// all of whose conditions (vacuously, for `else`), mention `desiredAssertionStatus`.
fn within_assertion_status_check(f: &KtFile, call: u32) -> bool {
    let mut p = f.tree.parent_of(call);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::If => {
                if let Some(c) = contained(f, f.tree.child(a, K::Condition)) {
                    if mentions_status(f.text(c)) {
                        return true;
                    }
                }
            }
            K::WhenEntry => {
                let all = f
                    .tree
                    .children(a)
                    .filter(|&c| matches!(f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern))
                    .all(|c| mentions_status(f.text(c)));
                if all {
                    return true;
                }
            }
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    false
}

fn mentions_status(text: &[u8]) -> bool {
    const S: &[u8] = b"desiredAssertionStatus";
    text.windows(S.len()).any(|w| w == S)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Se {
    None,
    /// Where lint reports, and the node whose text the message quotes.
    Found(u32, u32),
    Unknown,
}

/// lint's `getSideEffect(node, depth, callDepth = 0)`. Every call it passes is a library call
/// without a side effect only if its name is not declared in the project; those calls are left
/// in `names`.
fn side_effect<'a>(f: &KtFile<'a>, n: u32, depth: u32, names: &mut Names<'a>) -> Se {
    if depth == MAX_RECURSION_DEPTH {
        return Se::None;
    }
    match f.tree.k(n) {
        K::Prefix | K::Postfix => {
            if matches!(f.op_kind(n), T::PlusPlus | T::MinusMinus) {
                Se::Found(n, n)
            } else {
                // No look inside the operand.
                Se::None
            }
        }
        K::Binary => match f.op_kind(n) {
            T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq => Se::Found(n, n),
            // An elvis is a UExpressionList, which the detector does not look into.
            T::Elvis => Se::None,
            _ => sequence(f, f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef), depth + 1, names),
        },
        K::StringTemplate => {
            let operands = f.tree.children(n).filter_map(|e| match f.tree.k(e) {
                K::LongTemplateEntry | K::ShortTemplateEntry => f.tree.first_child(e),
                _ => None,
            });
            sequence(f, operands, depth + 1, names)
        }
        K::DotQualified | K::SafeQualified => match qualified_parts(f, n) {
            Some((_, selector)) => side_effect(f, selector, depth + 1, names),
            None => Se::None,
        },
        K::Parenthesized => match f.tree.last_child(n) {
            Some(e) => side_effect(f, e, depth + 1, names),
            None => Se::None,
        },
        // The base expression, at the same level.
        K::Annotated => match f.tree.last_child(n) {
            Some(e) => side_effect(f, e, depth, names),
            None => Se::None,
        },
        K::Call => {
            let Some(name) = call_name(f, n) else { return Se::Unknown };
            if may_have_side_effects(name) {
                // Reported only if the function's package is not `kotlin…`: the receiver's type.
                return Se::Unknown;
            }
            names.push(name);
            Se::None
        }
        // A UCallExpression whose resolution greenlight cannot follow.
        K::ObjectLiteral => Se::Unknown,
        K::Return => match f.tree.children(n).find(|&c| f.tree.k(c) != K::LabelQualifier) {
            Some(e) => side_effect(f, e, depth + 1, names),
            None => Se::None,
        },
        K::If => {
            let parts = [K::Condition, K::Then, K::Else].into_iter().filter_map(|k| contained(f, f.tree.child(n, k)));
            sequence(f, parts, depth + 1, names)
        }
        K::Try => {
            let try_block = f.tree.child(n, K::Block);
            let finally_block = f.tree.child(n, K::Finally).and_then(|fin| f.tree.child(fin, K::Block));
            sequence(f, try_block.into_iter().chain(finally_block), depth + 1, names)
        }
        K::Block => match sequence(f, f.tree.children(n).take(MAX_STATEMENT_COUNT), depth + 1, names) {
            // Reported at the block, not inside it.
            Se::Found(_, text) => Se::Found(n, text),
            r => r,
        },
        K::For | K::While | K::DoWhile => match contained(f, f.tree.child(n, K::Body)) {
            Some(b) => side_effect(f, b, depth + 1, names),
            None => Se::None,
        },
        _ => Se::None,
    }
}

/// The first side effect among these, in order.
fn sequence<'a>(f: &KtFile<'a>, items: impl Iterator<Item = u32>, depth: u32, names: &mut Names<'a>) -> Se {
    for i in items {
        match side_effect(f, i, depth, names) {
            Se::None => {}
            r => return r,
        }
    }
    Se::None
}

/// lint's `mayHaveSideEffects(name)`.
fn may_have_side_effects(name: &[u8]) -> bool {
    match name {
        b"add" | b"remove" | b"put" | b"delete" | b"mkdir" | b"mkdirs" => true,
        _ => {
            name.len() > 3
                && name.starts_with(b"set")
                && std::str::from_utf8(&name[3..]).ok().and_then(|s| s.chars().next()).is_some_and(java::is_upper_case)
        }
    }
}
