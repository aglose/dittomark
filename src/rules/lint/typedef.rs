//! lint's `TypedefDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TypedefDetector.kt`.
//! Issues:
//! - WrongConstant: Incorrect constant (kotlin-semantic)
//!
//! A check of the second pass (`types`): call arguments whose parameter carries `@IntDef` or
//! `@LongDef` (directly, via a meta-annotated typedef annotation, inherited from an overridden
//! method, or from the Android SDK's external annotations).
//!
//! Checks integer/long literals, bitwise flag combinations (`or`, `and`, `xor`), and direct
//! references to `const val` / library `static final` fields. Non-constant variables,
//! expressions flowing through locals or calls (`DataFlowAnalyzer`), and `open = true`
//! typedefs stay silent.

use super::types::{Callee, Origin as From, Typed};
use crate::classpath::{Ann, AnnValue, CallableKind, ClassKind};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::stub::{flag, DeclId, DeclKind, NONE};
use crate::sem::{Cls, SigKind};
use std::path::Path;

pub const IMPLEMENTED: bool = true;

pub static WRONG_CONSTANT: RuleMeta = RuleMeta {
    id: "WrongConstant",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_CONSTANT];

pub static UNPORTED: &[(&str, &str)] = &[];

const INT_DEF: &str = "androidx.annotation.IntDef";
const LONG_DEF: &str = "androidx.annotation.LongDef";

const ANNOTATIONS: &[&str] = &[INT_DEF, LONG_DEF];

#[derive(Default)]
pub struct Check;

/// A resolved constant field identity, plus its display label in lint's message.
#[derive(Clone, Debug, PartialEq, Eq)]
struct ConstRef {
    /// Canonical key: `"fq.Owner#NAME"` for class members, or `"file:<file_idx>#NAME"` for
    /// project top-level `const val`.
    key: String,
    /// Display string in lint's message (e.g., `"View.VISIBLE"`, `"TypedefCasesKt.MODE_A"`).
    display: String,
}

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

fn eval_literal_int(f: &KtFile, e: u32) -> Option<i64> {
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_int_literal(f.text_str(e)),
        K::Prefix => {
            let op = f.tree.child(e, K::OperationRef)?;
            let inner = f.tree.last_child(e)?;
            if inner == op {
                return None;
            }
            let val = eval_literal_int(f, inner)?;
            match f.text(op) {
                b"-" => val.checked_neg(),
                b"+" => Some(val),
                _ => None,
            }
        }
        _ => None,
    }
}

fn kt_facade_name(path: &str) -> String {
    let stem = Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("File");
    let mut chars = stem.chars();
    let cap = match chars.next() {
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => String::new(),
    };
    format!("{cap}Kt")
}

fn const_ref_from_proj_decl(cx: &Typed, id: DeclId) -> Option<ConstRef> {
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    if decl.kind != DeclKind::Prop || decl.flags & flag::CONST == 0 {
        return None;
    }
    if decl.parent != NONE {
        let parent = &fs.decls[decl.parent as usize];
        let owner_fq = if parent.kind == DeclKind::Companion && parent.parent != NONE {
            &*fs.decls[parent.parent as usize].fq
        } else {
            &*parent.fq
        };
        let simple_owner = owner_fq.rsplit('.').next().unwrap_or(owner_fq);
        Some(ConstRef {
            key: format!("{owner_fq}#{}", decl.name),
            display: format!("{simple_owner}.{}", decl.name),
        })
    } else if fs.file == cx.sem.fs.file {
        let facade = kt_facade_name(cx.f.path);
        Some(ConstRef {
            key: format!("file:{}#{}", fs.file, decl.name),
            display: format!("{facade}.{}", decl.name),
        })
    } else {
        None
    }
}

fn const_ref_from_lib_field(owner_fq: &str, name: &str) -> ConstRef {
    let simple_owner = owner_fq.rsplit('.').next().unwrap_or(owner_fq);
    ConstRef {
        key: format!("{owner_fq}#{name}"),
        display: format!("{simple_owner}.{name}"),
    }
}

/// Resolve an expression `e` to a `ConstRef` if it is a direct reference to a `const val`
/// or a library `static final` field. Returns `None` for locals, variables, or unknown refs.
fn resolve_const_expr(cx: &mut Typed, e: u32) -> Option<ConstRef> {
    let f = cx.f;
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::NameRef => {
            let name = f.text(e);
            match cx.sem.resolve_value(e, name) {
                Val::Top(sigs) if sigs.len() == 1 => {
                    let s = &sigs[0];
                    if let Some(id) = s.decl {
                        return const_ref_from_proj_decl(cx, id);
                    }
                    None
                }
                Val::Member(m) => {
                    if let Some(id) = m.sig.decl {
                        return const_ref_from_proj_decl(cx, id);
                    }
                    if m.sig.kind == SigKind::Prop && !m.sig.owner.is_empty() {
                        return Some(const_ref_from_lib_field(&m.sig.owner, &m.sig.name));
                    }
                    None
                }
                _ => None,
            }
        }
        K::DotQualified => {
            let mut ch = f.tree.children(e);
            let recv = ch.next()?;
            let sel = ch.next()?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let field_name = f.text_str(sel).trim_matches('`');
            // Resolve receiver as a classifier (e.g., `View.VISIBLE` or `android.view.View.VISIBLE`).
            let recv_text = f.text_str(recv).trim();
            let owner_fq = resolve_classifier_fq(cx, recv, recv_text)?;
            match cx.sem.class(&owner_fq)? {
                Cls::Proj(cid) => {
                    let fs = &cx.sem.w.files[cid.0 as usize];
                    let cls = &fs.decls[cid.1 as usize];
                    // Look on the object or its companion object.
                    for &child in &cls.children {
                        let d = &fs.decls[child as usize];
                        if d.kind == DeclKind::Prop && &*d.name == field_name {
                            return const_ref_from_proj_decl(cx, (cid.0, child));
                        }
                        if d.kind == DeclKind::Companion {
                            for &cc in &d.children {
                                let cd = &fs.decls[cc as usize];
                                if cd.kind == DeclKind::Prop && &*cd.name == field_name {
                                    return const_ref_from_proj_decl(cx, (cid.0, cc));
                                }
                            }
                        }
                    }
                    None
                }
                Cls::Lib(lib) => {
                    let has_const = lib.members.iter().any(|m| {
                        m.kind == CallableKind::Prop
                            && &*m.name == field_name
                            && (m.flags & crate::classpath::callable_flags::STATIC != 0
                                || lib.kind == ClassKind::Object)
                    });
                    if has_const {
                        Some(const_ref_from_lib_field(&owner_fq, field_name))
                    } else {
                        None
                    }
                }
            }
        }
        _ => None,
    }
}

fn resolve_classifier_fq(cx: &mut Typed, node: u32, text: &str) -> Option<String> {
    if cx.sem.class(text).is_some() {
        return Some(text.to_string());
    }
    if cx.f.tree.k(node) == K::NameRef {
        if let Val::Classifier(fq) = cx.sem.resolve_value(node, text.as_bytes()) {
            return Some(fq.to_string());
        }
    }
    None
}

/// Resolve a constant entry inside `@IntDef(...)` / `@LongDef(...)`.
fn resolve_allowed_entry(cx: &mut Typed, val: &AnnValue) -> Option<ConstRef> {
    match val {
        AnnValue::Ref(s) => {
            // External annotation format: `"android.view.View.VISIBLE"`.
            let (owner, name) = s.rsplit_once('.')?;
            Some(const_ref_from_lib_field(owner, name))
        }
        AnnValue::Expr(s) => {
            let raw = s.trim();
            if let Some((owner, name)) = raw.rsplit_once('.') {
                // Qualified name in source: find matching class in project or classpath.
                if cx.sem.class(owner).is_some() {
                    return Some(const_ref_from_lib_field(owner, name));
                }
                // Simple owner name: look in the current file's package or imports.
                let pkg = cx.sem.fs.package.to_string();
                let cand = if pkg.is_empty() { owner.to_string() } else { format!("{pkg}.{owner}") };
                if cx.sem.class(&cand).is_some() {
                    return Some(const_ref_from_lib_field(&cand, name));
                }
                return None;
            }
            // Unqualified name in source: look for a `const val` of this name in the project.
            let mut found: Option<ConstRef> = None;
            for (fi, fs) in cx.sem.w.files.iter().enumerate() {
                for (di, d) in fs.decls.iter().enumerate() {
                    if d.kind == DeclKind::Prop && d.flags & flag::CONST != 0 && &*d.name == raw {
                        let cr = const_ref_from_proj_decl(cx, (fi as u32, di as u32))?;
                        if found.is_some() {
                            return None; // Ambiguous across files -> stay silent.
                        }
                        found = Some(cr);
                    }
                }
            }
            found
        }
        _ => None,
    }
}

struct TypedefSpec {
    allowed: Vec<ConstRef>,
    flag: bool,
}

fn expand_ann_values(ann: &Ann) -> Vec<AnnValue> {
    let mut out = Vec::new();
    for (k, v) in &ann.values {
        if &**k == "value" || k.starts_with('#') {
            match v {
                AnnValue::Array(items) => out.extend(items.iter().cloned()),
                AnnValue::Expr(s) => {
                    let trimmed = s.trim();
                    let inner = trimmed
                        .strip_prefix('[')
                        .and_then(|t| t.strip_suffix(']'))
                        .or_else(|| {
                            trimmed
                                .strip_prefix("intArrayOf(")
                                .or_else(|| trimmed.strip_prefix("longArrayOf("))
                                .or_else(|| trimmed.strip_prefix("arrayOf("))
                                .and_then(|t| t.strip_suffix(')'))
                        });
                    if let Some(list) = inner {
                        for part in list.split(',') {
                            let p = part.trim();
                            if !p.is_empty() {
                                out.push(AnnValue::Expr(p.into()));
                            }
                        }
                    } else {
                        out.push(v.clone());
                    }
                }
                other => out.push(other.clone()),
            }
        }
    }
    out
}

fn parse_typedef(cx: &mut Typed, ann: &Ann) -> Option<TypedefSpec> {
    if matches!(ann.value("open"), Some(AnnValue::Bool(true))) {
        return None;
    }
    let is_flag = matches!(ann.value("flag"), Some(AnnValue::Bool(true)));
    let items = expand_ann_values(ann);
    if items.is_empty() {
        return None;
    }
    let mut allowed = Vec::with_capacity(items.len());
    for item in &items {
        allowed.push(resolve_allowed_entry(cx, item)?);
    }
    Some(TypedefSpec { allowed, flag: is_flag })
}

fn expected_msg(spec: &TypedefSpec) -> String {
    let prefix = if spec.flag { "Must be one or more of: " } else { "Must be one of: " };
    let names: Vec<&str> = spec.allowed.iter().map(|c| c.display.as_str()).collect();
    format!("{prefix}{}", names.join(", "))
}

fn check_arg_expr(cx: &mut Typed, e: u32, spec: &TypedefSpec, out: &mut Vec<(u32, String)>) {
    let f = cx.f;
    let e = strip_parens(f, e);
    match f.tree.k(e) {
        K::Binary => {
            let Some(op) = f.tree.child(e, K::OperationRef) else { return };
            let op_text = f.text(op);
            if matches!(op_text, b"or" | b"and" | b"xor") {
                if !spec.flag {
                    out.push((e, "Flag not allowed here".to_string()));
                    return;
                }
                let mut ch = f.tree.children(e);
                let Some(lhs) = ch.next() else { return };
                let Some(rhs) = f.tree.last_child(e) else { return };
                check_arg_expr(cx, lhs, spec, out);
                if rhs != lhs && rhs != op {
                    check_arg_expr(cx, rhs, spec, out);
                }
            }
        }
        K::IntConst | K::Prefix => {
            if let Some(v) = eval_literal_int(f, e) {
                if spec.flag && (v == 0 || v == -1) {
                    return;
                }
                out.push((e, expected_msg(spec)));
            }
        }
        K::NameRef | K::DotQualified => {
            if let Some(cr) = resolve_const_expr(cx, e) {
                if !spec.allowed.iter().any(|a| a.key == cr.key) {
                    out.push((e, expected_msg(spec)));
                }
            }
        }
        _ => {}
    }
}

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
            if matches!(info.fq(), INT_DEF | LONG_DEF) {
                if let Some(spec) = parse_typedef(cx, &info.ann) {
                    check_arg_expr(cx, arg_expr, &spec, &mut findings);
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
        for (arg_expr, msg) in findings {
            out.report(&WRONG_CONSTANT, arg_expr, f.span(arg_expr).0, msg);
        }
    }
}
