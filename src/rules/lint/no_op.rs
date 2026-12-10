//! lint's `NoOpDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/NoOpDetector.kt`.
//! Issues:
//! - NoOp: NoOp Code (kotlin-semantic, opt-in)
//!
//! Reports statements whose computed value is unused and has no side effects:
//! - unused literals (numbers, booleans, chars, null, plain strings);
//! - unused simple name references (locals, parameters, plain properties);
//! - unused qualified reads of plain properties, Java fields, or pure Java getters;
//! - unused qualified calls to known pure methods (on `String`, `CharSequence`, `URI`, `URL`,
//!   boxed numbers / Kotlin primitives, `toString`/`hashCode`/`equals`/`clone`/`valueOf`/`getText`);
//! - unused calls to methods annotated with `@org.jetbrains.annotations.Contract(pure = true)`;
//! - unused non-overloaded binary expressions whose operands have no side effects.

use super::types::{Callee, LambdaResult, Typed};
use crate::classpath::{self as cp, AnnValue};
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::World;
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static NO_OP: RuleMeta = RuleMeta {
    id: "NoOp",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &["ResultOfMethodCallIgnored"],
};

pub static ISSUES: &[&RuleMeta] = &[&NO_OP];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CONTRACT_ANN: &[&str] = &["org.jetbrains.annotations.Contract"];

const MAX_CALL_DEPTH: u32 = 2;
const MAX_RECURSION_DEPTH: u32 = 10;
const MAX_STATEMENT_COUNT: usize = 20;

#[derive(Default)]
pub struct Check;

fn call_loc_node(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    at
}

/// The expression whose value `e`'s is, and its syntactic container.
fn holder(f: &KtFile, e: u32) -> Option<(u32, u32)> {
    let tree = f.tree;
    let mut prev = e;
    let mut curr = tree.parent_of(prev)?;
    loop {
        let through = match tree.k(curr) {
            K::DotQualified | K::SafeQualified => tree.last_child(curr) == Some(prev),
            K::Parenthesized | K::Annotated => true,
            _ => false,
        };
        if !through {
            return Some((prev, curr));
        }
        prev = curr;
        curr = tree.parent_of(curr)?;
    }
}

/// `CheckResultDetector.isExpressionValueUnused` for `e`.
fn value_unused(cx: &mut Typed, e: u32) -> Option<bool> {
    let f = cx.f;
    let tree = f.tree;
    let (prev, curr) = holder(f, e)?;
    match tree.k(curr) {
        K::Block => {
            let last = tree.last_child(curr) == Some(prev);
            let owner = tree.parent_of(curr)?;
            let kind = tree.k(owner);
            if kind == K::WhenEntry {
                return if last {
                    value_unused(cx, tree.parent_of(owner)?)
                } else {
                    Some(false)
                };
            }
            if !last {
                return Some(true);
            }
            match kind {
                K::FunctionLiteral => match cx.lambda_result(tree.parent_of(owner)?)? {
                    LambdaResult::Unit => Some(true),
                    LambdaResult::Value | LambdaResult::Suspend | LambdaResult::SamConstructor => {
                        Some(false)
                    }
                },
                K::Fun => {
                    let declared = tree
                        .parent_of(owner)
                        .is_some_and(|p| matches!(tree.k(p), K::ClassBody | K::File));
                    Some(declared || return_type(f, owner).is_none_or(|t| f.text(t) == b"Unit"))
                }
                K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor => Some(true),
                K::Then | K::Else | K::Body | K::Catch | K::Finally => {
                    value_unused(cx, tree.parent_of(owner)?)
                }
                K::Try => value_unused(cx, owner),
                _ => None,
            }
        }
        K::Then | K::Else => value_unused(cx, tree.parent_of(curr)?),
        K::WhenEntry => value_unused(cx, tree.parent_of(curr)?),
        _ => Some(false),
    }
}

/// Whether `call` never returns (e.g. `error(...)`, `TODO(...)`, `fail(...)`, or returns `Nothing`).
fn call_never_returns(cx: &mut Typed, expr: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let e = deparenthesize(f, expr);
    if tree.k(e) == K::Throw {
        return true;
    }
    let call = match tree.k(e) {
        K::Call => e,
        K::DotQualified | K::SafeQualified => match tree.last_child(e) {
            Some(sel) if tree.k(sel) == K::Call => sel,
            _ => return false,
        },
        _ => return false,
    };
    if let Some(name) = tree
        .first_child(call)
        .filter(|&c| tree.k(c) == K::NameRef)
        .map(|c| f.text_str(c).trim_matches('`'))
    {
        if matches!(name, "fail" | "error" | "TODO") {
            return true;
        }
    }
    ty::fq_of(&cx.sem.call_type(call)) == Some("kotlin.Nothing")
}

/// Approximate `NoOpDetector.expectsSideEffect` + `CheckResultDetector.expectsSideEffect`.
fn expects_side_effect(cx: &mut Typed, expr: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;

    // Enclosing function checks: `@Composable`, `@org.junit.Test(expected = ...)`.
    let mut cur = tree.parent_of(expr);
    while let Some(p) = cur {
        if tree.k(p) == K::Fun {
            if f.has_annotation(p, &[b"Composable"]) {
                return true;
            }
            for ann in f.annotations(p) {
                let text = f.text_str(ann);
                if text.contains("Test") && text.contains("expected") {
                    return true;
                }
            }
            break;
        }
        cur = tree.parent_of(p);
    }

    // Find enclosing statement inside a block.
    let Some((stmt, block)) = holder(f, expr) else { return false };
    if tree.k(block) == K::Block {
        let siblings: Vec<u32> = tree.children(block).collect();
        if let Some(pos) = siblings.iter().position(|&s| s == stmt) {
            let next = siblings.get(pos + 1).copied();
            if let Some(nxt) = next {
                if call_never_returns(cx, nxt) {
                    return true;
                }
            }
            let next_is_exit = match next {
                None => true,
                Some(n) => matches!(tree.k(n), K::Continue | K::Break | K::Return),
            };
            if next_is_exit && tree.parent_of(block).is_some_and(|p| tree.k(p) == K::Try) {
                return true;
            }

            // Last statement in a lambda passed to `assertFails` / `assertFailsWith`.
            if next.is_none() {
                if let Some(fl) = tree.parent_of(block).filter(|&p| tree.k(p) == K::FunctionLiteral) {
                    if let Some(lam) = tree.parent_of(fl).filter(|&p| tree.k(p) == K::Lambda) {
                        let arg_parent = tree.parent_of(lam);
                        let call_node = match arg_parent {
                            Some(p) if tree.k(p) == K::LambdaArgument => tree.parent_of(p),
                            Some(p) if tree.k(p) == K::ValueArgument => {
                                tree.parent_of(p).and_then(|vl| tree.parent_of(vl))
                            }
                            _ => None,
                        };
                        if let Some(call) = call_node.filter(|&c| tree.k(c) == K::Call) {
                            if let Some(name) = tree
                                .first_child(call)
                                .filter(|&c| tree.k(c) == K::NameRef)
                                .map(|c| f.text_str(c).trim_matches('`'))
                            {
                                if matches!(name, "assertFails" | "assertFailsWith" | "assertThrows") {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }

            // Preceded by `ExpectedException` call.
            if pos > 0 {
                let prev = siblings[pos - 1];
                let prev_call = match tree.k(prev) {
                    K::Call => Some(prev),
                    K::DotQualified | K::SafeQualified => {
                        tree.last_child(prev).filter(|&s| tree.k(s) == K::Call)
                    }
                    _ => None,
                };
                if let Some(pc) = prev_call {
                    if let Ok(cands) = cx.callees(pc) {
                        if cands
                            .iter()
                            .any(|c| &*c.sig.owner == "org.junit.rules.ExpectedException")
                        {
                            return true;
                        }
                    }
                }
            }
        }
    }

    // Receiver is a `org.mockito.*` call (`verify(mock).foo()`).
    if matches!(tree.k(expr), K::DotQualified | K::SafeQualified) {
        if let Some(recv) = tree.first_child(expr) {
            let recv_call = match tree.k(recv) {
                K::Call => Some(recv),
                K::DotQualified | K::SafeQualified => {
                    tree.last_child(recv).filter(|&s| tree.k(s) == K::Call)
                }
                _ => None,
            };
            if let Some(rc) = recv_call {
                if let Ok(cands) = cx.callees(rc) {
                    if cands
                        .iter()
                        .any(|c| c.sig.owner.starts_with("org.mockito."))
                    {
                        return true;
                    }
                }
            }
        }
    }

    false
}

fn in_try_with_catch(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        if tree.k(p) == K::Try {
            if tree.children(p).any(|c| tree.k(c) == K::Catch) {
                return true;
            }
        }
        cur = tree.parent_of(p);
    }
    false
}

fn is_kotlin_primitive_fq(fq: &str) -> bool {
    matches!(
        fq,
        "kotlin.Boolean"
            | "kotlin.Byte"
            | "kotlin.Short"
            | "kotlin.Int"
            | "kotlin.Long"
            | "kotlin.Float"
            | "kotlin.Double"
            | "kotlin.Char"
    )
}

fn is_array_ty(t: &Ty) -> bool {
    matches!(
        ty::fq_of(t),
        Some(
            "kotlin.Array"
                | "kotlin.ByteArray"
                | "kotlin.CharArray"
                | "kotlin.ShortArray"
                | "kotlin.IntArray"
                | "kotlin.LongArray"
                | "kotlin.FloatArray"
                | "kotlin.DoubleArray"
                | "kotlin.BooleanArray"
        )
    )
}

fn is_getter_name(name: &str) -> bool {
    if let Some(rest) = name.strip_prefix("is") {
        if rest.chars().next().is_some_and(char::is_uppercase) {
            return true;
        }
    }
    if let Some(rest) = name.strip_prefix("get") {
        if rest.chars().next().is_some_and(char::is_uppercase) {
            if let Some(after_and) = name.strip_prefix("getAnd") {
                if after_and.chars().next().is_some_and(char::is_uppercase) {
                    return false;
                }
            }
            return true;
        }
    }
    false
}

/// Whether a Kotlin property AST node in `f` has a custom getter or delegate.
fn kt_property_has_side_effect_in(f: &KtFile, prop: u32) -> bool {
    let tree = f.tree;
    if tree.k(prop) != K::Property {
        return false;
    }
    for c in tree.children(prop) {
        match tree.k(c) {
            K::PropertyDelegate => return true,
            K::PropertyAccessor => {
                if crate::sem::stub::is_getter(f, c) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Check whether a project property `id` has a custom getter or delegate.
fn decl_property_has_side_effect(world: &World, current_f: &KtFile, current_file_id: u32, id: crate::sem::stub::DeclId) -> bool {
    let fs = &world.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    if fs.file == current_file_id {
        if decl.node < current_f.tree.len() {
            return kt_property_has_side_effect_in(current_f, decl.node);
        }
        return false;
    }
    // Property in another project file: parse only if needed (rare).
    let mut ws = crate::kotlin::KtWorkspace::default();
    ws.parse(&fs.src);
    let other_f = KtFile::new("", &fs.src, &ws.lexed, &ws.tree);
    if decl.node < other_f.tree.len() {
        kt_property_has_side_effect_in(&other_f, decl.node)
    } else {
        false
    }
}

/// `NoOpDetector.isPureMethod` (with default `pure-getters = false`).
fn is_pure_method(cx: &mut Typed, expr: u32, callee: &Callee) -> bool {
    let sig = &callee.sig;
    let name = &*sig.name;
    let owner = &*sig.owner;
    let nparams = sig.params.len();

    match name {
        "equals" | "valueOf" => return nparams == 1,
        "toString" => {
            // In Kotlin UAST, primitive `Int.toString()` resolves via Analysis API without a
            // `PsiMethod`, so `method?.parameterList?.parametersCount == 0` is false.
            if is_kotlin_primitive_fq(owner) {
                return false;
            }
            return nparams == 0;
        }
        "hashCode" | "clone" | "getText" => return nparams == 0,
        "getClass" | "getInstance" | "getPreferredSize" | "getAvailableFontFamilyNames"
        | "getResourceResolver" => return false,
        "getComponent" if owner == "com.intellij.execution.ui.RunnerLayoutUi" => return false,
        "isActive" if owner == "android.view.inputmethod.InputMethodManager" => return false,
        "getDecorView" if owner == "android.view.Window" => return false,
        "getValue"
            if matches!(
                owner,
                "androidx.compose.runtime.State" | "androidx.compose.runtime.MutableState"
            ) =>
        {
            return false
        }
        "getCount" if owner == "android.database.Cursor" => return false,
        _ => {}
    }

    if name.starts_with("parse") && in_try_with_catch(cx.f, expr) {
        return false;
    }

    match owner {
        "java.lang.String" | "kotlin.String" | "java.lang.CharSequence" | "kotlin.CharSequence" => {
            if matches!(name, "getChars" | "getBytes") {
                if sig.params.iter().any(|p| is_array_ty(&p.ty)) {
                    return false;
                }
                // `java.lang.String.getBytes(String charsetName)` declares `throws UnsupportedEncodingException`.
                if name == "getBytes"
                    && sig.params.len() == 1
                    && matches!(
                        ty::fq_of(&sig.params[0].ty),
                        Some("java.lang.String" | "kotlin.String")
                    )
                {
                    return false;
                }
            }
            // In Kotlin stdlib, `String.substring(...)` is an `@InlineOnly` extension in
            // `kotlin.text.StringsKt__StringsJVMKt`, which lint's `isPureMethod` does not list.
            if name == "substring" && matches!(owner, "kotlin.String" | "java.lang.String") {
                return false;
            }
            true
        }
        // Top-level Kotlin text extensions in `kotlin.text` (`StringsKt__StringsKt` / `StringsKt`).
        "kotlin.text" if !sig.member => {
            // Only extensions on String/CharSequence from StringsKt__StringsKt, excluding
            // StringsKt__StringsJVMKt `@InlineOnly` wrappers like `substring` / `toByteArray`
            // and mutating/throwing helpers.
            let recv_is_string = sig.recv.as_ref().is_some_and(|r| {
                matches!(
                    ty::fq_of(r),
                    Some("kotlin.String" | "java.lang.String" | "kotlin.CharSequence" | "java.lang.CharSequence")
                )
            });
            if !recv_is_string {
                return false;
            }
            matches!(
                name,
                "trim"
                    | "trimStart"
                    | "trimEnd"
                    | "trimMargin"
                    | "trimIndent"
                    | "padStart"
                    | "padEnd"
                    | "removePrefix"
                    | "removeSuffix"
                    | "removeSurrounding"
                    | "substringBefore"
                    | "substringAfter"
                    | "substringBeforeLast"
                    | "substringAfterLast"
                    | "replaceBefore"
                    | "replaceAfter"
                    | "replaceBeforeLast"
                    | "replaceAfterLast"
                    | "contains"
                    | "startsWith"
                    | "endsWith"
                    | "indexOf"
                    | "lastIndexOf"
                    | "indexOfAny"
                    | "lastIndexOfAny"
                    | "isBlank"
                    | "isNotBlank"
                    | "isEmpty"
                    | "isNotEmpty"
                    | "lines"
                    | "split"
                    | "reversed"
                    | "take"
                    | "drop"
                    | "takeLast"
                    | "dropLast"
                    | "first"
                    | "last"
                    | "firstOrNull"
                    | "lastOrNull"
                    | "single"
                    | "singleOrNull"
                    | "count"
                    | "any"
                    | "all"
                    | "none"
                    | "chunked"
                    | "windowed"
                    | "commonPrefixWith"
                    | "commonSuffixWith"
                    | "toInt"
                    | "toIntOrNull"
                    | "toLong"
                    | "toLongOrNull"
                    | "toDouble"
                    | "toDoubleOrNull"
                    | "toFloat"
                    | "toFloatOrNull"
                    | "toBoolean"
                    | "toBooleanStrict"
                    | "toBooleanStrictOrNull"
            )
        }
        "java.lang.Boolean"
        | "java.lang.Long"
        | "java.lang.Integer"
        | "java.lang.Short"
        | "java.lang.Byte"
        | "java.lang.Float"
        | "java.lang.Double"
        | "java.lang.Number" => true,
        "java.lang.Character" => {
            !(name == "toChars" && sig.params.iter().any(|p| is_array_ty(&p.ty)))
        }
        "java.net.URI" => true,
        "java.net.URL" => name != "getContent" && !name.starts_with("set") && !name.starts_with("open"),
        "android.database.sqlite.SQLiteOpenHelper"
        | "androidx.sqlite.db.SupportSQLiteOpenHelper" => false,
        other if is_kotlin_primitive_fq(other) => true,
        _ => false,
    }
}

/// Whether `callee` is directly annotated with `*CheckResult` or `*CheckReturnValue`.
fn is_annotated_check_result(cx: &mut Typed, callee: &Callee) -> bool {
    let Some(anns) = cx.own_method_anns(&callee.sig) else { return false };
    anns.iter()
        .any(|a| a.fq.ends_with("CheckResult") || a.fq.ends_with("CheckReturnValue"))
}

fn is_local_ref(cx: &mut Typed, expr: u32) -> bool {
    let e = deparenthesize(cx.f, expr);
    if cx.f.tree.k(e) != K::NameRef {
        return false;
    }
    matches!(
        cx.sem.resolve_value(e, cx.f.text(e)),
        Val::Local(Local::Var(_) | Local::CtorParam(_))
    )
}

/// `NoOpDetector.Issues.hasSideEffect(expr, depth, callDepth)`.
fn expr_has_side_effect(cx: &mut Typed, expr: u32, depth: u32, call_depth: u32) -> bool {
    if depth >= MAX_RECURSION_DEPTH {
        return true;
    }
    let f = cx.f;
    let tree = f.tree;
    match tree.k(expr) {
        K::Prefix | K::Postfix => {
            let op = f.op_kind(expr);
            let operand = tree
                .children(expr)
                .find(|&c| tree.k(c) != K::OperationRef);
            if matches!(op, T::PlusPlus | T::MinusMinus) {
                if call_depth > 0 && operand.is_some_and(|o| is_local_ref(cx, o)) {
                    return false;
                }
                return true;
            }
            operand.is_some_and(|o| expr_has_side_effect(cx, o, depth + 1, call_depth))
        }
        K::Binary => {
            if crate::sem::solve::is_assignment(f.op_kind(expr)) {
                let lhs = tree.first_child(expr);
                if call_depth == 0 || !lhs.is_some_and(|l| is_local_ref(cx, l)) {
                    return true;
                }
            }
            let lhs = tree.first_child(expr);
            let rhs = tree.last_child(expr);
            lhs.is_some_and(|l| expr_has_side_effect(cx, l, depth + 1, call_depth))
                || rhs.is_some_and(|r| expr_has_side_effect(cx, r, depth + 1, call_depth))
        }
        K::DotQualified | K::SafeQualified => tree
            .last_child(expr)
            .is_some_and(|sel| expr_has_side_effect(cx, sel, depth + 1, call_depth)),
        K::Parenthesized => tree
            .first_child(expr)
            .is_some_and(|inner| expr_has_side_effect(cx, inner, depth + 1, call_depth)),
        K::Call => {
            if call_depth >= MAX_CALL_DEPTH {
                return true;
            }
            let Ok(cands) = cx.callees(expr) else { return true };
            if cands.len() != 1 {
                return true;
            }
            let sig = &cands[0].sig;
            match sig.decl {
                None => {
                    // Compiled library method: lint treats getters and `toString` as side-effect-free.
                    !(is_getter_name(&sig.name) || &*sig.name == "toString")
                }
                Some(_) => {
                    // Project function: inspect its body if it is in the current file.
                    let Some(fun_node) = cx.sem.node_of_sig(sig) else { return true };
                    let Some(body) = tree
                        .children(fun_node)
                        .find(|&c| tree.k(c) == K::Block || is_expression(tree.k(c)))
                    else {
                        return true;
                    };
                    expr_has_side_effect(cx, body, depth + 1, call_depth + 1)
                }
            }
        }
        K::Return => {
            if call_depth == 0 {
                return true;
            }
            tree.children(expr)
                .find(|&c| is_expression(tree.k(c)) || tree.k(c) == K::Block)
                .is_some_and(|e| expr_has_side_effect(cx, e, depth + 1, call_depth))
        }
        K::If => tree
            .children(expr)
            .any(|c| match tree.k(c) {
                K::Condition | K::Then | K::Else => tree
                    .first_child(c)
                    .is_some_and(|inner| expr_has_side_effect(cx, inner, depth + 1, call_depth)),
                _ => false,
            }),
        K::Try => tree.children(expr).any(|c| match tree.k(c) {
            K::Block => expr_has_side_effect(cx, c, depth + 1, call_depth),
            K::Finally => tree
                .first_child(c)
                .is_some_and(|inner| expr_has_side_effect(cx, inner, depth + 1, call_depth)),
            _ => false,
        }),
        K::Block => {
            let stmts: Vec<u32> = tree.children(expr).collect();
            if stmts.len() >= MAX_STATEMENT_COUNT {
                return true;
            }
            stmts
                .into_iter()
                .any(|s| expr_has_side_effect(cx, s, depth + 1, call_depth))
        }
        K::For | K::While | K::DoWhile => tree
            .child(expr, K::Body)
            .and_then(|b| tree.first_child(b))
            .is_some_and(|inner| expr_has_side_effect(cx, inner, depth + 1, call_depth)),
        K::This | K::Super | K::Throw => true,
        _ => false,
    }
}

/// Whether `bin` is a built-in / JVM primitive binary operation (matching
/// `resolveOperatorUnlessJvmPrimitiveType(bin) == null`).
fn is_builtin_binary_op(cx: &mut Typed, bin: u32) -> bool {
    let f = cx.f;
    let op = f.op_kind(bin);
    if crate::sem::solve::is_assignment(op) {
        return false;
    }
    match op {
        T::AndAnd | T::OrOr | T::EqEqEq | T::ExclEqEq => true,
        T::EqEq | T::ExclEq => {
            // Equality on primitives or nullable primitives (avoid custom `equals` if unknown).
            let (Some(l), Some(r)) = (f.tree.first_child(bin), f.tree.last_child(bin)) else {
                return false;
            };
            let lt = cx.sem.type_of(l);
            let rt = cx.sem.type_of(r);
            let l_ok = ty::fq_of(&lt).is_some_and(is_kotlin_primitive_fq) || f.tree.k(l) == K::Null;
            let r_ok = ty::fq_of(&rt).is_some_and(is_kotlin_primitive_fq) || f.tree.k(r) == K::Null;
            l_ok && r_ok
        }
        T::Plus | T::Minus | T::Mul | T::Div | T::Perc | T::Lt | T::LtEq | T::Gt | T::GtEq => {
            let (Some(l), Some(r)) = (f.tree.first_child(bin), f.tree.last_child(bin)) else {
                return false;
            };
            let lt = cx.sem.type_of(l);
            let rt = cx.sem.type_of(r);
            ty::fq_of(&lt).is_some_and(is_kotlin_primitive_fq)
                && ty::fq_of(&rt).is_some_and(is_kotlin_primitive_fq)
        }
        _ => false,
    }
}

fn check_contract_pure_call(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if !holder(f, call).is_some_and(|(_, in_what)| {
        matches!(tree.k(in_what), K::Block | K::Then | K::Else | K::WhenEntry)
    }) {
        return;
    }
    let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
        return;
    };
    let written = f.text_str(callee_node).trim_matches('`');
    if !cx.may_be_annotated(written, CONTRACT_ANN) {
        return;
    }
    if value_unused(cx, call) != Some(true) {
        return;
    }
    let Some(Some(name)) = cx.for_all_callees(call, |cx, callee| {
        if callee.sig.kind != SigKind::Fun {
            return Some(None);
        }
        let ctx = cx.context(callee)?;
        let infos = cx.relevant(&ctx, CONTRACT_ANN)?;
        let pure = infos.iter().any(|info| {
            info.fq() == "org.jetbrains.annotations.Contract"
                && matches!(info.ann.value("pure"), Some(AnnValue::Bool(true)))
        });
        Some(pure.then(|| callee.sig.name.to_string()))
    }) else {
        return;
    };
    let loc = call_loc_node(f, call);
    out.report(
        &NO_OP,
        call,
        f.span(loc).0,
        format!("This call result is unused: {name}"),
    );
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[CONTRACT_ANN]
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[
            K::IntConst,
            K::FloatConst,
            K::BoolConst,
            K::CharConst,
            K::Null,
            K::StringTemplate,
            K::NameRef,
            K::DotQualified,
            K::SafeQualified,
            K::Call,
            K::Binary,
        ]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        let tree = f.tree;

        match tree.k(node) {
            K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null => {
                if value_unused(cx, node) == Some(true) && !expects_side_effect(cx, node) {
                    out.report(
                        &NO_OP,
                        node,
                        f.span(node).0,
                        format!("This reference is unused: {}", f.text_str(node)),
                    );
                }
            }
            K::StringTemplate => {
                // Single literal entry without interpolations (UAST `UPolyadicExpression` with
                // single `ULiteralExpression` operand whose `sourcePsi` is the inner text).
                let mut children = tree.children(node);
                let Some(first) = children.next() else { return };
                if tree.k(first) != K::LiteralStringEntry || children.next().is_some() {
                    return;
                }
                if value_unused(cx, node) == Some(true) && !expects_side_effect(cx, node) {
                    out.report(
                        &NO_OP,
                        node,
                        f.span(first).0,
                        format!("This reference is unused: {}", f.text_str(first)),
                    );
                }
            }
            K::NameRef => {
                // Only direct (or parenthesized) statements of a block.
                let mut p = tree.parent_of(node);
                while let Some(cur) = p {
                    if tree.k(cur) == K::Parenthesized {
                        p = tree.parent_of(cur);
                    } else {
                        break;
                    }
                }
                if !p.is_some_and(|x| tree.k(x) == K::Block) {
                    return;
                }
                if value_unused(cx, node) != Some(true) || expects_side_effect(cx, node) {
                    return;
                }
                let name = f.text_str(node).trim_matches('`');
                if name == "Unit" {
                    return;
                }
                let val = cx.sem.resolve_value(node, f.text(node));
                let reportable = match val {
                    Val::Local(_) => true,
                    Val::NodeMember(n) => {
                        tree.k(n) == K::Property && !kt_property_has_side_effect_in(f, n)
                    }
                    Val::Member(m) => {
                        if m.sig.kind != SigKind::Prop {
                            false
                        } else if let Some(id) = m.sig.decl {
                            !decl_property_has_side_effect(cx.sem.w, f, cx.sem.fs.file, id)
                        } else {
                            // Library member property / Java field.
                            cx.sem
                                .w
                                .cp
                                .class(&m.sig.owner)
                                .is_some_and(|cls| {
                                    cls.members.iter().any(|cm| {
                                        cm.kind == cp::CallableKind::JavaField && &*cm.name == name
                                    })
                                })
                        }
                    }
                    Val::Top(sigs) => {
                        if sigs.len() == 1 && sigs[0].kind == SigKind::Prop {
                            sigs[0].decl.is_some_and(|id| {
                                !decl_property_has_side_effect(cx.sem.w, f, cx.sem.fs.file, id)
                            })
                        } else {
                            false
                        }
                    }
                    // `object` references, classifiers, enum entries, packages, and unknown are skipped.
                    Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) | Val::Unknown(_) => {
                        false
                    }
                };
                if reportable {
                    out.report(
                        &NO_OP,
                        node,
                        f.span(node).0,
                        format!("This reference is unused: {name}"),
                    );
                }
            }
            K::DotQualified | K::SafeQualified => {
                // Only check top-level unused qualified expressions (not intermediate receivers).
                if value_unused(cx, node) != Some(true) {
                    return;
                }
                let (Some(recv), Some(sel)) = (tree.first_child(node), tree.last_child(node)) else {
                    return;
                };
                if recv == sel {
                    return;
                }
                match tree.k(sel) {
                    K::Call => {
                        let recv_stripped = deparenthesize(f, recv);
                        if matches!(tree.k(recv_stripped), K::This | K::Super) {
                            return;
                        }
                        if expects_side_effect(cx, node) {
                            return;
                        }
                        let Some(written) = tree
                            .first_child(sel)
                            .filter(|&c| tree.k(c) == K::NameRef)
                            .map(|c| f.text_str(c).trim_matches('`').to_string())
                        else {
                            return;
                        };
                        let Ok(mut callees) = cx.callees(sel) else { return };
                        if callees.iter().any(|c| c.sig.member) {
                            callees.retain(|c| c.sig.member);
                        }
                        let should_report = !callees.is_empty()
                            && callees.iter().all(|callee| {
                                callee.sig.kind == SigKind::Fun
                                    && is_pure_method(cx, node, callee)
                                    && !is_annotated_check_result(cx, callee)
                            });
                        if should_report {
                            out.report(
                                &NO_OP,
                                node,
                                f.span(node).0,
                                format!("This call result is unused: {written}"),
                            );
                        }
                    }
                    K::NameRef => {
                        if expects_side_effect(cx, node) {
                            return;
                        }
                        let sel_name = f.text_str(sel).trim_matches('`');
                        // 1. Java synthetic getter (`uri.host` -> `URI.getHost()`).
                        if let Some(callee) = cx.getter(sel) {
                            if is_pure_method(cx, node, &callee)
                                && !is_annotated_check_result(cx, &callee)
                            {
                                out.report(
                                    &NO_OP,
                                    sel,
                                    f.span(sel).0,
                                    format!("This reference is unused: {sel_name}"),
                                );
                            }
                            return;
                        }
                        // 2. Member property / Java field on receiver's type.
                        let recv_ty = cx.sem.type_of(recv);
                        let Some(recv_fq) = ty::fq_of(&recv_ty) else { return };
                        let (members, _) = cx.sem.members(&recv_ty, sel_name);
                        let props: Vec<_> = members
                            .into_iter()
                            .filter(|m| m.sig.kind == SigKind::Prop)
                            .collect();
                        if props.is_empty() {
                            return;
                        }
                        let reportable = props.iter().all(|prop| match prop.sig.decl {
                            Some(id) => !decl_property_has_side_effect(cx.sem.w, f, cx.sem.fs.file, id),
                            None => {
                                // Java field or pure built-in property (e.g. `String.length`).
                                let is_java_field = cx.sem.class(&prop.sig.owner).is_some_and(|c| {
                                    matches!(c, Cls::Lib(l) if l.members.iter().any(|m| {
                                        m.kind == cp::CallableKind::JavaField && &*m.name == sel_name
                                    }))
                                });
                                is_java_field
                                    || matches!(
                                        recv_fq,
                                        "kotlin.String"
                                            | "java.lang.String"
                                            | "kotlin.CharSequence"
                                            | "java.lang.CharSequence"
                                    )
                            }
                        });
                        if reportable {
                            out.report(
                                &NO_OP,
                                sel,
                                f.span(sel).0,
                                format!("This reference is unused: {sel_name}"),
                            );
                        }
                    }
                    _ => {}
                }
            }
            K::Call => {
                check_contract_pure_call(cx, node, out);
            }
            K::Binary => {
                if !is_builtin_binary_op(cx, node) {
                    return;
                }
                if value_unused(cx, node) != Some(true) || expects_side_effect(cx, node) {
                    return;
                }
                let (Some(lhs), Some(rhs)) = (tree.first_child(node), tree.last_child(node)) else {
                    return;
                };
                if !expr_has_side_effect(cx, lhs, 0, 0) && !expr_has_side_effect(cx, rhs, 0, 0) {
                    out.report(
                        &NO_OP,
                        node,
                        f.span(node).0,
                        format!("This reference is unused: {}", f.text_str(node)),
                    );
                }
            }
            _ => {}
        }
    }
}
