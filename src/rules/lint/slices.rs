//! lint's `SliceDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SliceDetector.kt`.
//! Issues:
//! - Slices: Slices (kotlin-semantic + manifest)
//!
//! Covers both halves of `SliceDetector`:
//! 1. `SliceProvider` (`android.app.slice.SliceProvider` / `androidx.slice.SliceProvider`)
//!    manifest `<provider>` / `<intent-filter>` / `android.app.slice.category.SLICE` /
//!    `onMapIntentToUri` consistency checks.
//! 2. `androidx.slice.builders.*` (`ListBuilder`, `RowBuilder`, `HeaderBuilder`, `CellBuilder`)
//!    data-flow checks (at least one row, primary action on a row, content added to builders,
//!    single timestamp on `RowBuilder`, no mixing icons and `SliceAction`s, no mixing default
//!    and custom toggle `SliceAction`s).

use super::dataflow::{self, DataFlowHandler, TargetMethodSpec, VarId};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::stub::DeclKind;
use crate::sem::ty;
use crate::sem::SigKind;
use std::collections::HashMap;
use std::path::PathBuf;

pub const IMPLEMENTED: bool = true;

pub static SLICES: RuleMeta = RuleMeta {
    id: "Slices",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&SLICES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SLICE_PROVIDER_1: &str = "androidx.slice.SliceProvider";
const SLICE_PROVIDER_2: &str = "android.app.slice.SliceProvider";
const CATEGORY_SLICE: &str = "android.app.slice.category.SLICE";

const SLICE_ACTION_FQ: &str = "androidx.slice.builders.SliceAction";
const LIST_BUILDER_FQ: &str = "androidx.slice.builders.ListBuilder";
const ROW_BUILDER_FQ: &str = "androidx.slice.builders.ListBuilder.RowBuilder";
const HEADER_BUILDER_FQ: &str = "androidx.slice.builders.ListBuilder.HeaderBuilder";
const INPUT_RANGE_BUILDER_FQ: &str = "androidx.slice.builders.ListBuilder.InputRangeBuilder";
const RANGE_BUILDER_FQ: &str = "androidx.slice.builders.ListBuilder.RangeBuilder";
const GRID_ROW_BUILDER_FQ: &str = "androidx.slice.builders.GridRowBuilder";
const CELL_BUILDER_FQ: &str = "androidx.slice.builders.GridRowBuilder.CellBuilder";

const ICON_FQ: &str = "android.graphics.drawable.Icon";
const ICON_COMPAT_1: &str = "androidx.core.graphics.drawable.IconCompat";
const ICON_COMPAT_2: &str = "android.support.v4.graphics.drawable.IconCompat";

/// `<provider>` in `AndroidManifest.xml`: `a` resolved FQ name, `n` 1 if any intent-filter has SLICE category.
const MANIFEST_PROVIDER: u16 = 1;
/// `<intent-filter>` inside a `<provider>` missing `CATEGORY_SLICE`: `a` resolved provider FQ name.
const MANIFEST_FILTER_NO_SLICE: u16 = 2;
/// `SliceProvider` subclass in Kotlin: `a` class FQ, `n` 1 if `onMapIntentToUri(1)` declared.
/// Recorded at `onMapIntentToUri` name (if declared) or class name (otherwise), so suppression
/// on the method or class applies automatically.
const SLICE_PROVIDER: u16 = 3;

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
}

fn resolve_manifest_name(val: &[u8], pkg: Option<&[u8]>) -> Option<Vec<u8>> {
    if val.is_empty() || val.windows(2).any(|w| w == b"${") {
        return None;
    }
    if val.starts_with(b".") {
        let p = pkg.filter(|p| !p.is_empty())?;
        let mut s = Vec::with_capacity(p.len() + val.len());
        s.extend_from_slice(p);
        s.extend_from_slice(val);
        Some(s)
    } else if !val.contains(&b'.') {
        let p = pkg.filter(|p| !p.is_empty())?;
        let mut s = Vec::with_capacity(p.len() + 1 + val.len());
        s.extend_from_slice(p);
        s.push(b'.');
        s.extend_from_slice(val);
        Some(s)
    } else {
        Some(val.to_vec())
    }
}

fn call_loc(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    let mut at = call;
    while let Some(p) = tree.parent_of(at) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(at) {
            at = p;
        } else {
            break;
        }
    }
    f.span(at).0
}

fn is_content_method(name: &str) -> bool {
    matches!(
        name,
        "setSummary"
            | "addEndItem"
            | "setTitleItem"
            | "setPrimaryAction"
            | "addText"
            | "addImage"
            | "setTitle"
            | "setSubtitle"
            | "setSummarySubtitle"
            | "addTitleText"
    )
}

fn is_add_row_method(name: &str) -> bool {
    matches!(name, "addRow" | "addInputRange" | "addRange" | "addGridRow")
}

fn is_row_builder_fq(fq: &str) -> bool {
    matches!(
        fq,
        RANGE_BUILDER_FQ
            | HEADER_BUILDER_FQ
            | ROW_BUILDER_FQ
            | CELL_BUILDER_FQ
            | INPUT_RANGE_BUILDER_FQ
            | GRID_ROW_BUILDER_FQ
    )
}

fn is_build_consumer(cx: &mut Typed, call: u32) -> bool {
    let f = cx.f;
    let mut arg_count = value_args(f, call).count();
    if f.tree.children(call).any(|c| f.tree.k(c) == K::LambdaArgument) {
        arg_count += 1;
    }
    if arg_count != 1 {
        return false;
    }
    let res = cx.for_all_callees(call, |_, callee| {
        let p0 = callee.sig.params.first()?;
        let ty::Ty::Class { fq, args, .. } = &p0.ty else {
            return Some(false);
        };
        if fq.as_ref() != "androidx.core.util.Consumer" {
            return Some(false);
        }
        let inner_fq = args.first().and_then(|a| ty::fq_of(&a.ty))?;
        Some(inner_fq.ends_with("Builder"))
    });
    res == Some(true)
}

fn is_slice_ctor_of(cx: &mut Typed, call: u32, check: fn(&str) -> bool) -> Option<String> {
    cx.for_all_callees(call, |_, c| {
        if c.sig.kind == SigKind::Ctor && check(c.sig.owner.as_ref()) {
            Some(Some(c.sig.owner.to_string()))
        } else {
            Some(None)
        }
    })
    .flatten()
}

fn find_local_val_init(f: &KtFile, ref_node: u32, name: &[u8]) -> Option<u32> {
    let tree = f.tree;
    let mut child = ref_node;
    let mut cur = tree.parent_of(child);
    while let Some(p) = cur {
        if tree.k(p) == K::Block {
            for sib in tree.children(p).collect::<Vec<_>>().into_iter().rev() {
                if sib >= child {
                    continue;
                }
                if tree.k(sib) == K::Property && f.name(sib) == Some(name) {
                    return initializer(f, sib);
                }
                if tree.k(sib) == K::Binary && f.op_kind(sib) == T::Eq {
                    if let (Some(lhs), Some(rhs)) = (tree.first_child(sib), tree.last_child(sib)) {
                        if tree.k(lhs) == K::NameRef && f.text(lhs) == name {
                            return Some(rhs);
                        }
                    }
                }
            }
        }
        if matches!(tree.k(p), K::Fun | K::ClassBody | K::File) {
            break;
        }
        child = p;
        cur = tree.parent_of(p);
    }
    None
}

fn find_slice_action_ctor(cx: &mut Typed, expr: u32, depth: u32) -> Option<u32> {
    if depth > 6 {
        return None;
    }
    let f = cx.f;
    let tree = f.tree;
    let e = dataflow::skip_parens_down(f, expr);
    match tree.k(e) {
        K::Call => {
            if is_slice_ctor_of(cx, e, |fq| fq == SLICE_ACTION_FQ).is_some() {
                return Some(e);
            }
            None
        }
        K::DotQualified | K::SafeQualified => {
            let sel = tree.last_child(e)?;
            find_slice_action_ctor(cx, sel, depth + 1)
        }
        K::NameRef => {
            let init = find_local_val_init(f, e, f.text(e))?;
            find_slice_action_ctor(cx, init, depth + 1)
        }
        _ => None,
    }
}

fn ensure_single_toggle_type(cx: &mut Typed, items: &[u32], msg: &str, out: &mut Sink) {
    if items.len() < 2 {
        return;
    }
    let mut custom_toggle: Option<u32> = None;
    let mut default_toggle: Option<u32> = None;
    for &item in items {
        let Some(ctor) = find_slice_action_ctor(cx, item, 0) else { continue };
        let Some(is_custom) = cx.for_all_callees(ctor, |_, c| {
            if c.sig.kind == SigKind::Ctor && c.sig.owner.as_ref() == SLICE_ACTION_FQ {
                Some(c.sig.params.len() == 3)
            } else {
                None
            }
        }) else {
            continue;
        };
        if is_custom {
            custom_toggle = Some(item);
        } else {
            default_toggle = Some(item);
        }
        if let (Some(ct), Some(_dt)) = (custom_toggle, default_toggle) {
            out.report(&SLICES, ct, cx.f.span(ct).0, msg);
            return;
        }
    }
}

struct ContentSpec;

impl TargetMethodSpec for ContentSpec {
    fn is_target_method_name(&self, name: &[u8]) -> bool {
        std::str::from_utf8(name).is_ok_and(is_content_method)
    }

    fn is_target_method(&self, _cx: &mut Typed, _name: &[u8], _call: Option<u32>, _callable_ref: Option<u32>) -> Option<bool> {
        Some(true)
    }
}

fn check_has_content(short_name: &str, cx: &mut Typed, call: u32, scope: u32, out: &mut Sink) {
    let mut spec = ContentSpec;
    if let Some(res) = dataflow::is_missing_target(cx, scope, call, true, &mut spec) {
        if res.missing {
            out.report(
                &SLICES,
                call,
                call_loc(cx.f, call),
                format!("`{short_name}` should have a piece of content added to it"),
            );
        }
    }
}

struct RowBuilderHandler<'a> {
    has_content: bool,
    timestamp: Option<u32>,
    end_icon_item: Option<u32>,
    end_action_item: Option<u32>,
    end_action_items: Vec<u32>,
    out: &'a mut Sink,
}

impl DataFlowHandler for RowBuilderHandler<'_> {
    fn receiver(&mut self, cx: &mut Typed, call: u32) {
        let f = cx.f;
        let Some(name_b) = callee_name(f, call) else { return };
        let Ok(name) = std::str::from_utf8(name_b) else { return };
        let name = name.trim_matches('`');
        if name == "addEndItem" || name == "setTitleItem" {
            self.has_content = true;
            let args: Vec<u32> = value_args(f, call).collect();
            if args.is_empty() {
                return;
            }
            let Some(arg0_raw) = arg_expression(f, args[0]) else { return };
            let arg0 = dataflow::skip_parens_down(f, arg0_raw);
            let arg_ty = cx.sem.type_of(arg0);
            let Some(fq) = ty::fq_of(&arg_ty) else { return };
            if args.len() == 1 && matches!(fq, "kotlin.Long" | "java.lang.Long") {
                if self.timestamp.is_some() {
                    self.out.report(
                        &SLICES,
                        call,
                        call_loc(f, call),
                        "`RowBuilder` can only have one timestamp added to it, remove one of your timestamps",
                    );
                } else {
                    self.timestamp = Some(call);
                }
            } else if fq == SLICE_ACTION_FQ {
                if self.end_icon_item.is_some() {
                    self.out.report(
                        &SLICES,
                        call,
                        call_loc(f, call),
                        "`RowBuilder` cannot have a mixture of icons and slice actions added to the end items",
                    );
                }
                self.end_action_item = Some(call);
                self.end_action_items.push(arg0);
            } else if matches!(fq, ICON_FQ | ICON_COMPAT_1 | ICON_COMPAT_2) {
                if self.end_action_item.is_some() {
                    self.out.report(
                        &SLICES,
                        call,
                        call_loc(f, call),
                        "`RowBuilder` cannot have a mixture of icons and slice actions added to the end items",
                    );
                }
                self.end_icon_item = Some(call);
            }
        } else if is_content_method(name) {
            self.has_content = true;
        }
    }
}

fn check_row_builder(cx: &mut Typed, call: u32, scope: u32, out: &mut Sink) {
    let mut handler = RowBuilderHandler {
        has_content: false,
        timestamp: None,
        end_icon_item: None,
        end_action_item: None,
        end_action_items: Vec::new(),
        out,
    };
    let state = dataflow::analyze(cx, scope, &[call], &mut handler);
    let end_items = handler.end_action_items;
    let has_content = handler.has_content;
    let out = handler.out;
    ensure_single_toggle_type(
        cx,
        &end_items,
        "`RowBuilder` should not have a mixture of default and custom toggles",
        out,
    );
    if !has_content && !state.uncertain && !state.failed_resolve {
        out.report(
            &SLICES,
            call,
            call_loc(cx.f, call),
            "`RowBuilder` should have a piece of content added to it",
        );
    }
}

struct FindRowsHandler {
    rows: Vec<u32>,
}

impl FindRowsHandler {
    fn maybe_add_ctor(&mut self, cx: &mut Typed, call: u32) {
        if is_slice_ctor_of(cx, call, is_row_builder_fq).is_some() {
            self.rows.push(call);
        }
    }
}

impl DataFlowHandler for FindRowsHandler {
    fn argument(&mut self, cx: &mut Typed, call: u32, _arg: u32) {
        self.maybe_add_ctor(cx, call);
    }

    fn receiver(&mut self, cx: &mut Typed, call: u32) {
        if is_build_consumer(cx, call) {
            self.rows.push(call);
        }
        let f = cx.f;
        let Some(name_b) = callee_name(f, call) else { return };
        let Ok(name) = std::str::from_utf8(name_b) else { return };
        if !is_add_row_method(name.trim_matches('`')) {
            return;
        }
        let Some(arg0) = value_args(f, call).next().and_then(|a| arg_expression(f, a)) else {
            return;
        };
        let tree = f.tree;
        let mut cur = dataflow::skip_parens_down(f, arg0);
        loop {
            match tree.k(cur) {
                K::Call => {
                    self.maybe_add_ctor(cx, cur);
                    break;
                }
                K::DotQualified | K::SafeQualified => {
                    if let Some(sel) = tree.last_child(cur) {
                        if tree.k(sel) == K::Call && is_slice_ctor_of(cx, sel, is_row_builder_fq).is_some() {
                            self.rows.push(sel);
                            break;
                        }
                    }
                    let Some(recv) = tree.first_child(cur) else { break };
                    cur = dataflow::skip_parens_down(f, recv);
                }
                K::Postfix if f.op_kind(cur) == T::ExclExcl => {
                    let Some(opnd) = tree.first_child(cur) else { break };
                    cur = dataflow::skip_parens_down(f, opnd);
                }
                _ => break,
            }
        }
    }
}

struct PrimaryActionHandler {
    found: bool,
}

impl DataFlowHandler for PrimaryActionHandler {
    fn stop(&self) -> bool {
        self.found
    }

    fn receiver(&mut self, cx: &mut Typed, call: u32) {
        if callee_name(cx.f, call).is_some_and(|n| n == b"setPrimaryAction") {
            self.found = true;
        }
    }
}

struct ListActionsHandler {
    end_action_items: Vec<u32>,
}

impl DataFlowHandler for ListActionsHandler {
    fn receiver(&mut self, cx: &mut Typed, call: u32) {
        let f = cx.f;
        let Some(name_b) = callee_name(f, call) else { return };
        if name_b != b"addAction" {
            return;
        }
        let Some(arg0_raw) = value_args(f, call).next().and_then(|a| arg_expression(f, a)) else {
            return;
        };
        let arg0 = dataflow::skip_parens_down(f, arg0_raw);
        let arg_ty = cx.sem.type_of(arg0);
        if ty::fq_of(&arg_ty) == Some(SLICE_ACTION_FQ) {
            self.end_action_items.push(arg0);
        }
    }
}

fn direct_lambda_arg(f: &KtFile, call: u32) -> Option<u32> {
    let tree = f.tree;
    if let Some(la) = tree.children(call).find(|&c| tree.k(c) == K::LambdaArgument) {
        return tree.children(la).find(|&c| tree.k(c) == K::Lambda);
    }
    let arg0 = value_args(f, call).next().and_then(|a| arg_expression(f, a))?;
    let inner = dataflow::skip_parens_down(f, arg0);
    (tree.k(inner) == K::Lambda).then_some(inner)
}

fn lambda_first_var(f: &KtFile, lambda: u32) -> VarId {
    let tree = f.tree;
    if let Some(fl) = tree.child(lambda, K::FunctionLiteral) {
        if let Some(pl) = tree.child(fl, K::ValueParameterList) {
            if let Some(p) = tree.children(pl).find(|&c| tree.k(c) == K::ValueParameter) {
                return VarId::Node(p);
            }
        }
    }
    VarId::It(lambda)
}

fn check_list_builder(cx: &mut Typed, call: u32, scope: u32, out: &mut Sink) {
    let mut find = FindRowsHandler { rows: Vec::new() };
    let state = dataflow::analyze(cx, scope, &[call], &mut find);
    if find.rows.is_empty() {
        if !state.uncertain && !state.failed_resolve {
            out.report(
                &SLICES,
                call,
                call_loc(cx.f, call),
                "A slice should have at least one row added to it",
            );
        }
        return;
    }

    let mut lambda_vars: Vec<VarId> = Vec::new();
    for &row in &find.rows {
        if is_slice_ctor_of(cx, row, is_row_builder_fq).is_none() && is_build_consumer(cx, row) {
            if let Some(lam) = direct_lambda_arg(cx.f, row) {
                lambda_vars.push(lambda_first_var(cx.f, lam));
            }
        }
    }

    let mut primary = PrimaryActionHandler { found: false };
    let p_state = dataflow::analyze_with_vars(cx, scope, &find.rows, &lambda_vars, &mut primary);
    if !primary.found {
        if !p_state.uncertain && !p_state.failed_resolve {
            out.report(
                &SLICES,
                call,
                call_loc(cx.f, call),
                "A slice should have a primary action set on one of its rows",
            );
        }
        return;
    }

    let mut actions = ListActionsHandler { end_action_items: Vec::new() };
    dataflow::analyze(cx, scope, &[call], &mut actions);
    ensure_single_toggle_type(
        cx,
        &actions.end_action_items,
        "A mixture of slice actions and icons are not supported on a list, add either actions or icons but not both",
        out,
    );
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        if f.kind != XmlKind::Manifest {
            return;
        }
        let Some(root) = f.root() else { return };
        let pkg = f.attr(root, b"package").map(|a| f.value(a).into_owned());
        let Some(app) = f.children(root).find(|&c| f.name(c) == b"application") else { return };
        for prov in f.children(app) {
            if f.name(prov) != b"provider" {
                continue;
            }
            let Some(name_attr) = f.attr_uri(prov, ANDROID_URI, b"name") else { continue };
            let raw_name = f.value(name_attr);
            let Some(resolved) = resolve_manifest_name(&raw_name, pkg.as_deref()) else { continue };
            let mut has_slice_cat = false;
            for filter in f.children(prov) {
                if f.name(filter) != b"intent-filter" {
                    continue;
                }
                let mut filter_has_slice = false;
                for cat in f.children(filter) {
                    if f.name(cat) != b"category" {
                        continue;
                    }
                    if let Some(ca) = f.attr_uri(cat, ANDROID_URI, b"name") {
                        if f.value(ca).as_ref() == CATEGORY_SLICE.as_bytes() {
                            filter_has_slice = true;
                            has_slice_cat = true;
                            break;
                        }
                    }
                }
                if !filter_has_slice {
                    out.fact(MANIFEST_FILTER_NO_SLICE, filter, f.elem(filter).start, &resolved, b"", b"", 0);
                }
            }
            out.fact(
                MANIFEST_PROVIDER,
                prov,
                f.elem(prov).start,
                &resolved,
                b"",
                b"",
                u64::from(has_slice_cat),
            );
        }
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&SLICES) || cx.is_test_source() {
            return;
        }
        let fs = cx.sem.fs;
        let f = cx.f;
        for d in &fs.decls {
            if !matches!(d.kind, DeclKind::Class | DeclKind::Object) || d.fq.is_empty() {
                continue;
            }
            if &*d.fq == SLICE_PROVIDER_1 || &*d.fq == SLICE_PROVIDER_2 {
                continue;
            }
            let lin = cx.sem.lin(&d.fq);
            let is_slice_prov = lin
                .items
                .iter()
                .any(|t| matches!(ty::fq_of(t), Some(SLICE_PROVIDER_1 | SLICE_PROVIDER_2)));
            if !is_slice_prov {
                continue;
            }
            let on_map_node = d.children.iter().find_map(|&cid| {
                let cd = &fs.decls[cid as usize];
                if cd.kind == DeclKind::Fun && &*cd.name == "onMapIntentToUri" && cd.params.len() == 1 {
                    Some(cd.node)
                } else {
                    None
                }
            });
            if let Some(mnode) = on_map_node {
                let off = f.name_node(mnode).map_or_else(|| f.span(mnode).0, |n| f.span(n).0);
                out.fact(SLICE_PROVIDER, mnode, off, d.fq.as_bytes(), b"", b"", 1);
            } else {
                let off = f.name_node(d.node).map_or_else(|| f.span(d.node).0, |n| f.span(n).0);
                out.fact(SLICE_PROVIDER, d.node, off, d.fq.as_bytes(), b"", b"", 0);
            }
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&SLICES) {
            return;
        }
        let Some(name) = callee_name(cx.f, call) else { return };
        if !matches!(name, b"ListBuilder" | b"RowBuilder" | b"HeaderBuilder" | b"CellBuilder") {
            return;
        }
        let Some(owner) = is_slice_ctor_of(cx, call, |fq| {
            matches!(fq, LIST_BUILDER_FQ | ROW_BUILDER_FQ | HEADER_BUILDER_FQ | CELL_BUILDER_FQ)
        }) else {
            return;
        };
        let Some(scope) = dataflow::enclosing_method(cx.f, call) else { return };
        match owner.as_str() {
            LIST_BUILDER_FQ => check_list_builder(cx, call, scope, out),
            ROW_BUILDER_FQ => check_row_builder(cx, call, scope, out),
            HEADER_BUILDER_FQ => check_has_content("HeaderBuilder", cx, call, scope, out),
            CELL_BUILDER_FQ => check_has_content("CellBuilder", cx, call, scope, out),
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if self.classpath.is_empty() || !out.is_enabled(&SLICES) {
            return;
        }
        let providers = p.own(SLICE_PROVIDER);
        if providers.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();
        if !gradle && p.android_library {
            return;
        }

        let mut manifest_provs: HashMap<(u32, &str), bool> = HashMap::new();
        for mp in p.own(MANIFEST_PROVIDER) {
            if gradle && p.in_test_sources(mp.file) {
                continue;
            }
            let m = if gradle { p.module(mp.file) } else { 0 };
            let fq = p.str(mp.a);
            let entry = manifest_provs.entry((m, fq)).or_insert(false);
            if mp.n != 0 {
                *entry = true;
            }
        }

        let mut missing_cat_filters: HashMap<(u32, &str), Vec<&Fact>> = HashMap::new();
        for mf in p.own(MANIFEST_FILTER_NO_SLICE) {
            if gradle && p.in_test_sources(mf.file) {
                continue;
            }
            let m = if gradle { p.module(mf.file) } else { 0 };
            missing_cat_filters.entry((m, p.str(mf.a))).or_default().push(mf);
        }

        for sp in providers {
            if gradle && p.in_test_sources(sp.file) {
                continue;
            }
            if gradle && p.module_info(sp.file).is_some_and(|mi| mi.kind == ModuleKind::Library) {
                continue;
            }
            if out.suppressed_at(&SLICES, sp) {
                continue;
            }
            let m = if gradle { p.module(sp.file) } else { 0 };
            let fqcn = p.str(sp.a);
            let Some(&has_slice_cat) = manifest_provs.get(&(m, fqcn)) else { continue };

            if let Some(filters) = missing_cat_filters.get(&(m, fqcn)) {
                for &flt in filters {
                    out.report(
                        &SLICES,
                        flt,
                        "All `SliceProvider` filters require category slice to be set:  <category android:name=\"android.app.slice.category.SLICE\" />",
                    );
                }
            }

            let has_map_method = sp.n != 0;
            if has_map_method && !has_slice_cat {
                out.report(
                    &SLICES,
                    sp,
                    format!("Define intent filters in your manifest on your `<provider android:name=\"{fqcn}\">`; otherwise `onMapIntentToUri` will not be called"),
                );
            } else if has_slice_cat && !has_map_method {
                out.report(
                    &SLICES,
                    sp,
                    "Implement `SliceProvider#onMapIntentToUri` to handle the intents defined on your slice `<provider>` in your manifest",
                );
            }
        }
    }
}
