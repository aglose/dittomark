//! lint's `ResourceTypeDetector.checkHalfFloat` (`HalfFloat` issue).
//!
//! Source: lint-checks `com/android/tools/lint/checks/ResourceTypeDetector.kt`.
//! Issues:
//! - HalfFloat: Incorrect Half Float (kotlin-semantic)

use super::types::{Callee, Origin as From, Typed};
use crate::classpath::{AnnValue, CallableKind};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::stub::DeclKind;
use crate::sem::ty::{Null, Ty};
use crate::sem::{Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static HALF_FLOAT: RuleMeta = RuleMeta {
    id: "HalfFloat",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["ResourceType"],
};

pub static ISSUES: &[&RuleMeta] = &[&HALF_FLOAT];

pub static UNPORTED: &[(&str, &str)] = &[];

const HALF_FLOAT_ANNS: &[&str] = &[
    "androidx.annotation.HalfFloat",
    "android.support.annotation.HalfFloat",
];

const MARKER_AND_RES_ANNS: &[&str] = &[
    "androidx.annotation.ColorInt",
    "android.support.annotation.ColorInt",
    "androidx.annotation.Px",
    "android.support.annotation.Px",
    "androidx.annotation.Dimension",
    "android.support.annotation.Dimension",
    "androidx.annotation.AnyRes",
    "android.support.annotation.AnyRes",
    "androidx.annotation.AnimRes",
    "android.support.annotation.AnimRes",
    "androidx.annotation.AnimatorRes",
    "android.support.annotation.AnimatorRes",
    "androidx.annotation.ArrayRes",
    "android.support.annotation.ArrayRes",
    "androidx.annotation.AttrRes",
    "android.support.annotation.AttrRes",
    "androidx.annotation.BoolRes",
    "android.support.annotation.BoolRes",
    "androidx.annotation.ColorRes",
    "android.support.annotation.ColorRes",
    "androidx.annotation.DimenRes",
    "android.support.annotation.DimenRes",
    "androidx.annotation.DrawableRes",
    "android.support.annotation.DrawableRes",
    "androidx.annotation.FontRes",
    "android.support.annotation.FontRes",
    "androidx.annotation.FractionRes",
    "android.support.annotation.FractionRes",
    "androidx.annotation.IdRes",
    "android.support.annotation.IdRes",
    "androidx.annotation.IntegerRes",
    "android.support.annotation.IntegerRes",
    "androidx.annotation.InterpolatorRes",
    "android.support.annotation.InterpolatorRes",
    "androidx.annotation.LayoutRes",
    "android.support.annotation.LayoutRes",
    "androidx.annotation.MenuRes",
    "android.support.annotation.MenuRes",
    "androidx.annotation.NavigationRes",
    "android.support.annotation.NavigationRes",
    "androidx.annotation.PluralsRes",
    "android.support.annotation.PluralsRes",
    "androidx.annotation.RawRes",
    "android.support.annotation.RawRes",
    "androidx.annotation.StringRes",
    "android.support.annotation.StringRes",
    "androidx.annotation.StyleRes",
    "android.support.annotation.StyleRes",
    "androidx.annotation.StyleableRes",
    "android.support.annotation.StyleableRes",
    "androidx.annotation.TransitionRes",
    "android.support.annotation.TransitionRes",
    "androidx.annotation.XmlRes",
    "android.support.annotation.XmlRes",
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

fn is_half_float_fq(fq: &str) -> bool {
    HALF_FLOAT_ANNS.contains(&fq)
}

fn is_r_ref(f: &KtFile, e: u32) -> bool {
    let e = strip_parens(f, e);
    if f.tree.k(e) != K::DotQualified {
        return false;
    }
    let text = f.text_str(e).trim();
    let Some((prefix, _name)) = text.rsplit_once('.') else {
        return false;
    };
    let Some((r_part, ty)) = prefix.rsplit_once('.') else {
        return false;
    };
    let r_ident = r_part.rsplit('.').next().unwrap_or(r_part);
    r_ident == "R"
        && matches!(
            ty,
            "anim"
                | "animator"
                | "array"
                | "attr"
                | "bool"
                | "color"
                | "dimen"
                | "drawable"
                | "font"
                | "fraction"
                | "id"
                | "integer"
                | "interpolator"
                | "layout"
                | "menu"
                | "mipmap"
                | "navigation"
                | "plurals"
                | "raw"
                | "string"
                | "style"
                | "styleable"
                | "transition"
                | "xml"
        )
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResMarkerKind {
    Dimension,
    SpDimension,
    DpDimension,
    Color,
    ResourceId,
}

impl ResMarkerKind {
    fn label(self) -> &'static str {
        match self {
            ResMarkerKind::Dimension => "dimension",
            ResMarkerKind::SpDimension => "sp dimension",
            ResMarkerKind::DpDimension => "dp dimension",
            ResMarkerKind::Color => "color",
            ResMarkerKind::ResourceId => "resource id",
        }
    }

    fn priority(self) -> u8 {
        // Matches `ResourceTypeDetector.checkHalfFloat` `when` order:
        // DIMENSION -> SP -> DP -> COLOR_INT -> resource id.
        match self {
            ResMarkerKind::Dimension => 0,
            ResMarkerKind::SpDimension => 1,
            ResMarkerKind::DpDimension => 2,
            ResMarkerKind::Color => 3,
            ResMarkerKind::ResourceId => 4,
        }
    }
}

fn classify_ann(fq: &str, unit: Option<&AnnValue>) -> Option<ResMarkerKind> {
    match fq {
        "androidx.annotation.Px" | "android.support.annotation.Px" => Some(ResMarkerKind::Dimension),
        "androidx.annotation.Dimension" | "android.support.annotation.Dimension" => match unit {
            Some(AnnValue::Int(0)) => Some(ResMarkerKind::DpDimension),
            Some(AnnValue::Int(2)) => Some(ResMarkerKind::SpDimension),
            Some(AnnValue::Expr(s)) if s.ends_with("DP") => Some(ResMarkerKind::DpDimension),
            Some(AnnValue::Expr(s)) if s.ends_with("SP") => Some(ResMarkerKind::SpDimension),
            _ => Some(ResMarkerKind::Dimension),
        },
        "androidx.annotation.ColorInt" | "android.support.annotation.ColorInt" => Some(ResMarkerKind::Color),
        _ if MARKER_AND_RES_ANNS.contains(&fq) => Some(ResMarkerKind::ResourceId),
        _ => None,
    }
}

/// Inspects a source annotation list on a local declaration node (`K::Parameter`, `K::Property`, `K::Fun`)
/// for `@HalfFloat` or resource/marker annotations.
fn node_has_half_float_ann(cx: &mut Typed, decl_node: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let Some(ml) = tree.child(decl_node, K::ModifierList) else {
        return false;
    };
    let mut ctx_cache = None;
    for child in tree.children(ml) {
        let entries: Vec<u32> = match tree.k(child) {
            K::AnnotationEntry => vec![child],
            K::Annotation => tree.children(child).filter(|&c| tree.k(c) == K::AnnotationEntry).collect(),
            _ => continue,
        };
        for entry in entries {
            let Some(tr) = tree.descendants(entry).find(|&n| tree.k(n) == K::TypeReference) else {
                continue;
            };
            let ty = cx.sem.type_of_ref(tr);
            if let Ty::Class { fq, .. } = ty {
                if is_half_float_fq(&fq) {
                    return true;
                }
            } else {
                // Fallback for unresolved type ref when annotation-jvm is on classpath.
                let name = f.text_str(tr).trim();
                let ctx = ctx_cache.get_or_insert_with(|| cx.sem.node_ctx(decl_node));
                if let Ty::Class { fq, .. } = cx.sem.resolve_text(name, ctx) {
                    if is_half_float_fq(&fq) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

fn node_marker_kind(cx: &mut Typed, decl_node: u32) -> Option<ResMarkerKind> {
    let f = cx.f;
    let tree = f.tree;
    let ml = tree.child(decl_node, K::ModifierList)?;
    let mut best: Option<ResMarkerKind> = None;
    for child in tree.children(ml) {
        let entries: Vec<u32> = match tree.k(child) {
            K::AnnotationEntry => vec![child],
            K::Annotation => tree.children(child).filter(|&c| tree.k(c) == K::AnnotationEntry).collect(),
            _ => continue,
        };
        for entry in entries {
            let Some(tr) = tree.descendants(entry).find(|&n| tree.k(n) == K::TypeReference) else {
                continue;
            };
            let Ty::Class { fq, .. } = cx.sem.type_of_ref(tr) else {
                continue;
            };
            let unit = if fq.ends_with(".Dimension") {
                let raw = f.text_str(entry);
                if raw.contains("DP") {
                    Some(AnnValue::Int(0))
                } else if raw.contains("SP") {
                    Some(AnnValue::Int(2))
                } else {
                    None
                }
            } else {
                None
            };
            if let Some(kind) = classify_ann(&fq, unit.as_ref()) {
                if best.map_or(true, |b| kind.priority() < b.priority()) {
                    best = Some(kind);
                }
            }
        }
    }
    best
}

/// Evaluates `ResourceEvaluator.getResourceTypes` for an expression used in a `@HalfFloat` context.
fn expr_resource_marker(cx: &mut Typed, expr: u32) -> Option<ResMarkerKind> {
    let f = cx.f;
    let tree = f.tree;
    let e = strip_parens(f, expr);
    if is_r_ref(f, e) {
        return Some(ResMarkerKind::ResourceId);
    }
    let call_node = match tree.k(e) {
        K::Call => Some(e),
        K::DotQualified | K::SafeQualified => tree.last_child(e).filter(|&c| tree.k(c) == K::Call),
        _ => None,
    };
    if let Some(call) = call_node {
        return cx.for_all_callees(call, |cx, callee| {
            let ctx = cx.context(callee)?;
            let infos = cx.relevant(&ctx, MARKER_AND_RES_ANNS)?;
            let mut best: Option<ResMarkerKind> = None;
            for info in infos {
                if info.origin != From::Method {
                    continue;
                }
                if let Some(k) = classify_ann(info.fq(), info.ann.value("unit")) {
                    if best.map_or(true, |b| k.priority() < b.priority()) {
                        best = Some(k);
                    }
                }
            }
            Some(best)
        })?;
    }
    if tree.k(e) == K::NameRef {
        match cx.sem.resolve_value(e, f.text(e)) {
            Val::Local(Local::Var(n)) | Val::Local(Local::CtorParam(n)) | Val::NodeMember(n) => {
                return node_marker_kind(cx, n);
            }
            Val::Member(m) => {
                if let Some(node) = cx.sem.node_of_sig(&m.sig) {
                    return node_marker_kind(cx, node);
                }
            }
            _ => {}
        }
    }
    None
}

/// Check if a call expression's return value (Kotlin `Unit` vs Java `void`) is Java `void`.
fn is_java_void_call(cx: &mut Typed, call: u32) -> Option<bool> {
    let callees = cx.callees(call).ok()?;
    if callees.is_empty() {
        return None;
    }
    let all_java = callees.iter().all(|c| c.sig.decl.is_none());
    let all_kotlin = callees.iter().all(|c| c.sig.decl.is_some());
    if all_java {
        Some(true)
    } else if all_kotlin {
        Some(false)
    } else {
        None
    }
}

fn widened_type_name(cx: &mut Typed, expr: u32, t: &Ty) -> Option<WideningDecision> {
    match t {
        Ty::Unknown => Some(WideningDecision::Stop),
        Ty::Class { fq, null, .. } => {
            let fq = fq.as_ref();
            if fq == "kotlin.Nothing" {
                return Some(WideningDecision::Stop);
            }
            if *null != Null::Nullable {
                match fq {
                    "kotlin.Short" => return Some(WideningDecision::Continue),
                    "kotlin.Boolean" | "kotlin.Byte" => return Some(WideningDecision::Stop),
                    "kotlin.Unit" => {
                        let f = cx.f;
                        let tree = f.tree;
                        let call = match tree.k(expr) {
                            K::Call => Some(expr),
                            K::DotQualified | K::SafeQualified => tree.last_child(expr).filter(|&c| tree.k(c) == K::Call),
                            _ => None,
                        };
                        if let Some(call) = call {
                            return match is_java_void_call(cx, call) {
                                Some(true) | None => Some(WideningDecision::Stop),
                                Some(false) => Some(WideningDecision::Report("kotlin.Unit".to_string())),
                            };
                        }
                        return Some(WideningDecision::Stop);
                    }
                    "kotlin.Int" => return Some(WideningDecision::Report("int".to_string())),
                    "kotlin.Long" => return Some(WideningDecision::Report("long".to_string())),
                    "kotlin.Float" => return Some(WideningDecision::Report("float".to_string())),
                    "kotlin.Double" => return Some(WideningDecision::Report("double".to_string())),
                    "kotlin.Char" => return Some(WideningDecision::Report("char".to_string())),
                    _ => {}
                }
            }
            if fq == "android.util.Half" {
                return Some(WideningDecision::Stop);
            }
            let jvm = match fq {
                "kotlin.Any" => "java.lang.Object",
                "kotlin.String" => "java.lang.String",
                "kotlin.Number" => "java.lang.Number",
                "kotlin.Int" => "java.lang.Integer",
                "kotlin.Long" => "java.lang.Long",
                "kotlin.Float" => "java.lang.Float",
                "kotlin.Double" => "java.lang.Double",
                "kotlin.Short" => "java.lang.Short",
                "kotlin.Byte" => "java.lang.Byte",
                "kotlin.Boolean" => "java.lang.Boolean",
                "kotlin.Char" => "java.lang.Character",
                _ => fq,
            };
            Some(WideningDecision::Report(jvm.to_string()))
        }
        _ => Some(WideningDecision::Stop),
    }
}

enum WideningDecision {
    Continue,
    Stop,
    Report(String),
}

/// Computes the expression type of `expr` for `checkHalfFloat`, filling in Kotlin unary `+`/`-`
/// on `Short`/`Byte` (which Kotlin widens to `Int`) where `Sem::type_of` returns `Unknown`.
fn half_float_expr_type(cx: &mut Typed, expr: u32) -> Ty {
    let t = cx.sem.type_of(expr);
    if !matches!(t, Ty::Unknown) {
        return t;
    }
    let f = cx.f;
    let tree = f.tree;
    if tree.k(expr) == K::Prefix && matches!(f.op_kind(expr), T::Minus | T::Plus) {
        if let Some(inner) = tree.last_child(expr) {
            if let Ty::Class { fq, null, .. } = cx.sem.type_of(inner) {
                if null != Null::Nullable && matches!(fq.as_ref(), "kotlin.Short" | "kotlin.Byte" | "kotlin.Int") {
                    return crate::sem::ty::cls("kotlin.Int");
                }
            }
        }
    }
    Ty::Unknown
}

fn is_expression_node(k: K) -> bool {
    matches!(
        k,
        K::NameRef
            | K::Call
            | K::DotQualified
            | K::SafeQualified
            | K::Binary
            | K::Prefix
            | K::Postfix
            | K::Parenthesized
            | K::IntConst
            | K::FloatConst
            | K::BoolConst
            | K::CharConst
            | K::Null
            | K::StringTemplate
            | K::ArrayAccess
            | K::If
            | K::When
            | K::Try
            | K::BinaryWithType
            | K::IsExpr
            | K::This
            | K::Super
            | K::ObjectLiteral
            | K::Lambda
    )
}

fn is_int_literal(f: &KtFile, e: u32) -> bool {
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::IntConst => true,
        K::Prefix => matches!(f.op_kind(e), T::Minus | T::Plus)
            && f.tree.last_child(e).is_some_and(|c| f.tree.k(c) == K::IntConst),
        _ => false,
    }
}

/// Runs `ResourceTypeDetector.checkHalfFloat` on `expr`, reporting at `(report_node, report_off)`.
/// `coerced_short` is true when `expr` is an integer literal coerced to `Short` by its expected
/// parameter/variable type (e.g. `acceptHalf(0)` where `h: Short`).
fn check_half_float(
    cx: &mut Typed,
    expr: u32,
    report_node: u32,
    report_off: u32,
    coerced_short: bool,
    out: &mut Sink,
) {
    let f = cx.f;
    let tree = f.tree;
    if tree.k(strip_parens(f, expr)) == K::If {
        return;
    }
    if let Some(marker) = expr_resource_marker(cx, expr) {
        out.report(
            &HALF_FLOAT,
            report_node,
            report_off,
            format!("Expected a half float here, not a {}", marker.label()),
        );
        return;
    }

    // Walk `curr` from `expr` up through enclosing `UExpression` parents (`getParentSequence`).
    let mut curr = expr;
    loop {
        let k = tree.k(curr);
        if matches!(k, K::BinaryWithType | K::IsExpr) {
            break;
        }
        // Skip transparent AST wrappers (`ValueArgument`, `ValueArgumentList`, `Parenthesized`)
        // that are not separate UAST expressions.
        if !matches!(k, K::ValueArgument | K::ValueArgumentList | K::Parenthesized) {
            if !is_expression_node(k) {
                break;
            }
            if !(curr == expr && coerced_short) {
                let ty = half_float_expr_type(cx, curr);
                match widened_type_name(cx, curr, &ty) {
                    Some(WideningDecision::Continue) => {}
                    Some(WideningDecision::Stop) | None => break,
                    Some(WideningDecision::Report(name)) => {
                        out.report(
                            &HALF_FLOAT,
                            report_node,
                            report_off,
                            format!("Half-float type in expression widened to {name}"),
                        );
                        break;
                    }
                }
            }
        }
        let Some(p) = tree.parent_of(curr) else {
            break;
        };
        // Stop at statement/declaration boundaries (e.g. `val x: Short = param`, `return param`,
        // lambda bodies, blocks).
        let pk = tree.k(p);
        if matches!(
            pk,
            K::Block
                | K::Fun
                | K::Property
                | K::Class
                | K::ObjectDeclaration
                | K::Return
                | K::While
                | K::DoWhile
                | K::For
                | K::WhenEntry
                | K::Lambda
                | K::File
                | K::Condition
        ) {
            break;
        }
        // If `curr` is an assignment `x = expr`, don't widen across the assignment itself unless
        // the assignment is checked separately.
        if pk == K::Binary && crate::sem::solve::is_assignment(f.op_kind(p)) {
            break;
        }
        curr = p;
    }
}

fn uast_call_offset(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(call) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call) {
            return f.span(p).0;
        }
    }
    f.span(call).0
}

fn callee_has_half_float(cx: &mut Typed, callee: &Callee) -> Option<bool> {
    let ctx = cx.context(callee)?;
    let infos = cx.relevant(&ctx, HALF_FLOAT_ANNS)?;
    Some(infos.iter().any(|i| i.origin == From::Method))
}

fn check_call_node(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
        return;
    };
    let written = f.text_str(callee_node).trim_matches('`');
    if !cx.may_be_annotated(written, HALF_FLOAT_ANNS) {
        return;
    }

    // 1. Check `@HalfFloat` on the method itself (`METHOD_CALL` + sibling operand in enclosing `BINARY`).
    let method_is_half = cx.for_all_callees(call, |cx, callee| {
        if callee.sig.kind != SigKind::Fun {
            return Some(false);
        }
        callee_has_half_float(cx, callee)
    });
    if method_is_half == Some(true) {
        let off = uast_call_offset(f, call);
        let start_expr = tree
            .parent_of(call)
            .filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call))
            .unwrap_or(call);
        check_half_float(cx, start_expr, call, off, false, out);

        // `AnnotationHandler.checkCall`: when a `@HalfFloat` call is an operand of a binary
        // expression (`getHalf() + 1`), lint also runs `checkHalfFloat` on the other operand.
        let mut up = start_expr;
        while let Some(p) = tree.parent_of(up) {
            if tree.k(p) == K::Parenthesized {
                up = p;
            } else {
                break;
            }
        }
        if let Some(bin) = tree.parent_of(up).filter(|&p| tree.k(p) == K::Binary) {
            let lhs = tree.first_child(bin);
            let rhs = tree.last_child(bin);
            let other = if lhs == Some(up) {
                rhs
            } else if rhs == Some(up) {
                lhs
            } else {
                None
            };
            if let Some(other) = other {
                if other != up && !crate::sem::solve::is_assignment(f.op_kind(bin)) {
                    check_half_float(cx, other, other, f.span(other).0, false, out);
                }
            }
        }
    }

    // 2. Check `@HalfFloat` on parameters (`METHOD_CALL_PARAMETER`).
    if psi::value_args(f, call).next().is_none() {
        return;
    }
    let half_args: Option<Vec<(u32, bool)>> = cx.for_all_callees(call, |cx, callee| {
        if !matches!(callee.sig.kind, SigKind::Fun | SigKind::Ctor) {
            return Some(Vec::new());
        }
        let args = cx.arguments(call, callee)?;
        let mut matched = Vec::new();
        for (arg_expr, param_idx) in args {
            let infos = cx.parameter(callee, param_idx, HALF_FLOAT_ANNS)?;
            if infos.iter().any(|i| i.origin == From::Parameter) {
                let param_is_short = callee.sig.params.get(param_idx).is_some_and(|p| {
                    matches!(&p.ty, Ty::Class { fq, null, .. } if fq.as_ref() == "kotlin.Short" && *null != Null::Nullable)
                });
                let coerced_short = param_is_short && is_int_literal(f, arg_expr);
                matched.push((arg_expr, coerced_short));
            }
        }
        Some(matched)
    });
    if let Some(args) = half_args {
        for (arg, coerced_short) in args {
            check_half_float(cx, arg, arg, f.span(arg).0, coerced_short, out);
        }
    }
}

fn lib_field_has_half_float(cx: &Typed, owner_fq: &str, field_name: &str) -> bool {
    let Some(cls) = cx.sem.w.cp.class(owner_fq) else {
        return false;
    };
    let Some(anns) = cx.sem.w.cp.class_anns(owner_fq) else {
        return false;
    };
    for (m, ma) in cls.members.iter().zip(anns.members.iter()) {
        if m.kind == CallableKind::JavaField && m.name.as_ref() == field_name {
            if let Some(ma) = ma {
                if ma.anns.iter().any(|a| is_half_float_fq(&a.fq)) {
                    return true;
                }
            }
        }
    }
    false
}

fn is_value_name_ref(f: &KtFile, node: u32) -> bool {
    let tree = f.tree;
    let Some(p) = tree.parent_of(node) else {
        return false;
    };
    match tree.k(p) {
        K::Call if tree.first_child(p) == Some(node) => false,
        K::ValueArgumentName
        | K::ImportDirective
        | K::PackageDirective
        | K::UserType
        | K::LabelQualifier
        | K::Labeled
        | K::Class
        | K::ObjectDeclaration
        | K::TypeParameter
        | K::TypeAlias => false,
        _ => true,
    }
}

fn proj_prop_has_half_float(cx: &mut Typed, owner_fq: &str, prop_name: &str) -> bool {
    let Some(id) = cx.sem.w.classifier(owner_fq) else {
        return false;
    };
    let matching: Vec<(u32, u32)> = {
        let fsd = &cx.sem.w.files[id.0 as usize];
        let d = &fsd.decls[id.1 as usize];
        d.children
            .iter()
            .filter_map(|&c_idx| {
                let cd = &fsd.decls[c_idx as usize];
                (cd.kind == DeclKind::Prop && cd.name.as_ref() == prop_name).then_some((id.0, c_idx))
            })
            .collect()
    };
    matching
        .into_iter()
        .any(|decl_id| cx.written_annotations(decl_id).iter().any(|a| is_half_float_fq(a)))
}

fn check_name_ref(cx: &mut Typed, node: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if !is_value_name_ref(f, node) {
        return;
    }
    let written = f.text_str(node).trim_matches('`');
    if written.is_empty() {
        return;
    }

    // Qualified field/property read: `Half.EPSILON`, `obj.halfProp`
    if let Some(q) = tree
        .parent_of(node)
        .filter(|&p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(node))
    {
        if !cx.may_be_annotated(written, HALF_FLOAT_ANNS) {
            return;
        }
        let Some(recv) = tree.first_child(q).filter(|&r| r != node) else {
            return;
        };
        // Static library field (e.g. `Half.EPSILON`) or instance property/field.
        let recv_ty = cx.sem.type_of(recv);
        let owner_fq: Option<String> = match recv_ty {
            Ty::Class { fq, .. } => Some(fq.to_string()),
            _ => {
                // Static qualifier like `Half` in `Half.EPSILON`.
                if tree.k(recv) == K::NameRef {
                    match cx.sem.resolve_value(recv, f.text(recv)) {
                        Val::Classifier(fq) => Some(fq.to_string()),
                        _ => None,
                    }
                } else {
                    None
                }
            }
        };
        let Some(owner_fq) = owner_fq else {
            return;
        };
        let is_half = lib_field_has_half_float(cx, &owner_fq, written)
            || proj_prop_has_half_float(cx, &owner_fq, written);
        if is_half {
            // Start widening check at `q` (`Half.EPSILON`) while reporting at `node` (`EPSILON`).
            check_half_float(cx, q, node, f.span(node).0, false, out);
        }
        return;
    }

    // Unqualified local parameter, local variable, or member property (`param`, `halfProp`).
    let is_half = match cx.sem.resolve_value(node, f.text(node)) {
        Val::Local(Local::Var(n)) | Val::Local(Local::CtorParam(n)) => node_has_half_float_ann(cx, n),
        Val::NodeMember(n) => node_has_half_float_ann(cx, n),
        Val::Member(m) => {
            if let Some(n) = cx.sem.node_of_sig(&m.sig) {
                node_has_half_float_ann(cx, n)
            } else if let Some(id) = m.sig.decl {
                cx.written_annotations(id).iter().any(|a| is_half_float_fq(a))
            } else {
                !m.sig.owner.is_empty() && lib_field_has_half_float(cx, &m.sig.owner, &m.sig.name)
            }
        }
        Val::Top(sigs) => sigs.len() == 1 && sigs[0].decl.is_some_and(|id| cx.written_annotations(id).iter().any(|a| is_half_float_fq(a))),
        _ => false,
    };
    if is_half {
        check_half_float(cx, node, node, f.span(node).0, false, out);
    }
}

fn check_property(cx: &mut Typed, prop: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(init) = psi::initializer(f, prop) else {
        return;
    };
    if !node_has_half_float_ann(cx, prop) {
        return;
    }
    let declared_short = psi::declared_type(f, prop).is_some_and(|tr| {
        matches!(cx.sem.type_of_ref(tr), Ty::Class { fq, null, .. } if fq.as_ref() == "kotlin.Short" && null != Null::Nullable)
    });
    let coerced_short = declared_short && is_int_literal(f, init);
    check_half_float(cx, init, init, f.span(init).0, coerced_short, out);
}

fn check_assignment(cx: &mut Typed, bin: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if !crate::sem::solve::is_assignment(f.op_kind(bin)) {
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
    let lhs_target = strip_parens(f, lhs);
    let lhs_name = match tree.k(lhs_target) {
        K::NameRef => lhs_target,
        K::DotQualified | K::SafeQualified => match tree.last_child(lhs_target) {
            Some(sel) if tree.k(sel) == K::NameRef => sel,
            _ => return,
        },
        _ => return,
    };
    // Note: `AnnotationHandler.visitBinaryExpression` skips `PsiLocalVariable` on LHS!
    let lhs_is_half_member = if lhs_name == lhs_target {
        match cx.sem.resolve_value(lhs_name, f.text(lhs_name)) {
            Val::Local(Local::CtorParam(n)) | Val::NodeMember(n) => node_has_half_float_ann(cx, n),
            Val::Local(Local::Var(n)) if tree.k(n) == K::ValueParameter => node_has_half_float_ann(cx, n),
            Val::Member(m) => {
                if let Some(n) = cx.sem.node_of_sig(&m.sig) {
                    node_has_half_float_ann(cx, n)
                } else if let Some(id) = m.sig.decl {
                    cx.written_annotations(id).iter().any(|a| is_half_float_fq(a))
                } else {
                    !m.sig.owner.is_empty() && lib_field_has_half_float(cx, &m.sig.owner, &m.sig.name)
                }
            }
            _ => false,
        }
    } else {
        let Some(recv) = tree.first_child(lhs_target) else {
            return;
        };
        let Ty::Class { fq, .. } = cx.sem.type_of(recv) else {
            return;
        };
        let written = f.text_str(lhs_name).trim_matches('`');
        lib_field_has_half_float(cx, &fq, written) || proj_prop_has_half_float(cx, &fq, written)
    };
    if lhs_is_half_member {
        // Only check `rhs` (e.g. assigning `@ColorInt` or `R.dimen.foo` to `@HalfFloat` field).
        if let Some(marker) = expr_resource_marker(cx, rhs) {
            out.report(
                &HALF_FLOAT,
                rhs,
                f.span(rhs).0,
                format!("Expected a half float here, not a {}", marker.label()),
            );
        }
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::NameRef, K::Binary, K::Property]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[HALF_FLOAT_ANNS]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        match cx.f.tree.k(node) {
            K::Call => check_call_node(cx, node, out),
            K::NameRef => check_name_ref(cx, node, out),
            K::Binary => check_assignment(cx, node, out),
            K::Property => check_property(cx, node, out),
            _ => {}
        }
    }
}
