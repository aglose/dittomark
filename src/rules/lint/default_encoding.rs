//! lint's `DefaultEncodingDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DefaultEncodingDetector.kt`.
//! Issues:
//! - DefaultEncoding: Using Default Character Encoding (kotlin-semantic, opt-in, non-Android only)
//!
//! Reports calls to JDK APIs that implicitly use the platform default character encoding
//! (`String.getBytes`, `ByteArrayOutputStream.toString`, and constructors of `String`,
//! `FileReader`, `FileWriter`, `InputStreamReader`, `OutputStreamWriter`, `PrintWriter`,
//! `Scanner`) in non-Android projects (`Constraints.notAndroidProject()`).

use super::types::{Callee, Typed};
use crate::rules::prelude::*;
use crate::sem::ty;
use crate::sem::SigKind;

pub const IMPLEMENTED: bool = true;

pub static DEFAULT_ENCODING: RuleMeta = RuleMeta {
    id: "DefaultEncoding",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&DEFAULT_ENCODING];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// Marks that an `AndroidManifest.xml` exists in a module/project.
const HAS_MANIFEST: u16 = 1;
/// Candidate finding from a Kotlin file: `a` = formatted message.
const CANDIDATE: u16 = 2;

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

fn is_string_fq(fq: &str) -> bool {
    matches!(fq, "java.lang.String" | "kotlin.String")
}

fn is_byte_array_fq(fq: &str) -> bool {
    matches!(fq, "kotlin.ByteArray" | "byte[]")
}

fn is_int_fq(fq: &str) -> bool {
    matches!(fq, "kotlin.Int" | "int" | "java.lang.Integer")
}

/// Whether any argument is a `Charset`, or (at index >= `min_string_index`) a `String`.
/// Returns `None` when an argument type is unknown so we never over-report.
fn have_charset(cx: &mut Typed, args: &[u32], min_string_index: usize) -> Option<bool> {
    for (i, &arg) in args.iter().enumerate() {
        let t = cx.sem.type_of(arg);
        let fq = ty::fq_of(&t)?;
        if fq.starts_with("java.nio.charset.Charset") {
            return Some(true);
        }
        if i >= min_string_index && is_string_fq(fq) {
            return Some(true);
        }
    }
    Some(false)
}

/// Evaluate a plain string literal (no interpolation, no casts) to check if every UTF-16 code unit <= 128.
fn is_ascii_string_literal(f: &KtFile, expr: u32) -> bool {
    let e = deparenthesize(f, expr);
    if f.tree.k(e) != K::StringTemplate {
        return false;
    }
    let Some(raw) = plain_string(f, e) else { return false };
    let Ok(s) = std::str::from_utf8(raw) else { return false };
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let Ok(code) = u32::from_str_radix(&hex, 16) else { return false };
                    if code > 128 {
                        return false;
                    }
                }
                Some(_) => {}
                None => return false,
            }
        } else if (c as u32) > 128 {
            return false;
        }
    }
    true
}

/// Whether `call_expr` (a `FileReader`/`FileWriter`/`InputStreamReader`/`OutputStreamWriter`
/// constructor call) is immediately wrapped by a `java.io.Buffered*` constructor call.
fn is_wrapped_in_buffered(cx: &mut Typed, loc_node: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let mut cur = tree.parent_of(loc_node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Parenthesized => cur = tree.parent_of(p),
            K::ValueArgument => {
                let Some(val_list) = tree.parent_of(p).filter(|&x| tree.k(x) == K::ValueArgumentList) else {
                    return false;
                };
                let Some(outer_call) = tree.parent_of(val_list).filter(|&x| tree.k(x) == K::Call) else {
                    return false;
                };
                let Ok(cands) = cx.callees(outer_call) else { return false };
                return !cands.is_empty()
                    && cands.iter().all(|c| c.sig.owner.starts_with("java.io.Buffered"));
            }
            _ => return false,
        }
    }
    false
}

fn kotlin_reader_writer_suggestion(cx: &mut Typed, loc_node: u32, args: &[u32], is_reader: bool) -> String {
    let buffered = is_wrapped_in_buffered(cx, loc_node);
    let method = match (is_reader, buffered) {
        (true, true) => "bufferedReader",
        (true, false) => "reader",
        (false, true) => "bufferedWriter",
        (false, false) => "writer",
    };
    let prefix = if args.len() == 1 {
        let a = deparenthesize(cx.f, args[0]);
        if cx.f.tree.k(a) == K::NameRef {
            format!("{}.", cx.f.text_str(a).trim_matches('`'))
        } else {
            String::new()
        }
    } else {
        String::new()
    };
    format!("replace with `{prefix}{method}()` (uses UTF-8)")
}

fn check_callee(cx: &mut Typed, call: u32, loc_node: u32, written: &str, args: &[u32], callee: &Callee) -> Option<Option<String>> {
    let sig = &callee.sig;
    match sig.kind {
        SigKind::Fun => {
            if !sig.member {
                return Some(None);
            }
            if &*sig.name == "toString" && args.is_empty() && &*sig.owner == "java.io.ByteArrayOutputStream" {
                return Some(Some(
                    "This string will be decoded with the default system encoding instead of a specific charset which is usually a mistake; add `Charsets.UTF_8`?".to_string(),
                ));
            }
            if &*sig.name == "getBytes" && is_string_fq(&sig.owner) {
                if have_charset(cx, args, 0)? {
                    return Some(None);
                }
                if let Some(recv) = cx.sem.call_receiver(call) {
                    if is_ascii_string_literal(cx.f, recv) {
                        return Some(None);
                    }
                }
                return Some(Some(
                    "This string will be interpreted with the default system encoding instead of a specific charset which is usually a mistake; replace with `encodeToByteArray()`?".to_string(),
                ));
            }
            Some(None)
        }
        SigKind::Ctor => match &*sig.owner {
            "java.lang.String" => {
                let Some(&a0) = args.first() else { return Some(None) };
                let t0 = cx.sem.type_of(a0);
                let fq0 = ty::fq_of(&t0)?;
                if !is_byte_array_fq(fq0) {
                    return Some(None);
                }
                if have_charset(cx, args, 1)? {
                    return Some(None);
                }
                let params_match = match sig.params.as_slice() {
                    [p0] => ty::fq_of(&p0.ty).is_some_and(is_byte_array_fq),
                    [p0, p1, p2] => {
                        ty::fq_of(&p0.ty).is_some_and(is_byte_array_fq)
                            && ty::fq_of(&p1.ty).is_some_and(is_int_fq)
                            && ty::fq_of(&p2.ty).is_some_and(is_int_fq)
                    }
                    _ => false,
                };
                let suggestion = if params_match {
                    format!("add charset argument, `{written}(..., UTF_8)`")
                } else {
                    "add `Charsets.UTF_8`".to_string()
                };
                Some(Some(format!(
                    "This string will be interpreted with the default system encoding instead of a specific charset which is usually a mistake; {suggestion}?"
                )))
            }
            "java.io.FileReader" | "java.io.FileWriter" => {
                if have_charset(cx, args, 1)? {
                    return Some(None);
                }
                if args.len() == 1 {
                    let t0 = cx.sem.type_of(args[0]);
                    if ty::fq_of(&t0) == Some("java.io.FileDescriptor") {
                        return Some(None);
                    }
                }
                let is_reader = &*sig.owner == "java.io.FileReader";
                let rw = if is_reader { "read" } else { "written" };
                let first_is_file = sig
                    .params
                    .first()
                    .and_then(|p| ty::fq_of(&p.ty))
                    == Some("java.io.File");
                let suggestion = if first_is_file {
                    kotlin_reader_writer_suggestion(cx, loc_node, args, is_reader)
                } else {
                    "add `Charsets.UTF_8`".to_string()
                };
                Some(Some(format!(
                    "This file will be {rw} with the default system encoding instead of a specific charset which is usually a mistake; {suggestion}?"
                )))
            }
            "java.io.InputStreamReader" | "java.io.OutputStreamWriter" => {
                if have_charset(cx, args, 1)? {
                    return Some(None);
                }
                let is_reader = &*sig.owner == "java.io.InputStreamReader";
                let simple = if is_reader { "InputStreamReader" } else { "OutputStreamWriter" };
                let suggestion = kotlin_reader_writer_suggestion(cx, loc_node, args, is_reader);
                Some(Some(format!(
                    "This `{simple}` will use the default system encoding instead of a specific charset which is usually a mistake; {suggestion}?"
                )))
            }
            "java.io.PrintWriter" => {
                let Some(&a0) = args.first() else { return Some(None) };
                let t0 = cx.sem.type_of(a0);
                let fq0 = ty::fq_of(&t0)?;
                let matches_first = is_string_fq(fq0)
                    || fq0 == "java.io.File"
                    || fq0.ends_with("Stream")
                    || cx.is_subclass_of(fq0, "java.io.OutputStream");
                if !matches_first {
                    return Some(None);
                }
                if have_charset(cx, args, 1)? {
                    return Some(None);
                }
                Some(Some(format!(
                    "This `PrintWriter` will use the default system encoding instead of a specific charset which is usually a mistake; add charset argument, `{written}(..., UTF_8)`?"
                )))
            }
            "java.util.Scanner" => {
                let p0_fq = sig.params.first().and_then(|p| ty::fq_of(&p.ty));
                let matches_first = matches!(
                    p0_fq,
                    Some(
                        "java.nio.channels.ReadableByteChannel"
                            | "java.nio.file.Path"
                            | "java.io.File"
                            | "java.io.InputStream"
                    )
                );
                if !matches_first {
                    return Some(None);
                }
                if have_charset(cx, args, 1)? {
                    return Some(None);
                }
                Some(Some(format!(
                    "This `Scanner` will use the default system encoding instead of a specific charset which is usually a mistake; add charset argument, `{written}(..., UTF_8)`?"
                )))
            }
            _ => Some(None),
        },
        SigKind::Prop => Some(None),
    }
}

fn is_candidate_name(f: &KtFile, name: &str) -> bool {
    if matches!(
        name,
        "getBytes"
            | "toString"
            | "String"
            | "FileReader"
            | "FileWriter"
            | "InputStreamReader"
            | "OutputStreamWriter"
            | "PrintWriter"
            | "Scanner"
    ) {
        return true;
    }
    imports(f).into_iter().any(|imp| {
        imp.alias.is_some_and(|a| a == name.as_bytes())
            && matches!(
                imp.last(),
                b"String"
                    | b"FileReader"
                    | b"FileWriter"
                    | b"InputStreamReader"
                    | b"OutputStreamWriter"
                    | b"PrintWriter"
                    | b"Scanner"
            )
    })
}

fn is_jvm_non_android_gradle_module(p: &Project, module: u32) -> bool {
    if p.module_info
        .get(module as usize)
        .is_some_and(|i| matches!(i.kind, ModuleKind::Application | ModuleKind::Library))
    {
        return false;
    }
    if p.own(HAS_MANIFEST)
        .iter()
        .any(|m| p.module(m.file) == module)
    {
        return false;
    }
    let mut has_jvm = false;
    for pl in p.core(core::GRADLE_PLUGIN) {
        if p.module(pl.file) != module {
            continue;
        }
        let id = p.str(pl.a);
        if id.starts_with("com.android.") {
            return false;
        }
        if matches!(
            id,
            "java" | "java-library" | "application" | "kotlin-jvm" | "org.jetbrains.kotlin.jvm" | "jvm"
        ) {
            has_jvm = true;
        }
    }
    has_jvm
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if let Some(root) = f.root() {
            out.fact(HAS_MANIFEST, root, f.elem(root).start, b"", b"", b"", 0);
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        let written = f.text_str(callee_node).trim_matches('`');
        if !is_candidate_name(f, written) {
            return;
        }

        let mut args = Vec::new();
        for a in value_args(f, call) {
            let Some(e) = arg_expression(f, a) else { return };
            args.push(e);
        }
        let loc_node = call_loc_node(f, call);
        let written_owned = written.to_string();
        let Ok(mut callees) = cx.callees(call) else { return };
        if callees.iter().any(|c| c.sig.member) {
            callees.retain(|c| c.sig.member);
        }
        let mut msg: Option<Option<String>> = None;
        for callee in &callees {
            let Some(m) = check_callee(cx, call, loc_node, &written_owned, &args, callee) else {
                return;
            };
            match &msg {
                None => msg = Some(m),
                Some(prev) if *prev == m => {}
                Some(_) => return,
            }
        }
        let Some(Some(msg)) = msg else { return };
        out.fact(CANDIDATE, loc_node, f.span(loc_node).0, msg.as_bytes(), b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&DEFAULT_ENCODING) {
            return;
        }
        let cands = p.own(CANDIDATE);
        if cands.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();
        let cli_is_android = !gradle && !p.own(HAS_MANIFEST).is_empty();
        if cli_is_android {
            return;
        }
        for c in cands {
            if gradle && !is_jvm_non_android_gradle_module(p, p.module(c.file)) {
                continue;
            }
            out.report(&DEFAULT_ENCODING, c, p.str(c.a).to_string());
        }
    }
}
