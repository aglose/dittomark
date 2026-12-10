//! lint's `DiscouragedDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/DiscouragedDetector.kt`.
//! Issues:
//! - DiscouragedApi: Using discouraged APIs (xml + kotlin-semantic)

use super::deprecated_since_api::{find_proj_decl_ann, qualified_call_offset};
use super::types::{Callee, Origin as AnnOrigin, Typed};
use crate::classpath::{Ann, AnnValue, CallableKind};
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::Val;
use crate::sem::ty::{self, Env, Ty};
use crate::sem::{Cls, SigKind};

pub const IMPLEMENTED: bool = true;

pub static DISCOURAGED_API: RuleMeta = RuleMeta {
    id: "DiscouragedApi",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &["ResourceType"],
};

pub static ISSUES: &[&RuleMeta] = &[&DISCOURAGED_API];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const ANN: &[&str] = &["androidx.annotation.Discouraged"];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_XML
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["minAspectRatio", "maxAspectRatio", "screenOrientation", "resizeableActivity"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if !f.is_android(a) {
            return;
        }
        let msg = match f.local(a) {
            b"minAspectRatio" | b"maxAspectRatio" => {
                "Should not restrict activity to maximum or minimum aspect ratio. This may not be suitable for different form factors, causing the app to be letterboxed."
            }
            b"screenOrientation" => {
                "Should not restrict activity to fixed orientation. This may not be suitable for different form factors, causing the app to be letterboxed."
            }
            b"resizeableActivity" if f.value(a).as_ref() == b"false" => {
                "Activity should not be non-resizable. With this setting, apps cannot be used in multi-window or free form mode."
            }
            _ => return,
        };
        out.report_attr(&DISCOURAGED_API, e, a, msg);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call, K::Fun, K::SuperTypeEntry, K::SuperTypeCallEntry, K::CallableRef, K::NameRef]
    }

    fn wanted_annotations(&self) -> &'static [&'static [&'static str]] {
        &[ANN]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        if cx.is_test_source() {
            return;
        }
        let f = cx.f;
        match f.tree.k(node) {
            K::Call => {
                check_schedule_at_fixed_rate(cx, node, out);
                check_discouraged_call(cx, node, out);
            }
            K::Fun => check_discouraged_override(cx, node, out),
            K::SuperTypeEntry | K::SuperTypeCallEntry => check_discouraged_supertype(cx, node, out),
            K::CallableRef => check_discouraged_callable_ref(cx, node, out),
            K::NameRef => check_discouraged_field_ref(cx, node, out),
            _ => {}
        }
    }
}

fn is_android_project(cx: &Typed) -> bool {
    let Some(model) = cx.model() else {
        return true;
    };
    let rel = cx.f.path.replace('\\', "/");
    let dir = model
        .modules
        .iter()
        .filter(|m| {
            m.dir == "." || rel == m.dir || rel.starts_with(&format!("{}/", m.dir))
        })
        .max_by_key(|m| if m.dir == "." { 0 } else { m.dir.len() });
    let Some(m) = dir else {
        return true;
    };
    m.kind.is_some() || !m.boot.is_empty()
}

fn check_schedule_at_fixed_rate(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    if psi::callee_name(f, call) != Some(b"scheduleAtFixedRate") {
        return;
    }
    if !is_android_project(cx) {
        return;
    }
    let Some(replacement) = cx.for_all_callees(call, |cx, callee| {
        if callee.sig.name.as_ref() != "scheduleAtFixedRate" || !callee.sig.member {
            return Some("");
        }
        if cx.is_subclass_of(&callee.sig.owner, "java.util.concurrent.ScheduledExecutorService") {
            Some("scheduleWithFixedDelay")
        } else if cx.is_subclass_of(&callee.sig.owner, "java.util.Timer") {
            Some("schedule")
        } else {
            Some("")
        }
    }) else {
        return;
    };
    if replacement.is_empty() {
        return;
    }
    out.report(
        &DISCOURAGED_API,
        call,
        qualified_call_offset(f, call),
        format!(
            "Use of `scheduleAtFixedRate` is strongly discouraged because it can lead to unexpected behavior when Android processes become cached (tasks may unexpectedly execute hundreds or thousands of times in quick succession when a process changes from cached to uncached); prefer using `{replacement}`"
        ),
    );
}

fn check_discouraged_call(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(name_b) = psi::callee_name(f, call) else { return };
    let Ok(name) = std::str::from_utf8(name_b) else { return };
    let name = name.trim_matches('`');
    let recv_type_may = cx
        .sem
        .call_receiver(call)
        .and_then(|r| ty::fq_of(&cx.sem.type_of(r)).map(str::to_string))
        .is_some_and(|fq| cx.may_be_annotated(fq.rsplit('.').next().unwrap_or(&fq), ANN));
    if !cx.may_be_annotated(name, ANN) && !recv_type_may {
        return;
    }
    let Ok(callees) = cx.callees(call) else { return };
    if callees.is_empty() {
        return;
    }
    let mut found_msg: Option<String> = None;
    for callee in &callees {
        let Some(ctx) = cx.context(callee) else { return };
        let Some(infos) = cx.relevant(&ctx, ANN) else { return };
        let Some(info) = infos
            .iter()
            .find(|i| matches!(i.origin, AnnOrigin::Method | AnnOrigin::Class | AnnOrigin::OuterClass))
        else {
            return;
        };
        if found_msg.is_none() {
            found_msg = Some(discouraged_message(&info.ann));
        }
    }
    if let Some(msg) = found_msg {
        let off = call_name_offset(f, call);
        out.report(&DISCOURAGED_API, call, off, msg);
    }
}

fn check_discouraged_override(cx: &mut Typed, fun: u32, out: &mut Sink) {
    let f = cx.f;
    if !psi::is_override(f, fun) {
        return;
    }
    let Some(name) = f.name(fun).and_then(|b| std::str::from_utf8(b).ok()) else { return };
    if !cx.may_be_annotated(name, ANN) {
        return;
    }
    let Some(overridden) = cx.direct_overridden_of_fun(fun) else { return };
    for sig in overridden {
        let callee = Callee { sig, env: Env::new() };
        let Some(ctx) = cx.context(&callee) else { continue };
        let Some(infos) = cx.relevant(&ctx, ANN) else { continue };
        if let Some(info) = infos.iter().find(|i| i.origin == AnnOrigin::Method) {
            let off = f.name_node(fun).map_or_else(|| f.span(fun).0, |n| f.span(n).0);
            out.report(&DISCOURAGED_API, fun, off, discouraged_message(&info.ann));
            return;
        }
    }
}

fn check_discouraged_supertype(cx: &mut Typed, entry: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let is_ctor_call = tree.k(entry) == K::SuperTypeCallEntry;
    let Some(tr) = tree.child(entry, K::TypeReference) else { return };
    let Some(ut) = tree.child(tr, K::UserType) else { return };
    let Some(nr) = tree.children(ut).filter(|&c| tree.k(c) == K::NameRef).last() else { return };
    let simple = f.text_str(nr).trim_matches('`');
    if !cx.may_be_annotated(simple, ANN) {
        return;
    }
    let Ty::Class { fq, .. } = cx.sem.type_of_ref(tr) else { return };
    let Some(ann) = find_class_discouraged_ann(cx, &fq) else { return };
    let msg = discouraged_message(&ann);
    let off = f.span(nr).0;
    out.report(&DISCOURAGED_API, entry, off, msg.clone());
    if is_ctor_call {
        // Lint visits both EXTENDS and super-constructor METHOD_CALL on `SuperTypeCallEntry`.
        out.report(&DISCOURAGED_API, entry, off, msg);
    }
}

fn check_discouraged_callable_ref(cx: &mut Typed, cref: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    let Some(member_node) = tree.last_child(cref).filter(|&c| tree.k(c) == K::NameRef) else { return };
    let member_name = f.text_str(member_node).trim_matches('`');
    if !cx.may_be_annotated(member_name, ANN) {
        return;
    }
    let first = tree.first_child(cref);
    let has_recv = first.is_some() && first != Some(member_node);
    if has_recv {
        let recv = first.unwrap();
        let recv_ty = match tree.k(recv) {
            K::NameRef | K::DotQualified => match cx.sem.qualifier(recv) {
                super::super::super::sem::infer::Qual::Class(c) => ty::cls(&c),
                super::super::super::sem::infer::Qual::Value => cx.sem.type_of(recv),
                _ => return,
            },
            _ => cx.sem.type_of(recv),
        };
        let (mems, complete) = cx.sem.members(&recv_ty, member_name);
        if !complete || mems.is_empty() {
            return;
        }
        let mut msg: Option<String> = None;
        for mem in mems {
            if mem.sig.kind != SigKind::Fun {
                continue;
            }
            let callee = Callee { sig: mem.sig, env: mem.env };
            let Some(ctx) = cx.context(&callee) else { return };
            let Some(infos) = cx.relevant(&ctx, ANN) else { return };
            let Some(info) = infos.iter().find(|i| i.origin == AnnOrigin::Method) else { return };
            if msg.is_none() {
                msg = Some(discouraged_message(&info.ann));
            }
        }
        if let Some(m) = msg {
            out.report(&DISCOURAGED_API, cref, f.span(cref).0, m);
        }
    } else {
        let scopes = cx.sem.scan_scopes(cx.sem.fs, member_name);
        for level in &scopes.levels {
            let sigs: Vec<_> = level.iter().filter(|s| s.kind == SigKind::Fun).cloned().collect();
            if sigs.is_empty() {
                continue;
            }
            if sigs.len() != 1 {
                return;
            }
            let callee = Callee { sig: sigs[0].clone(), env: Env::new() };
            let Some(ctx) = cx.context(&callee) else { return };
            let Some(infos) = cx.relevant(&ctx, ANN) else { return };
            if let Some(info) = infos.iter().find(|i| i.origin == AnnOrigin::Method) {
                out.report(&DISCOURAGED_API, cref, f.span(cref).0, discouraged_message(&info.ann));
            }
            return;
        }
    }
}

fn check_discouraged_field_ref(cx: &mut Typed, nr: u32, out: &mut Sink) {
    let f = cx.f;
    let tree = f.tree;
    if tree.ancestor(nr, &[K::ImportDirective, K::PackageDirective, K::AnnotationEntry, K::TypeReference]).is_some() {
        return;
    }
    // Calls and callable references are handled separately.
    if tree.parent_of(nr).is_some_and(|p| {
        (tree.k(p) == K::Call && tree.first_child(p) == Some(nr)) || tree.k(p) == K::CallableRef
    }) {
        return;
    }
    let name = f.text_str(nr).trim_matches('`');
    if !cx.may_be_annotated(name, ANN) {
        return;
    }
    let Some(parent) = tree.parent_of(nr) else { return };
    if matches!(tree.k(parent), K::DotQualified | K::SafeQualified) && tree.last_child(parent) == Some(nr) {
        let Some(recv) = tree.first_child(parent) else { return };
        if let super::super::super::sem::infer::Qual::Package(_) = cx.sem.qualifier(recv) {
            return;
        }
        let owner_fq = match cx.sem.qualifier(recv) {
            super::super::super::sem::infer::Qual::Class(c) => Some(c.to_string()),
            super::super::super::sem::infer::Qual::Value => ty::fq_of(&cx.sem.type_of(recv)).map(str::to_string),
            _ => None,
        };
        if let Some(fq) = owner_fq {
            if let Some(ann) = find_field_discouraged_ann(cx, &fq, name) {
                out.report(&DISCOURAGED_API, nr, f.span(nr).0, discouraged_message(&ann));
            }
        }
        return;
    }
    // Unqualified property/field reference.
    match cx.sem.resolve_value(nr, f.text(nr)) {
        Val::Member(m) if m.sig.kind == SigKind::Prop => {
            let ctx = match cx.context(&Callee { sig: m.sig.clone(), env: m.env }) {
                Some(c) => c,
                None => return,
            };
            if let Some(infos) = cx.relevant(&ctx, ANN) {
                if let Some(info) = infos.iter().find(|i| i.origin == AnnOrigin::Method) {
                    out.report(&DISCOURAGED_API, nr, f.span(nr).0, discouraged_message(&info.ann));
                    return;
                }
            }
            if let Some(ann) = find_field_discouraged_ann(cx, &m.sig.owner, &m.sig.name) {
                out.report(&DISCOURAGED_API, nr, f.span(nr).0, discouraged_message(&ann));
            }
        }
        Val::Top(sigs) if sigs.len() == 1 && sigs[0].kind == SigKind::Prop => {
            if let Some(id) = sigs[0].decl {
                if let Some(ann) = find_proj_decl_ann(cx, id, ANN) {
                    out.report(&DISCOURAGED_API, nr, f.span(nr).0, discouraged_message(&ann));
                }
            }
        }
        _ => {}
    }
}

fn find_class_discouraged_ann(cx: &mut Typed, fq: &str) -> Option<Ann> {
    match cx.sem.class(fq)? {
        Cls::Lib(_) => cx.sem.w.cp.class_anns(fq)?.anns.iter().find(|a| &*a.fq == ANN[0]).cloned(),
        Cls::Proj(id) => find_proj_decl_ann(cx, id, ANN),
    }
}

fn find_field_discouraged_ann(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<Ann> {
    let mut visited = Vec::new();
    let mut cur = vec![owner_fq.to_string()];
    while let Some(fq) = cur.pop() {
        if visited.contains(&fq) {
            continue;
        }
        visited.push(fq.clone());
        match cx.sem.class(&fq) {
            Some(Cls::Lib(cls)) => {
                if let Some(anns) = cx.sem.w.cp.class_anns(&fq) {
                    for (idx, m) in cls.members.iter().enumerate() {
                        if &*m.name == name && matches!(m.kind, CallableKind::JavaField | CallableKind::Prop) {
                            if let Some(Some(ma)) = anns.members.get(idx) {
                                if let Some(ann) = ma.anns.iter().find(|a| &*a.fq == ANN[0]) {
                                    return Some(ann.clone());
                                }
                            }
                        }
                    }
                }
                for sup in &cls.supertypes {
                    if let Some(sfq) = ty::fq_of(sup) {
                        cur.push(sfq.to_string());
                    }
                }
            }
            Some(Cls::Proj(id)) => {
                let fs = &cx.sem.w.files[id.0 as usize];
                let decl = &fs.decls[id.1 as usize];
                for &child in &decl.children {
                    let cd = &fs.decls[child as usize];
                    if &*cd.name == name && matches!(cd.kind, crate::sem::stub::DeclKind::Prop) {
                        if let Some(ann) = find_proj_decl_ann(cx, (id.0, child), ANN) {
                            return Some(ann);
                        }
                    }
                }
            }
            None => {}
        }
    }
    None
}

fn call_name_offset(f: &KtFile, call: u32) -> u32 {
    f.tree.first_child(call).map_or_else(|| f.span(call).0, |c| f.span(c).0)
}

fn discouraged_message(ann: &Ann) -> String {
    let v = ann.value("message").or_else(|| ann.values.first().filter(|(k, _)| k.is_empty()).map(|(_, v)| v));
    if let Some(AnnValue::Str(s)) = v {
        if !s.trim().is_empty() {
            return s.to_string();
        }
    }
    "Use of this API is discouraged".to_string()
}
