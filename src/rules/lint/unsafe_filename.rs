//! lint's `UnsafeFilenameDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeFilenameDetector.kt`.
//! Issues:
//! - UnsanitizedFilenameFromContentProvider: Trusting ContentProvider filenames without any sanitization (kotlin-semantic)
//!
//! Tracks `Cursor.getColumnIndex("_display_name")` / `getColumnIndexOrThrow("_display_name")`
//! (including constants such as `OpenableColumns.DISPLAY_NAME`) through `Cursor.getString(idx)`
//! into `java.io.File` (or subclass) constructors. Any receiver call or non-`File` argument use
//! of the filename before a `File` constructor marks it as potentially sanitized.

use super::intent_null_action::method_of;
use super::types::Typed;
use crate::classpath::Const;
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::{Qual, Val};
use crate::sem::{ty, Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static UNSANITIZED_FILENAME_FROM_CONTENT_PROVIDER: RuleMeta = RuleMeta {
    id: "UnsanitizedFilenameFromContentProvider",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSANITIZED_FILENAME_FROM_CONTENT_PROVIDER];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const CURSOR: &str = "android.database.Cursor";
const FILE: &str = "java.io.File";
const DISPLAY_NAME: &str = "_display_name";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = callee_name(f, call) else {
            return;
        };
        if !matches!(name, b"getColumnIndex" | b"getColumnIndexOrThrow") {
            return;
        }
        if method_of(f, call).is_none() {
            return;
        }
        let is_cursor_method = cx.for_all_callees(call, |cx, callee| {
            Some(
                callee.sig.kind == SigKind::Fun
                    && callee.sig.member
                    && cx.is_subclass_of(&callee.sig.owner, CURSOR)
                    && callee.sig.params.len() == 1
                    && ty::fq_of(&callee.sig.params[0].ty) == Some("kotlin.String"),
            )
        });
        if is_cursor_method != Some(true) {
            return;
        }
        let Some(first_arg) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) else {
            return;
        };
        if eval_string_const(cx, first_arg, 0).as_deref() != Some(DISPLAY_NAME) {
            return;
        }

        // Step 1: track the column index expression to `Cursor.getString(int)` calls.
        let idx_expr = call_root_expr(f, call);
        let mut get_string_calls = Vec::new();
        if collect_get_string_calls(cx, idx_expr, &mut get_string_calls, 0).is_err() {
            return;
        }

        // Step 2: for each `getString` call, track filename flow to `File` constructors.
        for gs_call in get_string_calls {
            let gs_expr = call_root_expr(cx.f, gs_call);
            let mut events = Vec::new();
            if collect_filename_events(cx, gs_expr, &mut events, 0).is_err() {
                continue;
            }
            events.sort_by_key(|ev| ev.order);
            let mut sanitized = false;
            for ev in events {
                match ev.kind {
                    EventKind::Sanitized => sanitized = true,
                    EventKind::FileCtor { ref_expr } => {
                        if !sanitized {
                            let text = cx.f.text_str(ref_expr);
                            let msg = format!(
                                "Using `{text}` is unsafe as it is a filename obtained directly from a `ContentProvider`. You should sanitize it before using it for creating a `File`."
                            );
                            out.report(
                                &UNSANITIZED_FILENAME_FROM_CONTENT_PROVIDER,
                                ref_expr,
                                cx.f.span(ref_expr).0,
                                msg,
                            );
                        }
                    }
                }
            }
        }
    }
}

/// Evaluate a constant `String` expression (literal, library `static final String` field,
/// local `val`, or project `const val` / `val` initialized to a string constant).
pub(super) fn eval_string_const(cx: &mut Typed, e: u32, depth: u8) -> Option<String> {
    if depth > 8 {
        return None;
    }
    let f = cx.f;
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::StringTemplate => {
            let s = psi::plain_string(f, e)?;
            let s = std::str::from_utf8(s).ok()?;
            Some(unescape_kotlin_string(s))
        }
        K::Binary if f.op_text(e) == b"+" => {
            let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (l, r) = (kids.next()?, kids.next()?);
            let mut a = eval_string_const(cx, l, depth + 1)?;
            let b = eval_string_const(cx, r, depth + 1)?;
            a.push_str(&b);
            Some(a)
        }
        K::NameRef => {
            let name = f.text(e);
            match cx.sem.resolve_value(e, name) {
                Val::Local(Local::Var(node)) => {
                    if f.tree.k(node) == K::Property {
                        let init = psi::initializer(f, node)?;
                        eval_string_const(cx, init, depth + 1)
                    } else {
                        None
                    }
                }
                Val::Member(mem) => {
                    if let Some(id) = mem.sig.decl {
                        eval_proj_string_decl(cx, id, depth + 1)
                    } else {
                        lib_string_const(cx, &mem.sig.owner, &mem.sig.name)
                    }
                }
                Val::Top(sigs) => {
                    if sigs.len() == 1 {
                        let sig = &sigs[0];
                        if let Some(id) = sig.decl {
                            eval_proj_string_decl(cx, id, depth + 1)
                        } else {
                            None
                        }
                    } else {
                        None
                    }
                }
                Val::NodeMember(node) => {
                    if f.tree.k(node) == K::Property {
                        let init = psi::initializer(f, node)?;
                        eval_string_const(cx, init, depth + 1)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let sel_name = f.text_str(sel).trim_matches('`');
            let owner_fq = match cx.sem.qualifier(recv) {
                Qual::Class(fq) => fq,
                Qual::Value => ty::fq_of(&cx.sem.type_of(recv))?.into(),
                _ => return None,
            };
            // Check library class hierarchy (for interface constants like OpenableColumns.DISPLAY_NAME).
            if let Some(s) = lib_string_const(cx, &owner_fq, sel_name) {
                return Some(s);
            }
            // Check project class / companion object declarations.
            if let Some(id) = cx.sem.w.classifier(&owner_fq) {
                if let Some(s) = proj_class_string_const(cx, id, sel_name, depth + 1) {
                    return Some(s);
                }
            }
            None
        }
        _ => None,
    }
}

fn unescape_kotlin_string(s: &str) -> String {
    if !s.contains('\\') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some('"') => out.push('"'),
                Some('\'') => out.push('\''),
                Some('$') => out.push('$'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn lib_string_const(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<String> {
    let lin = cx.sem.lin(owner_fq);
    for t in lin.items.iter() {
        let Some(fq) = ty::fq_of(t) else { continue };
        if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
            for m in ca.members.iter().flatten() {
                if &*m.name == name {
                    if let Some(Const::Str(s)) = &m.constant {
                        return Some(s.to_string());
                    }
                }
            }
        }
    }
    None
}

fn proj_class_string_const(cx: &mut Typed, class_id: crate::sem::stub::DeclId, name: &str, depth: u8) -> Option<String> {
    let fs = &cx.sem.w.files[class_id.0 as usize];
    let decl = &fs.decls[class_id.1 as usize];
    for &child in &decl.children {
        let cd = &fs.decls[child as usize];
        if cd.kind == crate::sem::stub::DeclKind::Prop && &*cd.name == name {
            return eval_proj_string_decl(cx, (class_id.0, child), depth);
        }
        if cd.kind == crate::sem::stub::DeclKind::Companion {
            for &gc in &cd.children {
                let gcd = &fs.decls[gc as usize];
                if gcd.kind == crate::sem::stub::DeclKind::Prop && &*gcd.name == name {
                    return eval_proj_string_decl(cx, (class_id.0, gc), depth);
                }
            }
        }
    }
    None
}

fn eval_proj_string_decl(cx: &mut Typed, id: crate::sem::stub::DeclId, depth: u8) -> Option<String> {
    if depth > 8 {
        return None;
    }
    // Same file: evaluate directly without re-parsing.
    if cx.sem.w.file_index(cx.sem.fs.file) == Some(id.0) {
        let node = cx.sem.w.decl(id).node;
        let init = psi::initializer(cx.f, node)?;
        return eval_string_const(cx, init, depth + 1);
    }
    // Other project file: parse initializer literal.
    let fs = &cx.sem.w.files[id.0 as usize];
    let decl = &fs.decls[id.1 as usize];
    let mut ws = KtWorkspace::default();
    ws.parse(&fs.src);
    let other = KtFile::new("", &fs.src, &ws.lexed, &ws.tree);
    if decl.node >= other.tree.len() {
        return None;
    }
    let init = deparenthesize(&other, psi::initializer(&other, decl.node)?);
    if other.tree.k(init) == K::StringTemplate {
        let s = psi::plain_string(&other, init)?;
        let s = std::str::from_utf8(s).ok()?;
        return Some(unescape_kotlin_string(s));
    }
    None
}

/// If `call` is the selector of a `DotQualified` / `SafeQualified` (`cursor.getString(...)`),
/// return that qualified expression; otherwise return `call`.
fn call_root_expr(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(call) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call) {
            return p;
        }
    }
    call
}

struct Bail;

fn is_assignment(f: &KtFile, b: u32) -> bool {
    matches!(
        f.op_kind(b),
        T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq
    )
}

/// Step 1: track the result of `getColumnIndex*("_display_name")` to `Cursor.getString(int)` calls.
fn collect_get_string_calls(cx: &mut Typed, e: u32, out: &mut Vec<u32>, depth: u32) -> Result<(), Bail> {
    if depth > 24 {
        return Err(Bail);
    }
    let f = cx.f;
    let tree = f.tree;
    let Some(p) = tree.parent_of(e) else {
        return Ok(());
    };
    match tree.k(p) {
        K::Parenthesized => collect_get_string_calls(cx, p, out, depth + 1),
        K::Postfix if f.op_kind(p) == T::ExclExcl => collect_get_string_calls(cx, p, out, depth + 1),
        K::ValueArgument => {
            let Some(call) = tree.parent_of(p).and_then(|l| tree.parent_of(l)) else {
                return Ok(());
            };
            if tree.k(call) != K::Call || callee_name(f, call) != Some(b"getString") {
                return Ok(());
            }
            let is_cursor_get_string = cx.for_all_callees(call, |cx, callee| {
                Some(
                    callee.sig.kind == SigKind::Fun
                        && callee.sig.member
                        && cx.is_subclass_of(&callee.sig.owner, CURSOR)
                        && callee.sig.params.len() == 1
                        && ty::fq_of(&callee.sig.params[0].ty) == Some("kotlin.Int"),
                )
            });
            if is_cursor_get_string == Some(true) && !out.contains(&call) {
                out.push(call);
            }
            Ok(())
        }
        K::Property if initializer(f, p) == Some(e) => {
            let Some(block) = tree.parent_of(p).filter(|&b| tree.k(b) == K::Block) else {
                return Ok(());
            };
            if tree.child(p, K::PropertyDelegate).is_some() {
                return Ok(());
            }
            let Some(name) = f.name(p) else { return Ok(()) };
            let from = tree.end[p as usize];
            let to = tree.end[block as usize];
            let uses = find_local_uses(f, name, from, to)?;
            for u in uses {
                collect_get_string_calls(cx, u, out, depth + 1)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

struct FilenameEvent {
    order: u32,
    kind: EventKind,
}

enum EventKind {
    Sanitized,
    FileCtor { ref_expr: u32 },
}

/// Step 2: track the filename returned by `Cursor.getString(idx)`.
fn collect_filename_events(cx: &mut Typed, e: u32, out: &mut Vec<FilenameEvent>, depth: u32) -> Result<(), Bail> {
    if depth > 24 {
        return Err(Bail);
    }
    let f = cx.f;
    let tree = f.tree;
    let Some(p) = tree.parent_of(e) else {
        return Ok(());
    };
    match tree.k(p) {
        K::Parenthesized => collect_filename_events(cx, p, out, depth + 1),
        K::Postfix if f.op_kind(p) == T::ExclExcl => collect_filename_events(cx, p, out, depth + 1),
        K::DotQualified | K::SafeQualified if tree.first_child(p) == Some(e) => {
            let Some(sel) = tree.last_child(p) else {
                return Ok(());
            };
            if tree.k(sel) == K::Call {
                out.push(FilenameEvent {
                    order: f.span(p).0,
                    kind: EventKind::Sanitized,
                });
            }
            Ok(())
        }
        K::ValueArgument => {
            let Some(call) = tree.parent_of(p).and_then(|l| tree.parent_of(l)) else {
                return Ok(());
            };
            if tree.k(call) != K::Call {
                return Ok(());
            }
            let is_file_ctor = cx.for_all_callees(call, |cx, callee| {
                Some(callee.sig.kind == SigKind::Ctor && cx.is_subclass_of(&callee.sig.owner, FILE))
            });
            match is_file_ctor {
                Some(true) => {
                    out.push(FilenameEvent {
                        order: f.span(e).0,
                        kind: EventKind::FileCtor { ref_expr: e },
                    });
                }
                Some(false) => {
                    out.push(FilenameEvent {
                        order: f.span(e).0,
                        kind: EventKind::Sanitized,
                    });
                }
                None => {
                    // Unresolved call: conservatively treat as potentially sanitized so we never over-report.
                    out.push(FilenameEvent {
                        order: f.span(e).0,
                        kind: EventKind::Sanitized,
                    });
                }
            }
            Ok(())
        }
        K::Property if initializer(f, p) == Some(e) => {
            let Some(block) = tree.parent_of(p).filter(|&b| tree.k(b) == K::Block) else {
                return Ok(());
            };
            if tree.child(p, K::PropertyDelegate).is_some() {
                return Ok(());
            }
            let Some(name) = f.name(p) else { return Ok(()) };
            let from = tree.end[p as usize];
            let to = tree.end[block as usize];
            let uses = find_local_uses(f, name, from, to)?;
            for u in uses {
                collect_filename_events(cx, u, out, depth + 1)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn find_local_uses(f: &KtFile, name: &[u8], from: u32, to: u32) -> Result<Vec<u32>, Bail> {
    let mut uses = Vec::new();
    for x in from..to {
        match f.tree.k(x) {
            K::Property | K::ValueParameter | K::DestructuringEntry | K::Fun | K::Class | K::ObjectDeclaration
                if f.name(x) == Some(name) =>
            {
                return Err(Bail);
            }
            K::NameRef if f.text(x) == name => {
                let p = f.tree.parent_of(x).ok_or(Bail)?;
                match f.tree.k(p) {
                    K::DotQualified | K::SafeQualified if f.tree.first_child(p) != Some(x) => {}
                    K::ValueArgumentName | K::CallableRef | K::TypeReference | K::UserType | K::LabelQualifier => {}
                    K::Call if f.tree.first_child(p) == Some(x) => return Err(Bail),
                    K::Binary if f.tree.first_child(p) == Some(x) && is_assignment(f, p) => return Err(Bail),
                    _ => uses.push(x),
                }
            }
            _ => {}
        }
    }
    Ok(uses)
}
