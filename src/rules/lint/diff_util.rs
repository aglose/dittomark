//! lint's `DiffUtilDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DiffUtilDetector.kt`.
//! Issues:
//! - DiffUtilEquals: Suspicious DiffUtil Equality (kotlin-semantic)

use super::types::Typed;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::{Null, Ty};
use crate::sem::{Cls, SigKind};

pub const IMPLEMENTED: bool = true;

pub static DIFF_UTIL_EQUALS: RuleMeta = RuleMeta {
    id: "DiffUtilEquals",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DIFF_UTIL_EQUALS];

pub static UNPORTED: &[(&str, &str)] = &[];

const SUPERCLASSES: &[&str] = &[
    "androidx.recyclerview.widget.DiffUtil.ItemCallback",
    "android.support.v7.util.DiffUtil.ItemCallback",
    "androidx.leanback.widget.DiffCallback",
    "android.support.v17.leanback.widget.DiffCallback",
];

#[derive(Default)]
pub struct Check;

fn strip_parens(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Parenthesized {
        if let Some(inner) = f.tree.first_child(n) {
            n = inner;
        } else {
            break;
        }
    }
    n
}

fn is_kotlin_primitive_fq(fq: &str) -> bool {
    matches!(
        fq,
        "kotlin.Boolean"
            | "kotlin.Byte"
            | "kotlin.Short"
            | "kotlin.Int"
            | "kotlin.Long"
            | "kotlin.Char"
            | "kotlin.Float"
            | "kotlin.Double"
            | "kotlin.Unit"
            | "kotlin.Nothing"
    )
}

fn is_array_fq(fq: &str) -> bool {
    matches!(
        fq,
        "kotlin.Array"
            | "kotlin.BooleanArray"
            | "kotlin.ByteArray"
            | "kotlin.ShortArray"
            | "kotlin.IntArray"
            | "kotlin.LongArray"
            | "kotlin.CharArray"
            | "kotlin.FloatArray"
            | "kotlin.DoubleArray"
    )
}

/// Whether `t` maps to a `PsiClassType` in JVM/UAST (non-primitive, non-null, non-array).
fn is_psi_class_type(t: &Ty) -> bool {
    match t {
        Ty::Class { fq, null, .. } => {
            if is_array_fq(fq) || fq.as_ref() == "kotlin.Nothing" {
                return false;
            }
            if is_kotlin_primitive_fq(fq) && *null != Null::Nullable {
                return false;
            }
            true
        }
        Ty::Param { .. } => true,
        _ => false,
    }
}

/// Kotlin -> JVM boxed FQN mapping for `PsiClassType.canonicalText` / `className`.
fn jvm_fq<'a>(fq: &'a str) -> &'a str {
    match fq {
        "kotlin.Any" => "java.lang.Object",
        "kotlin.String" => "java.lang.String",
        "kotlin.CharSequence" => "java.lang.CharSequence",
        "kotlin.Number" => "java.lang.Number",
        "kotlin.Comparable" => "java.lang.Comparable",
        "kotlin.Throwable" => "java.lang.Throwable",
        "kotlin.Enum" => "java.lang.Enum",
        "kotlin.Boolean" => "java.lang.Boolean",
        "kotlin.Byte" => "java.lang.Byte",
        "kotlin.Short" => "java.lang.Short",
        "kotlin.Int" => "java.lang.Integer",
        "kotlin.Long" => "java.lang.Long",
        "kotlin.Char" => "java.lang.Character",
        "kotlin.Float" => "java.lang.Float",
        "kotlin.Double" => "java.lang.Double",
        "kotlin.collections.List" | "kotlin.collections.MutableList" => "java.util.List",
        "kotlin.collections.Set" | "kotlin.collections.MutableSet" => "java.util.Set",
        "kotlin.collections.Map" | "kotlin.collections.MutableMap" => "java.util.Map",
        "kotlin.collections.Collection" | "kotlin.collections.MutableCollection" => "java.util.Collection",
        "kotlin.collections.Iterable" | "kotlin.collections.MutableIterable" => "java.lang.Iterable",
        _ => fq,
    }
}

fn psi_simple_name(t: &Ty) -> Option<String> {
    match t {
        Ty::Class { fq, .. } => {
            let j = jvm_fq(fq);
            Some(j.rsplit('.').next().unwrap_or(j).to_string())
        }
        Ty::Param { name, .. } => Some(name.to_string()),
        _ => None,
    }
}

fn psi_canonical_text(t: &Ty) -> Option<String> {
    match t {
        Ty::Class { fq, args, .. } => {
            let j = jvm_fq(fq);
            if args.is_empty() {
                Some(j.to_string())
            } else {
                let mut out = String::from(j);
                out.push('<');
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    match a.variance {
                        crate::classpath::Variance::Star => out.push('?'),
                        _ => out.push_str(&psi_canonical_text(&a.ty)?),
                    }
                }
                out.push('>');
                Some(out)
            }
        }
        Ty::Param { name, .. } => Some(name.to_string()),
        _ => None,
    }
}

fn is_object_param_ty(t: &Ty) -> bool {
    matches!(t, Ty::Class { fq, .. } if fq.as_ref() == "kotlin.Any" || fq.as_ref() == "java.lang.Object")
}

/// Does class `fq` itself (not `java.lang.Object`) declare `equals(Object)`?
fn class_declares_equals(cx: &mut Typed, fq: &str) -> bool {
    let fq = jvm_fq(fq);
    if fq == "java.lang.Object" || fq == "kotlin.Any" {
        return false;
    }
    if matches!(
        fq,
        "java.lang.String"
            | "java.lang.Boolean"
            | "java.lang.Byte"
            | "java.lang.Short"
            | "java.lang.Integer"
            | "java.lang.Long"
            | "java.lang.Character"
            | "java.lang.Float"
            | "java.lang.Double"
            | "java.lang.Enum"
            | "java.util.List"
            | "java.util.Set"
            | "java.util.Map"
            | "java.util.Collection"
            | "java.util.AbstractList"
            | "java.util.AbstractSet"
            | "java.util.AbstractMap"
    ) {
        return true;
    }
    let Some(cls) = cx.sem.class(fq) else {
        return false;
    };
    match cls {
        Cls::Proj(id) => {
            let fsd = &cx.sem.w.files[id.0 as usize];
            let d = &fsd.decls[id.1 as usize];
            if d.flags & flag::DATA != 0 || d.kind == DeclKind::EnumClass {
                return true;
            }
            let children: Vec<_> = d.children.clone();
            for c_idx in children {
                let cd = &cx.sem.w.files[id.0 as usize].decls[c_idx as usize];
                if cd.kind == DeclKind::Fun && cd.name.as_ref() == "equals" && cd.params.len() == 1 {
                    let sig = cx.sem.proj_sig((id.0, c_idx));
                    if sig.params.len() == 1 && is_object_param_ty(&sig.params[0].ty) {
                        return true;
                    }
                }
            }
            false
        }
        Cls::Lib(lib) => {
            if lib.kind == crate::classpath::ClassKind::EnumClass {
                return true;
            }
            lib.members.iter().any(|m| {
                m.kind == crate::classpath::CallableKind::Fun
                    && m.name.as_ref() == "equals"
                    && m.params.len() == 1
                    && is_object_param_ty(&m.params[0].ty)
            })
        }
    }
}

/// Whether `fq` is a Kotlin `sealed` or `data` class/interface (`DiffUtilDetector.isSealedOrData`).
fn is_sealed_or_data(cx: &mut Typed, fq: &str) -> bool {
    let Some(cls) = cx.sem.class(fq) else {
        return false;
    };
    match cls {
        Cls::Proj(id) => {
            let d = cx.sem.w.decl(id);
            (d.flags & (flag::DATA | flag::SEALED)) != 0
        }
        Cls::Lib(_) => false,
    }
}

/// Whether a `data` / `enum` Kotlin class generates `equals`/`hashCode`/`toString` on itself.
fn has_generated_object_method(cx: &mut Typed, fq: &str, method: &str) -> bool {
    if !matches!(method, "equals" | "hashCode" | "toString") {
        return false;
    }
    let Some(cls) = cx.sem.class(fq) else {
        return false;
    };
    match cls {
        Cls::Proj(id) => {
            let d = cx.sem.w.decl(id);
            (d.flags & flag::DATA) != 0 || d.kind == DeclKind::EnumClass
        }
        Cls::Lib(lib) => lib.kind == crate::classpath::ClassKind::EnumClass,
    }
}

/// Three-valued `DiffUtilDetector.defaultEquals(context, psiClassType)`:
/// `Some(true)` = definitely inherits `java.lang.Object.equals` (and is not sealed/data);
/// `Some(false)` = definitely implements `equals` or is sealed/data;
/// `None` = unknown (stay silent).
fn default_equals_of_ty(cx: &mut Typed, t: &Ty) -> Option<bool> {
    let Ty::Class { fq, .. } = t else {
        return None;
    };
    let fq = fq.as_ref();
    let jfq = jvm_fq(fq);
    if jfq == "java.lang.Object" {
        return Some(true);
    }
    if is_sealed_or_data(cx, fq) {
        return Some(false);
    }
    if class_declares_equals(cx, fq) {
        return Some(false);
    }
    // Verify the class actually exists in project or classpath before claiming it lacks equals.
    cx.sem.class(fq).or_else(|| cx.sem.class(jfq))?;
    let lin = cx.sem.lin(fq);
    for item in &lin.items {
        if let Ty::Class { fq: sup_fq, .. } = item {
            if sup_fq.as_ref() != fq && class_declares_equals(cx, sup_fq) {
                return Some(false);
            }
        }
    }
    if lin.complete {
        Some(true)
    } else {
        None
    }
}

/// Simple identifier name of an expression if it's a variable/parameter reference.
fn simple_var_name<'a>(f: &'a KtFile<'a>, e: u32) -> Option<&'a str> {
    let e = strip_parens(f, e);
    if f.tree.k(e) == K::NameRef {
        Some(f.text_str(e).trim_matches('`'))
    } else {
        None
    }
}

fn is_cast_with_equals(cx: &mut Typed, cond: u32, target_var: Option<&str>) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let cond = strip_parens(f, cond);
    match tree.k(cond) {
        K::IsExpr | K::BinaryWithType => {
            if let Some(op_node) = tree.child(cond, K::OperationRef) {
                if f.text(op_node) == b"!is" {
                    return false;
                }
            }
            let Some(operand) = tree.first_child(cond) else {
                return false;
            };
            if let Some(target) = target_var {
                if let Some(op_var) = simple_var_name(f, operand) {
                    if op_var != target {
                        return false;
                    }
                }
            }
            let Some(tr) = tree.child(cond, K::TypeReference) else {
                return false;
            };
            let ty = cx.sem.type_of_ref(tr);
            default_equals_of_ty(cx, &ty) == Some(false)
        }
        K::Binary if f.op_kind(cond) == T::AndAnd => {
            let lhs = tree.first_child(cond);
            let rhs = tree.last_child(cond);
            lhs.is_some_and(|l| is_cast_with_equals(cx, l, target_var))
                || rhs.is_some_and(|r| is_cast_with_equals(cx, r, target_var))
        }
        _ => false,
    }
}

fn contains_node(tree: &crate::kotlin::Tree, root: u32, needle: u32) -> bool {
    needle >= root && needle < tree.end[root as usize]
}

/// Collect earlier operands of enclosing `&&` chain before `needle`.
fn check_and_operands_before(cx: &mut Typed, and_node: u32, needle: u32, target_var: Option<&str>) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let Some(lhs) = tree.first_child(and_node) else {
        return false;
    };
    let Some(rhs) = tree.last_child(and_node) else {
        return false;
    };
    if contains_node(tree, rhs, needle) {
        // `needle` is in `rhs`, so every operand in `lhs` comes before `needle`.
        if is_cast_with_equals(cx, lhs, target_var) {
            return true;
        }
    }
    if tree.k(lhs) == K::Binary && f.op_kind(lhs) == T::AndAnd && contains_node(tree, lhs, needle) {
        return check_and_operands_before(cx, lhs, needle, target_var);
    }
    false
}

fn within_cast_with_equals(cx: &mut Typed, fun: u32, node: u32, target_expr: Option<u32>) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let target_var = target_expr.and_then(|e| simple_var_name(f, e));

    // Step 1: skip up past `DotQualified`/`SafeQualified` and parens to check enclosing `&&`.
    let mut cur = node;
    while let Some(p) = tree.parent_of(cur) {
        if tree.k(p) == K::Parenthesized {
            cur = p;
        } else {
            break;
        }
    }
    if let Some(p) = tree.parent_of(cur) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(cur) {
            cur = p;
            while let Some(gp) = tree.parent_of(cur) {
                if tree.k(gp) == K::Parenthesized {
                    cur = gp;
                } else {
                    break;
                }
            }
        }
    }
    // Walk up the entire `&&` chain to its root.
    let mut top_and = None;
    let mut scan = cur;
    while let Some(p) = tree.parent_of(scan) {
        if tree.k(p) == K::Binary && f.op_kind(p) == T::AndAnd {
            top_and = Some(p);
            scan = p;
        } else if tree.k(p) == K::Parenthesized {
            scan = p;
        } else {
            break;
        }
    }
    if let Some(and_root) = top_and {
        if check_and_operands_before(cx, and_root, cur, target_var) {
            return true;
        }
    }

    // Step 2: walk up to nearest enclosing `if` expression (stopping at `fun`).
    let mut walk = node;
    while let Some(p) = tree.parent_of(walk) {
        if p == fun {
            break;
        }
        if tree.k(p) == K::If {
            if let Some(cond) = tree.child(p, K::Condition).and_then(|c| tree.first_child(c)) {
                return is_cast_with_equals(cx, cond, target_var);
            }
            return false;
        }
        walk = p;
    }
    false
}

/// Returns the declared (un-smart-cast) type of `expr` when it is a local/parameter reference
/// with an explicit type annotation, matching UAST's `leftOperand.getExpressionType()`.
fn uast_expr_type(cx: &mut Typed, expr: u32) -> Ty {
    let f = cx.f;
    let tree = f.tree;
    let e = strip_parens(f, expr);
    if tree.k(e) == K::NameRef {
        if let crate::sem::infer::Val::Local(crate::sem::Local::Var(decl) | crate::sem::Local::CtorParam(decl)) =
            cx.sem.resolve_value(e, f.text(e))
        {
            if let Some(tr) = tree.child(decl, K::TypeReference) {
                let declared = cx.sem.type_of_ref(tr);
                if !matches!(declared, Ty::Unknown) {
                    return declared;
                }
            }
        }
    }
    cx.sem.type_of(expr)
}

fn check_binary(cx: &mut Typed, fun: u32, bin: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let op = f.op_kind(bin);
    if !matches!(op, T::EqEq | T::EqEqEq) {
        return;
    }
    let Some(lhs) = tree.first_child(bin) else {
        return;
    };
    let Some(rhs) = tree.last_child(bin) else {
        return;
    };
    if lhs == rhs {
        return;
    }
    let lt = uast_expr_type(cx, lhs);
    let rt = uast_expr_type(cx, rhs);
    if !is_psi_class_type(&lt) || !is_psi_class_type(&rt) {
        return;
    }
    let op_off = tree
        .child(bin, K::OperationRef)
        .map(|o| f.span(o).0)
        .unwrap_or_else(|| f.span(bin).0);

    if op == T::EqEqEq {
        out.report(
            &DIFF_UTIL_EQUALS,
            bin,
            op_off,
            "Suspicious equality check: Did you mean `==` instead of `===` ?",
        );
        return;
    }

    if default_equals_of_ty(cx, &lt) == Some(true) {
        if within_cast_with_equals(cx, fun, bin, Some(lhs)) {
            return;
        }
        let Some(name) = psi_simple_name(&lt) else {
            return;
        };
        out.report(
            &DIFF_UTIL_EQUALS,
            bin,
            op_off,
            format!("Suspicious equality check: `equals()` is not implemented in {name}"),
        );
    }
}

fn check_call(cx: &mut Typed, fun: u32, call: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
        return;
    };
    let written = f.text_str(callee_node).trim_matches('`');
    // Only methods on `java.lang.Object` / `kotlin.Any` can match `containingClass == java.lang.Object`.
    if !matches!(written, "equals" | "hashCode" | "toString" | "getClass" | "notify" | "notifyAll" | "wait") {
        return;
    }
    // Must be a qualified call (`recv.equals(...)`) or implicit receiver call.
    let recv_node = tree
        .parent_of(call)
        .filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call))
        .and_then(|p| tree.first_child(p));
    let recv_ty = recv_node.map(|r| uast_expr_type(cx, r));

    let Ok(mut callees) = cx.callees(call) else {
        return;
    };
    // In Kotlin, member candidates (`recv.is_none()`) shadow extension candidates (`recv.is_some()`),
    // e.g. `Any.toString()` / `Any.hashCode()` shadow stdlib's `Any?.toString()` / `Any?.hashCode()`.
    if callees.iter().any(|c| c.sig.recv.is_none()) {
        callees.retain(|c| c.sig.recv.is_none());
    }
    if callees.is_empty() {
        return;
    }
    let is_object_method = callees.iter().all(|callee| {
        if callee.sig.kind != SigKind::Fun {
            return false;
        }
        let owner = callee.sig.owner.as_ref();
        if owner != "java.lang.Object" && owner != "kotlin.Any" {
            return false;
        }
        // Kotlinc generates `equals`/`hashCode`/`toString` on `data` classes and `enum` classes,
        // so in JVM/PSI their `containingClass` is the class itself, not `java.lang.Object`.
        if let Some(Ty::Class { fq, .. }) = &recv_ty {
            if has_generated_object_method(cx, fq, &callee.sig.name) {
                return false;
            }
            if callee.sig.name.as_ref() == "equals" && class_declares_equals(cx, fq) {
                return false;
            }
        }
        true
    });
    if !is_object_method {
        return;
    }
    if within_cast_with_equals(cx, fun, call, recv_node) {
        return;
    }
    let target = recv_ty
        .as_ref()
        .and_then(psi_canonical_text)
        .unwrap_or_else(|| "target".to_string());
    out.report(
        &DIFF_UTIL_EQUALS,
        call,
        f.span(call).0,
        format!("Suspicious equality check: `equals()` is not implemented in {target}"),
    );
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::ObjectLiteral]
    }

    fn sem_node(&self, cx: &mut Typed, cls: u32, out: &mut Sink) {
        if !SUPERCLASSES.iter().any(|s| cx.class_node_is_subclass_of(cls, s)) {
            return;
        }
        let f = cx.f;
        let tree = f.tree;
        let Some(body) = tree.child(cls, K::ClassBody) else {
            return;
        };
        let methods: Vec<u32> = tree
            .children(body)
            .filter(|&c| {
                tree.k(c) == K::Fun
                    && f.name(c) == Some(b"areContentsTheSame")
                    && psi::value_params(f, c).count() == 2
            })
            .collect();
        for fun in methods {
            let nodes: Vec<(u32, K)> = tree
                .descendants(fun)
                .filter_map(|n| {
                    let k = tree.k(n);
                    matches!(k, K::Binary | K::Call).then_some((n, k))
                })
                .collect();
            for (n, k) in nodes {
                match k {
                    K::Binary => check_binary(cx, fun, n, out),
                    K::Call => check_call(cx, fun, n, out),
                    _ => {}
                }
            }
        }
    }
}
