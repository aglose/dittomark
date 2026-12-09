//! lint's `FileEndsWithDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FileEndsWithDetector.kt`.
//! Issues:
//! - FileEndsWithExt: File endsWith on file extensions (kotlin-semantic)

use super::deprecated_since_api::qualified_call_offset;
use super::types::Typed;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::stub::NONE;
use crate::sem::{ty, Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static FILE_ENDS_WITH_EXT: RuleMeta = RuleMeta {
    id: "FileEndsWithExt",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&FILE_ENDS_WITH_EXT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::NameRef]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        match f.tree.k(node) {
            K::Call => check_ends_with_call(cx, node, out),
            K::NameRef if f.text(node) == b"extension" => check_extension_ref(cx, node, out),
            _ => {}
        }
    }
}

fn is_extension(s: &str) -> bool {
    s.starts_with('.') && s.encode_utf16().count() <= 10 && !s.starts_with("..") && !s.contains(' ')
}

fn check_ends_with_call(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    if psi::callee_name(f, call) != Some(b"endsWith") {
        return;
    }
    let Some(is_file_ext_ends_with) = cx.for_all_callees(call, |_cx, callee| {
        let sig = &callee.sig;
        let ok = sig.kind == SigKind::Fun
            && sig.name.as_ref() == "endsWith"
            && sig.owner.as_ref() == "kotlin.io"
            && sig.recv.as_ref().and_then(ty::fq_of) == Some("java.io.File")
            && sig.params.len() == 1
            && ty::fq_of(&sig.params[0].ty) == Some("kotlin.String");
        Some(ok)
    }) else {
        return;
    };
    if !is_file_ext_ends_with {
        return;
    }
    let Some(last_arg) = psi::value_args(f, call).last().and_then(|a| psi::arg_expression(f, a)) else {
        return;
    };
    let Some(ext) = eval_const_string(cx, last_arg, 0) else { return };
    if !is_extension(&ext) {
        return;
    }
    let recv = cx
        .sem
        .call_receiver(call)
        .map(|r| psi::deparenthesize(f, r))
        .filter(|&r| f.tree.k(r) == K::NameRef)
        .map(|r| f.text_str(r).trim_matches('`'))
        .unwrap_or("file");
    out.report(
        &FILE_ENDS_WITH_EXT,
        call,
        qualified_call_offset(f, call),
        format!("`File.endsWith` compares whole filenames, not just file extensions; did you mean `{recv}.path.endsWith(\"{ext}\")` ?"),
    );
}

fn check_extension_ref(cx: &mut Typed, name_ref: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let Some(parent) = tree.parent_of(name_ref) else { return };
    match tree.k(parent) {
        K::DotQualified | K::SafeQualified if tree.last_child(parent) == Some(name_ref) => {
            let Some(recv) = tree.first_child(parent) else { return };
            let rty = cx.sem.type_of(recv);
            if ty::fq_of(&rty) != Some("java.io.File") {
                return;
            }
            let (mems, complete) = cx.sem.members(&rty, "extension");
            if !complete || !mems.is_empty() {
                return;
            }
            // Walk up qualified chain: lint only inspects `.startsWith(...)` when parent is a
            // `UQualifiedReferenceExpression`, never `==` / `!=` on `file.extension`.
            let mut outermost = parent;
            while let Some(up) = tree.parent_of(outermost) {
                if matches!(tree.k(up), K::DotQualified | K::SafeQualified) && tree.first_child(up) == Some(outermost) {
                    outermost = up;
                } else {
                    break;
                }
            }
            if outermost == parent {
                return;
            }
            let Some(sel) = tree.last_child(outermost).filter(|&c| tree.k(c) == K::Call) else {
                return;
            };
            if psi::callee_name(f, sel) != Some(b"startsWith") {
                return;
            }
            if let Some(arg) = psi::value_args(f, sel).last().and_then(|a| psi::arg_expression(f, a)) {
                check_extension_arg(cx, arg, out);
            }
        }
        K::Binary if matches!(f.op_kind(parent), T::EqEq | T::ExclEq) && tree.first_child(parent) == Some(name_ref) => {
            // Unqualified `extension == ".txt"` (inside `with(file)` or `fun File.f()`): verify
            // implicit receiver is `java.io.File` and not shadowed.
            let this_ty = cx.sem.this_type(name_ref);
            if ty::fq_of(&this_ty) != Some("java.io.File") {
                return;
            }
            if let Some(rhs) = tree.last_child(parent) {
                check_extension_arg(cx, rhs, out);
            }
        }
        _ => {}
    }
}

fn check_extension_arg(cx: &mut Typed, expr: u32, out: &mut Sink) {
    let Some(s) = eval_const_string(cx, expr, 0) else { return };
    if !is_extension(&s) {
        return;
    }
    let f = cx.f;
    out.report(
        &FILE_ENDS_WITH_EXT,
        expr,
        f.span(expr).0,
        format!("`File.extension` does not include the leading dot; did you mean \"{}\" ?", &s[1..]),
    );
}

pub(super) fn eval_const_string(cx: &mut Typed, expr: u32, depth: u8) -> Option<String> {
    if depth > 8 {
        return None;
    }
    let f = cx.f;
    let tree = f.tree;
    let e = psi::deparenthesize(f, expr);
    match tree.k(e) {
        K::StringTemplate => {
            if let Some(raw) = psi::plain_string(f, e) {
                let text = std::str::from_utf8(raw).ok()?;
                return Some(unescape_plain(f, e, text));
            }
            // Evaluate simple template entries when constant.
            let mut out = String::new();
            for c in tree.children(e) {
                match tree.k(c) {
                    K::LiteralStringEntry => out.push_str(f.text_str(c)),
                    K::EscapeStringEntry => {
                        let s = f.text_str(c);
                        out.push_str(&unescape_plain(f, e, s));
                    }
                    K::ShortTemplateEntry | K::LongTemplateEntry => {
                        let inner = tree.first_child(c)?;
                        out.push_str(&eval_const_string(cx, inner, depth + 1)?);
                    }
                    _ => return None,
                }
            }
            Some(out)
        }
        K::Binary if f.op_kind(e) == T::Plus => {
            let l = tree.first_child(e)?;
            let r = tree.last_child(e)?;
            let ls = eval_const_string(cx, l, depth + 1)?;
            let rs = eval_const_string(cx, r, depth + 1)?;
            Some(format!("{ls}{rs}"))
        }
        K::NameRef => {
            let name = f.text(e);
            match cx.sem.resolve_value(e, name) {
                Val::Local(Local::Var(decl)) if f.tree.k(decl) == K::Property && f.own_token(decl, T::Val).is_some() => {
                    let init = psi::initializer(f, decl)?;
                    eval_const_string(cx, init, depth + 1)
                }
                Val::Member(m) if (m.sig.flags & crate::sem::stub::flag::CONST) != 0 => {
                    eval_member_const_string(cx, &m.sig.owner, &m.sig.name)
                }
                Val::Top(sigs) if sigs.len() == 1 && (sigs[0].flags & crate::sem::stub::flag::CONST) != 0 => {
                    eval_top_const_string(cx, &sigs[0], depth + 1)
                }
                _ => None,
            }
        }
        K::DotQualified => {
            let (recv, sel) = psi::qualified_parts(f, e)?;
            if tree.k(sel) != K::NameRef {
                return None;
            }
            let rty = cx.sem.qualifier(recv);
            if let crate::sem::infer::Qual::Class(fq) = rty {
                let sname = f.text_str(sel).trim_matches('`');
                return eval_member_const_string(cx, &fq, sname);
            }
            None
        }
        _ => None,
    }
}

fn unescape_plain(f: &KtFile, tmpl: u32, raw: &str) -> String {
    if f.text(tmpl).starts_with(b"\"\"\"") || !raw.contains('\\') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('b') => out.push('\x08'),
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('\'') => out.push('\''),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('$') => out.push('$'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn eval_member_const_string(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<String> {
    if let Some(anns) = cx.sem.w.cp.class_anns(owner_fq) {
        for m in anns.members.iter().flatten() {
            if &*m.name == name {
                if let Some(crate::classpath::Const::Str(s)) = &m.constant {
                    return Some(s.to_string());
                }
            }
        }
    }
    if let Some(crate::sem::Cls::Proj(cid)) = cx.sem.class(owner_fq) {
        let fs = &cx.sem.w.files[cid.0 as usize];
        let cdecl = &fs.decls[cid.1 as usize];
        for &child in &cdecl.children {
            let d = &fs.decls[child as usize];
            if &*d.name == name && (d.flags & crate::sem::stub::flag::CONST) != 0 && d.node != NONE && fs.file == cx.sem.fs.file {
                if let Some(init) = psi::initializer(cx.f, d.node) {
                    return eval_const_string(cx, init, 1);
                }
            }
        }
    }
    None
}

fn eval_top_const_string(cx: &mut Typed, sig: &crate::sem::Sig, depth: u8) -> Option<String> {
    let decl_id = sig.decl?;
    let fs = &cx.sem.w.files[decl_id.0 as usize];
    let decl = &fs.decls[decl_id.1 as usize];
    if decl.node != NONE && fs.file == cx.sem.fs.file {
        let init = psi::initializer(cx.f, decl.node)?;
        return eval_const_string(cx, init, depth);
    }
    None
}
