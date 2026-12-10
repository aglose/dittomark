//! lint's `ResourceTypeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ResourceTypeDetector.kt`.
//! Issues:
//! - ResourceType: Wrong Resource Type (kotlin-semantic)
//! - ResourceAsColor: Should pass resolved color instead of resource id (kotlin-semantic)
//!
//! A check of the second pass (`types`): call arguments whose parameter carries `@StringRes`,
//! `@DrawableRes`, `@ColorRes`, `@DimenRes`, `@IdRes`, `@LayoutRes`, `@StyleRes`, `@AnyRes`,
//! `@ColorInt`, etc. (directly, inherited from an overridden method, or via Android SDK / AAR
//! external annotations).
//!
//! Checks direct `R.<type>.<name>` / `android.R.<type>.<name>` references and non-zero integer
//! literals. Non-constant variables and expressions needing data flow stay silent.

use super::types::{Callee, Origin as From, Typed};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static RESOURCE_TYPE: RuleMeta = RuleMeta {
    id: "ResourceType",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static RESOURCE_AS_COLOR: RuleMeta = RuleMeta {
    id: "ResourceAsColor",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RESOURCE_TYPE, &RESOURCE_AS_COLOR];

pub static UNPORTED: &[(&str, &str)] = &[];

const COLOR_INT: &str = "androidx.annotation.ColorInt";
const ANY_RES: &str = "androidx.annotation.AnyRes";

const RES_ANNOTATIONS: &[(&str, &str)] = &[
    ("androidx.annotation.AnimRes", "anim"),
    ("androidx.annotation.AnimatorRes", "animator"),
    ("androidx.annotation.ArrayRes", "array"),
    ("androidx.annotation.AttrRes", "attr"),
    ("androidx.annotation.BoolRes", "bool"),
    ("androidx.annotation.ColorRes", "color"),
    ("androidx.annotation.DimenRes", "dimen"),
    ("androidx.annotation.DrawableRes", "drawable"),
    ("androidx.annotation.FontRes", "font"),
    ("androidx.annotation.FractionRes", "fraction"),
    ("androidx.annotation.IdRes", "id"),
    ("androidx.annotation.IntegerRes", "integer"),
    ("androidx.annotation.InterpolatorRes", "interpolator"),
    ("androidx.annotation.LayoutRes", "layout"),
    ("androidx.annotation.MenuRes", "menu"),
    ("androidx.annotation.NavigationRes", "navigation"),
    ("androidx.annotation.PluralsRes", "plurals"),
    ("androidx.annotation.RawRes", "raw"),
    ("androidx.annotation.StringRes", "string"),
    ("androidx.annotation.StyleRes", "style"),
    ("androidx.annotation.StyleableRes", "styleable"),
    ("androidx.annotation.TransitionRes", "transition"),
    ("androidx.annotation.XmlRes", "xml"),
];

const ANNOTATIONS: &[&str] = &[
    COLOR_INT,
    ANY_RES,
    "androidx.annotation.AnimRes",
    "androidx.annotation.AnimatorRes",
    "androidx.annotation.ArrayRes",
    "androidx.annotation.AttrRes",
    "androidx.annotation.BoolRes",
    "androidx.annotation.ColorRes",
    "androidx.annotation.DimenRes",
    "androidx.annotation.DrawableRes",
    "androidx.annotation.FontRes",
    "androidx.annotation.FractionRes",
    "androidx.annotation.IdRes",
    "androidx.annotation.IntegerRes",
    "androidx.annotation.InterpolatorRes",
    "androidx.annotation.LayoutRes",
    "androidx.annotation.MenuRes",
    "androidx.annotation.NavigationRes",
    "androidx.annotation.PluralsRes",
    "androidx.annotation.RawRes",
    "androidx.annotation.StringRes",
    "androidx.annotation.StyleRes",
    "androidx.annotation.StyleableRes",
    "androidx.annotation.TransitionRes",
    "androidx.annotation.XmlRes",
];

#[derive(Default)]
pub struct Check;

fn strip_parens(f: &KtFile, mut e: u32) -> u32 {
    while f.tree.k(e) == K::Parenthesized {
        if let Some(inner) = f.tree.first_child(e) {
            e = inner;
        } else {
            break;
        }
    }
    e
}

/// Extract the resource type from `R.<type>.<name>` or `foo.bar.R.<type>.<name>`.
fn parse_r_ref_type<'a>(f: &'a KtFile<'a>, e: u32) -> Option<&'a str> {
    let e = strip_parens(f, e);
    let tree = f.tree;
    if tree.k(e) != K::DotQualified {
        return None;
    }
    let (lhs, name_node) = qualified_parts(f, e)?;
    if tree.k(name_node) != K::NameRef || tree.k(lhs) != K::DotQualified {
        return None;
    }
    let (r_node, ty_node) = qualified_parts(f, lhs)?;
    if tree.k(ty_node) != K::NameRef {
        return None;
    }
    // Receiver must be `R` or `<pkg>.R` (only NameRef / DotQualified chain).
    let r_ok = if tree.k(r_node) == K::NameRef {
        f.text(r_node) == b"R"
    } else if tree.k(r_node) == K::DotQualified {
        let Some((mut pkg, sel)) = qualified_parts(f, r_node) else { return None };
        if tree.k(sel) != K::NameRef || f.text(sel) != b"R" {
            return None;
        }
        loop {
            match tree.k(pkg) {
                K::NameRef => break true,
                K::DotQualified => {
                    let Some((l, r)) = qualified_parts(f, pkg) else { break false };
                    if tree.k(r) != K::NameRef {
                        break false;
                    }
                    pkg = l;
                }
                _ => break false,
            }
        }
    } else {
        false
    };
    if !r_ok {
        return None;
    }
    let ty = f.text_str(ty_node).trim_matches('`');
    if matches!(
        ty,
        "anim" | "animator" | "array" | "attr" | "bool" | "color" | "dimen" | "drawable"
            | "font" | "fraction" | "id" | "integer" | "interpolator" | "layout" | "menu"
            | "mipmap" | "navigation" | "plurals" | "raw" | "string" | "style" | "styleable"
            | "transition" | "xml"
    ) {
        Some(ty)
    } else {
        None
    }
}

fn parse_int_literal(f: &KtFile, e: u32) -> Option<i64> {
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::IntConst => {
            let s = f.text_str(e).trim().replace('_', "");
            let s = s.trim_end_matches(['L', 'l', 'U', 'u']);
            if let Some(h) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
                i64::from_str_radix(h, 16).ok()
            } else if let Some(b) = s.strip_prefix("0b").or_else(|| s.strip_prefix("0B")) {
                i64::from_str_radix(b, 2).ok()
            } else {
                s.parse::<i64>().ok()
            }
        }
        K::Prefix => {
            let op = f.tree.child(e, K::OperationRef)?;
            let inner = f.tree.last_child(e)?;
            if inner == op {
                return None;
            }
            let v = parse_int_literal(f, inner)?;
            match f.text(op) {
                b"-" => v.checked_neg(),
                b"+" => Some(v),
                _ => None,
            }
        }
        _ => None,
    }
}

fn res_type_matches(expected: &str, actual: &str) -> bool {
    if expected == actual {
        return true;
    }
    // `R.mipmap.*` and `R.color.*` are valid where `@DrawableRes` is expected in Android.
    expected == "drawable" && matches!(actual, "mipmap" | "color")
}

fn format_expected_types(types: &[&str]) -> String {
    match types {
        [] => String::new(),
        [a] => format!("Expected resource of type {a}"),
        [a, b] => format!("Expected resource of type {a} or {b}"),
        many => {
            let head = many[..many.len() - 1].join(", ");
            format!("Expected resource of type {head}, or {}", many[many.len() - 1])
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Finding {
    arg_expr: u32,
    as_color: bool,
    message: String,
}

fn check_callee(cx: &mut Typed, call: u32, callee: &Callee) -> Option<Vec<Finding>> {
    match callee.sig.kind {
        SigKind::Fun | SigKind::Ctor => {}
        SigKind::Prop => return None,
    }
    let args = cx.arguments(call, callee)?;
    let f = cx.f;
    let mut findings = Vec::new();
    for (arg_expr, param_idx) in args {
        let infos = cx.parameter(callee, param_idx, ANNOTATIONS)?;
        let mut wants_color_int = false;
        let mut wants_any_res = false;
        let mut expected_types: Vec<&'static str> = Vec::new();
        for info in infos {
            if info.origin != From::Parameter {
                continue;
            }
            let fq = info.fq();
            if fq == COLOR_INT {
                wants_color_int = true;
            } else if fq == ANY_RES {
                wants_any_res = true;
            } else if let Some(&(_, rty)) = RES_ANNOTATIONS.iter().find(|&&(a, _)| a == fq) {
                if !expected_types.contains(&rty) {
                    expected_types.push(rty);
                }
            }
        }
        if !wants_color_int && !wants_any_res && expected_types.is_empty() {
            continue;
        }
        if let Some(actual_ty) = parse_r_ref_type(f, arg_expr) {
            if wants_color_int && actual_ty == "color" && expected_types.is_empty() && !wants_any_res {
                let raw = f.text_str(arg_expr).trim();
                findings.push(Finding {
                    arg_expr,
                    as_color: true,
                    message: format!("Should pass resolved color instead of resource id here: `getResources().getColor({raw})`"),
                });
            } else if !expected_types.is_empty() && !wants_any_res {
                if !expected_types.iter().any(|&exp| res_type_matches(exp, actual_ty)) {
                    findings.push(Finding {
                        arg_expr,
                        as_color: false,
                        message: format_expected_types(&expected_types),
                    });
                }
            }
        } else if let Some(val) = parse_int_literal(f, arg_expr) {
            // `0` and `-1` are sentinel/ID_NULL values accepted by lint for resource parameters.
            if val != 0 && val != -1 && !wants_color_int {
                if !expected_types.is_empty() {
                    findings.push(Finding {
                        arg_expr,
                        as_color: false,
                        message: format_expected_types(&expected_types),
                    });
                } else if wants_any_res {
                    findings.push(Finding {
                        arg_expr,
                        as_color: false,
                        message: "Expected resource identifier (`R`.type.`name`)".to_string(),
                    });
                }
            }
        }
    }
    Some(findings)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ANNOTATIONS]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        if psi::value_args(f, call).next().is_none() {
            return;
        }
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let written = f.text_str(callee_node).trim_matches('`');
        if !cx.may_be_annotated(written, ANNOTATIONS) {
            return;
        }
        let Some(findings) = cx.for_all_callees(call, |cx, callee| check_callee(cx, call, callee)) else {
            return;
        };
        for finding in findings {
            let issue = if finding.as_color { &RESOURCE_AS_COLOR } else { &RESOURCE_TYPE };
            out.report(issue, finding.arg_expr, f.span(finding.arg_expr).0, finding.message);
        }
    }
}
