//! lint's `RangeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RangeDetector.kt`,
//! `IntRangeConstraint.kt`, `FloatRangeConstraint.kt`, `SizeConstraint.kt`.
//! Issues:
//! - Range: Outside Range (kotlin-semantic)
//!
//! A check of the second pass (`types`): call arguments whose parameter carries `@IntRange`,
//! `@FloatRange`, or `@Size` (directly, inherited from an overridden method, or via SDK/AAR
//! external annotations). Constant arguments that violate the constraint are reported at the
//! argument expression with lint's exact messages. Non-constant expressions, spread arguments,
//! and unresolved calls stay silent.

use super::types::{Callee, Origin as From, Typed};
use crate::classpath::AnnValue;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::stub::{flag, DeclId, DeclKind};
use crate::sem::infer::Val;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static RANGE: RuleMeta = RuleMeta {
    id: "Range",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RANGE];

pub static UNPORTED: &[(&str, &str)] = &[];

const INT_RANGE: &str = "androidx.annotation.IntRange";
const FLOAT_RANGE: &str = "androidx.annotation.FloatRange";
const SIZE: &str = "androidx.annotation.Size";

const ANNOTATIONS: &[&str] = &[INT_RANGE, FLOAT_RANGE, SIZE];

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

/// Parse a Kotlin integer literal into `i64`.
fn parse_int_literal(raw: &str) -> Option<i64> {
    let s = raw.trim().trim_end_matches(['L', 'l', 'U', 'u']);
    if s.is_empty() {
        return None;
    }
    let clean: String = s.chars().filter(|&c| c != '_').collect();
    if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()
    } else if let Some(bin) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        i64::from_str_radix(bin, 2).ok()
    } else {
        clean.parse::<i64>().ok()
    }
}

/// Evaluate a constant integer expression (literal, unary `+`/`-`, or project `const val`).
fn eval_int(cx: &mut Typed, e: u32, depth: u8) -> Option<i64> {
    if depth > 8 {
        return None;
    }
    let f = cx.f;
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_int_literal(f.text_str(e)),
        K::Prefix => {
            let op = f.tree.child(e, K::OperationRef)?;
            let inner = f.tree.last_child(e)?;
            if inner == op {
                return None;
            }
            let val = eval_int(cx, inner, depth + 1)?;
            match f.text(op) {
                b"-" => val.checked_neg(),
                b"+" => Some(val),
                _ => None,
            }
        }
        K::NameRef => {
            // Check file-local `const val` declarations.
            eval_const_int_ref(cx, e, depth + 1)
        }
        _ => None,
    }
}

fn eval_const_int_ref(cx: &mut Typed, name_ref: u32, depth: u8) -> Option<i64> {
    let name = cx.f.text(name_ref);
    let decl_id: DeclId = match cx.sem.resolve_value(name_ref, name) {
        Val::Top(sigs) if sigs.len() == 1 => sigs[0].decl?,
        Val::Member(m) => m.sig.decl?,
        _ => return None,
    };
    let decl = cx.sem.w.decl(decl_id);
    if decl.kind != DeclKind::Prop || decl.flags & flag::CONST == 0 {
        return None;
    }
    if cx.sem.w.files[decl_id.0 as usize].file != cx.sem.fs.file {
        return None;
    }
    let init = psi::initializer(cx.f, decl.node)?;
    eval_int(cx, init, depth + 1)
}

/// A constant floating-point value with its Java-formatted display string.
#[derive(Clone, Debug, PartialEq)]
struct ConstFloat {
    val: f64,
    display: String,
}

fn format_java_f64(v: f64) -> String {
    let s = format!("{v}");
    if !s.contains('.') && !s.contains('e') && !s.contains('E') && v.is_finite() {
        format!("{s}.0")
    } else {
        s
    }
}

fn format_java_f32(v: f32) -> String {
    let s = format!("{v}");
    if !s.contains('.') && !s.contains('e') && !s.contains('E') && v.is_finite() {
        format!("{s}.0")
    } else {
        s
    }
}

/// Evaluate a constant float/double/int expression.
/// Matches lint's UAST ConstantEvaluator: a positive `Float` literal formats via `Float.toString`,
/// while a unary `-` on a `Float` literal promotes to `Double` (`-(v as f64)`).
fn eval_float(cx: &mut Typed, e: u32, depth: u8) -> Option<ConstFloat> {
    if depth > 8 {
        return None;
    }
    let f = cx.f;
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::FloatConst => {
            let raw = f.text_str(e).trim();
            let clean: String = raw.chars().filter(|&c| c != '_').collect();
            if let Some(fs) = clean.strip_suffix(['f', 'F']) {
                let v = fs.parse::<f32>().ok()?;
                Some(ConstFloat { val: v as f64, display: format_java_f32(v) })
            } else {
                let v = clean.parse::<f64>().ok()?;
                Some(ConstFloat { val: v, display: format_java_f64(v) })
            }
        }
        K::IntConst => {
            let v = parse_int_literal(f.text_str(e))? as f64;
            Some(ConstFloat { val: v, display: format_java_f64(v) })
        }
        K::Prefix => {
            let op = f.tree.child(e, K::OperationRef)?;
            let inner = f.tree.last_child(e)?;
            if inner == op {
                return None;
            }
            let inner_val = eval_float(cx, inner, depth + 1)?;
            match f.text(op) {
                b"-" => {
                    let v = -inner_val.val;
                    Some(ConstFloat { val: v, display: format_java_f64(v) })
                }
                b"+" => Some(inner_val),
                _ => None,
            }
        }
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SizeKind {
    Length,
    Size,
}

/// Count the UTF-16 code units of a plain Kotlin string literal (no `$` interpolation).
fn string_literal_utf16_len(raw: &str) -> Option<i64> {
    if let Some(body) = raw.strip_prefix("\"\"\"").and_then(|s| s.strip_suffix("\"\"\"")) {
        if body.contains('$') {
            return None;
        }
        return Some(body.encode_utf16().count() as i64);
    }
    let body = raw.strip_prefix('"')?.strip_suffix('"')?;
    let mut len: i64 = 0;
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c == '$' {
            return None;
        }
        if c == '\\' {
            match chars.next()? {
                'u' => {
                    let mut hex = String::with_capacity(4);
                    for _ in 0..4 {
                        hex.push(chars.next()?);
                    }
                    u16::from_str_radix(&hex, 16).ok()?;
                    len += 1;
                }
                't' | 'b' | 'n' | 'r' | '\'' | '"' | '\\' | '$' => len += 1,
                _ => return None,
            }
        } else {
            len += c.len_utf16() as i64;
        }
    }
    Some(len)
}

/// Evaluate a constant length (string literal) or size (array literal / array constructor).
fn eval_size(cx: &mut Typed, e: u32) -> Option<(SizeKind, i64)> {
    let f = cx.f;
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::StringTemplate => {
            let raw = f.text_str(e);
            Some((SizeKind::Length, string_literal_utf16_len(raw)?))
        }
        K::Call => {
            let callee = f.tree.first_child(e).filter(|&c| f.tree.k(c) == K::NameRef)?;
            let name = f.text_str(callee).trim_matches('`');
            match name {
                "emptyArray" => Some((SizeKind::Size, 0)),
                "arrayOf" | "intArrayOf" | "longArrayOf" | "shortArrayOf" | "byteArrayOf"
                | "floatArrayOf" | "doubleArrayOf" | "booleanArrayOf" | "charArrayOf" => {
                    let mut count: i64 = 0;
                    for arg in psi::value_args(f, e) {
                        // Spread argument `*arr` makes the total size unknown.
                        if f.text(arg).starts_with(b"*") {
                            return None;
                        }
                        count += 1;
                    }
                    Some((SizeKind::Size, count))
                }
                "IntArray" | "LongArray" | "ShortArray" | "ByteArray" | "FloatArray"
                | "DoubleArray" | "BooleanArray" | "CharArray" | "Array" => {
                    let first_arg = psi::value_args(f, e).next()?;
                    let expr = psi::arg_expression(f, first_arg)?;
                    let n = eval_int(cx, expr, 0)?;
                    (n >= 0).then_some((SizeKind::Size, n))
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn ann_i64(ann: &crate::classpath::Ann, key: &str) -> Option<i64> {
    match ann.value(key)? {
        AnnValue::Int(v) => Some(*v),
        _ => None,
    }
}

fn ann_f64(ann: &crate::classpath::Ann, key: &str) -> Option<f64> {
    match ann.value(key)? {
        AnnValue::Float(v) => Some(*v),
        AnnValue::Int(v) => Some(*v as f64),
        _ => None,
    }
}

fn ann_bool(ann: &crate::classpath::Ann, key: &str) -> Option<bool> {
    match ann.value(key)? {
        AnnValue::Bool(b) => Some(*b),
        _ => None,
    }
}

fn check_int_range(ann: &crate::classpath::Ann, val: i64) -> Option<String> {
    let from = ann_i64(ann, "from").unwrap_or(i64::MIN);
    let to = ann_i64(ann, "to").unwrap_or(i64::MAX);
    if val < from {
        Some(format!("Value must be \u{2265} {from} (was {val})"))
    } else if val > to {
        Some(format!("Value must be \u{2264} {to} (was {val})"))
    } else {
        None
    }
}

fn check_float_range(ann: &crate::classpath::Ann, val: &ConstFloat) -> Option<String> {
    let from = ann_f64(ann, "from").unwrap_or(f64::NEG_INFINITY);
    let to = ann_f64(ann, "to").unwrap_or(f64::INFINITY);
    let from_inc = ann_bool(ann, "fromInclusive").unwrap_or(true);
    let to_inc = ann_bool(ann, "toInclusive").unwrap_or(true);

    let below = if from_inc { val.val < from } else { val.val <= from };
    if below {
        let op = if from_inc { "\u{2265}" } else { ">" };
        return Some(format!("Value must be {op} {} (was {})", format_java_f64(from), val.display));
    }
    let above = if to_inc { val.val > to } else { val.val >= to };
    if above {
        let op = if to_inc { "\u{2264}" } else { "<" };
        return Some(format!("Value must be {op} {} (was {})", format_java_f64(to), val.display));
    }
    None
}

fn check_size(ann: &crate::classpath::Ann, kind: SizeKind, actual: i64) -> Option<String> {
    let noun = match kind {
        SizeKind::Length => "length",
        SizeKind::Size => "size",
    };
    let exact = ann_i64(ann, "value").unwrap_or(-1);
    let min = ann_i64(ann, "min").unwrap_or(i64::MIN);
    let max = ann_i64(ann, "max").unwrap_or(i64::MAX);
    let multiple = ann_i64(ann, "multiple").unwrap_or(1);

    if exact != -1 {
        if actual != exact {
            return Some(format!("Expected {noun} {exact} (was {actual})"));
        }
        return None;
    }
    if min != i64::MIN && actual < min {
        return Some(format!("Expected {noun} \u{2265} {min} (was {actual})"));
    }
    if max != i64::MAX && actual > max {
        return Some(format!("Expected {noun} \u{2264} {max} (was {actual})"));
    }
    if multiple > 1 && actual % multiple != 0 {
        let low = (actual / multiple) * multiple;
        let high = low + multiple;
        return Some(format!(
            "Expected {noun} to be a multiple of {multiple} (was {actual} and should be either {low} or {high})"
        ));
    }
    None
}

/// Check all arguments of `call` against `callee`'s parameter range annotations.
fn check_callee(cx: &mut Typed, call: u32, callee: &Callee) -> Option<Vec<(u32, String)>> {
    match callee.sig.kind {
        SigKind::Fun | SigKind::Ctor => {}
        SigKind::Prop => return None,
    }
    let args = cx.arguments(call, callee)?;
    let mut findings = Vec::new();
    for (arg_expr, param_idx) in args {
        let infos = cx.parameter(callee, param_idx, ANNOTATIONS)?;
        for info in infos {
            if info.origin != From::Parameter {
                continue;
            }
            let msg = match info.fq() {
                INT_RANGE => eval_int(cx, arg_expr, 0).and_then(|v| check_int_range(&info.ann, v)),
                FLOAT_RANGE => eval_float(cx, arg_expr, 0).and_then(|v| check_float_range(&info.ann, &v)),
                SIZE => eval_size(cx, arg_expr).and_then(|(k, n)| check_size(&info.ann, k, n)),
                _ => None,
            };
            if let Some(m) = msg {
                findings.push((arg_expr, m));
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
        // Calls with no arguments cannot violate a parameter range constraint.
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
        for (arg_expr, msg) in findings {
            out.report(&RANGE, arg_expr, f.span(arg_expr).0, msg);
        }
    }
}
