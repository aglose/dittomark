//! lint's `UnsafeImplicitIntentDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/UnsafeImplicitIntentDetector.kt`.
//! Issues:
//! - UnsafeImplicitIntentLaunch: Implicit intent matches an internal non-exported component (kotlin-semantic)
//!
//! Collects implicit `Intent` launches (`startActivity`, `sendBroadcast`, `sendBroadcastAsUser`)
//! with constant action strings and matches them in `finish` against:
//! 1. Non-exported `<activity>`, `<activity-alias>`, and `<receiver>` components in the manifest
//!    (`android:exported` absent or not `"true"`), choosing the alphabetically first matching
//!    component name as lint's `TreeSet` does.
//! 2. Non-exported dynamic broadcast receivers registered via `Context.registerReceiver*` or
//!    `ContextCompat.registerReceiver` with `RECEIVER_NOT_EXPORTED` (`0x4`).

use super::foreground_service_permission::{depends_on, mains, CLI};
use super::intent_null_action::{method_of, qualified_ctor_root, RETURNS_INTENT};
use super::types::Typed;
use super::unsafe_filename::eval_string_const;
use crate::classpath::Const;
use crate::rules::prelude::*;
use crate::rules::psi;
use crate::sem::infer::{Qual, Val};
use crate::sem::{ty, Local, SigKind};
use std::collections::{BTreeSet, HashMap, HashSet};

pub const IMPLEMENTED: bool = true;

pub static UNSAFE_IMPLICIT_INTENT_LAUNCH: RuleMeta = RuleMeta {
    id: "UnsafeImplicitIntentLaunch",
    origin: Origin::Lint,
    set: "Security",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNSAFE_IMPLICIT_INTENT_LAUNCH];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const INTENT: &str = "android.content.Intent";
const CONTEXT: &str = "android.content.Context";
const CONTEXT_COMPAT: &str = "androidx.core.content.ContextCompat";
const RECEIVER_NOT_EXPORTED: i32 = 0x4;

const ACTIVITY_SUFFIX: &str = " (used to start an activity)";
const BROADCAST_SUFFIX: &str = " (used to send a broadcast)";

/// Manifest component `<intent-filter><action>`: `a = action+suffix`, `b = component_fq`, `n = is_exported (0/1)`.
const MANIFEST_ACTION: u16 = 1;
/// Dynamic non-exported receiver action: `a = action+suffix`.
const DYN_NON_EXPORTED: u16 = 2;
/// Implicit intent action launched: `a = action+suffix`, location = constructor or `setAction`/`action =`.
const SENT_ACTION: u16 = 3;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["activity", "activity-alias", "receiver"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let suffix = match f.name(e) {
            b"activity" | b"activity-alias" => ACTIVITY_SUFFIX,
            b"receiver" => BROADCAST_SUFFIX,
            _ => return,
        };
        // Must be a direct child of `<application>`.
        let Some(parent) = f.parent(e) else { return };
        if f.name(parent) != b"application" {
            return;
        }
        let Some(name_attr) = f.attr_uri(e, ANDROID_URI, b"name") else {
            return;
        };
        let raw_name = f.value(name_attr);
        let Ok(raw_name) = std::str::from_utf8(raw_name.as_ref()) else {
            return;
        };
        let pkg = f
            .root()
            .and_then(|r| f.attr(r, b"package"))
            .and_then(|a| std::str::from_utf8(f.value(a).as_ref()).ok().map(str::to_string))
            .unwrap_or_default();
        let comp_name = resolve_manifest_name(&pkg, raw_name);
        let exported = f
            .attr_uri(e, ANDROID_URI, b"exported")
            .is_some_and(|a| f.value(a).as_ref() == b"true");

        for child in f.children(e) {
            if f.name(child) != b"intent-filter" {
                continue;
            }
            for item in f.children(child) {
                if f.name(item) != b"action" {
                    continue;
                }
                let Some(act_attr) = f.attr_uri(item, ANDROID_URI, b"name") else {
                    continue;
                };
                let act_val = f.value(act_attr);
                let Ok(act_str) = std::str::from_utf8(act_val.as_ref()) else {
                    continue;
                };
                if act_str.is_empty() {
                    continue;
                }
                let key = format!("{act_str}{suffix}");
                out.fact(
                    MANIFEST_ACTION,
                    e,
                    f.elem(e).start,
                    key.as_bytes(),
                    comp_name.as_bytes(),
                    b"",
                    exported as u64,
                );
            }
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name) = callee_name(f, call) else {
            return;
        };
        match name {
            b"registerReceiver" | b"registerReceiverAsUser" | b"registerReceiverForAllUsers" => {
                check_register_receiver(cx, call, out);
            }
            b"Intent" => {
                check_intent_ctor(cx, call, out);
            }
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&UNSAFE_IMPLICIT_INTENT_LAUNCH) {
            return;
        }
        let sent = p.own(SENT_ACTION);
        if sent.is_empty() {
            return;
        }
        let manifest_facts = p.own(MANIFEST_ACTION);
        let dyn_facts = p.own(DYN_NON_EXPORTED);

        if p.modules.is_empty() {
            let (manifest_map, dyn_set) = build_maps(p, manifest_facts.iter(), dyn_facts.iter());
            for s in sent {
                report_sent(p, s, &manifest_map, &dyn_set, out);
            }
            return;
        }

        // Gradle layout: evaluate per main module scope.
        for s in sent {
            if p.in_test_sources(s.file) {
                continue;
            }
            let main_list = mains(p, s.file);
            let Some(&m) = main_list.first() else { continue };
            let in_scope = |file: u32| -> bool {
                if p.in_test_sources(file) {
                    return false;
                }
                let fm = p.module(file);
                fm == m || (fm != u32::MAX && m != CLI && depends_on(p, m, fm))
            };
            let (manifest_map, dyn_set) = build_maps(
                p,
                manifest_facts.iter().filter(|f| in_scope(f.file)),
                dyn_facts.iter().filter(|f| in_scope(f.file)),
            );
            report_sent(p, s, &manifest_map, &dyn_set, out);
        }
    }
}

fn build_maps<'a>(
    p: &Project,
    manifest_facts: impl Iterator<Item = &'a Fact>,
    dyn_facts: impl Iterator<Item = &'a Fact>,
) -> (HashMap<String, BTreeSet<String>>, HashSet<String>) {
    let mut exported_comps: HashSet<String> = HashSet::new();
    let mut raw_manifest: Vec<(String, String)> = Vec::new();
    for mf in manifest_facts {
        let key = p.str(mf.a).to_string();
        let comp = p.str(mf.b).to_string();
        if mf.n != 0 {
            exported_comps.insert(comp);
        } else {
            raw_manifest.push((key, comp));
        }
    }
    let mut manifest_map: HashMap<String, BTreeSet<String>> = HashMap::new();
    for (key, comp) in raw_manifest {
        if !exported_comps.contains(&comp) {
            manifest_map.entry(key).or_default().insert(comp);
        }
    }
    let mut dyn_set: HashSet<String> = HashSet::new();
    for df in dyn_facts {
        dyn_set.insert(p.str(df.a).to_string());
    }
    (manifest_map, dyn_set)
}

fn report_sent(
    p: &Project,
    s: &Fact,
    manifest_map: &HashMap<String, BTreeSet<String>>,
    dyn_set: &HashSet<String>,
    out: &mut ProjectSink,
) {
    let action_key = p.str(s.a);
    if let Some(comps) = manifest_map.get(action_key) {
        if let Some(comp) = comps.iter().next() {
            let msg = format!(
                "The intent action `{action_key}` matches the intent filter of a non-exported component `{comp}` from a manifest. If you are trying to invoke this specific component via the action then you should make the intent explicit by calling `Intent.set{{Component,Class,ClassName}}`."
            );
            out.report(&UNSAFE_IMPLICIT_INTENT_LAUNCH, s, msg);
        }
    } else if dyn_set.contains(action_key) {
        let msg = format!(
            "The intent action `{action_key}` matches the intent filter of a non-exported receiver, registered via a call to `Context.registerReceiver`, or similar. If you are trying to invoke this specific receiver via the action then you should use `Intent.setPackage(<APPLICATION_ID>)`."
        );
        out.report(&UNSAFE_IMPLICIT_INTENT_LAUNCH, s, msg);
    }
}

fn resolve_manifest_name(pkg: &str, name: &str) -> String {
    if let Some(rest) = name.strip_prefix('.') {
        if pkg.is_empty() {
            name.to_string()
        } else {
            format!("{pkg}.{rest}")
        }
    } else if !name.contains('.') && !pkg.is_empty() {
        format!("{pkg}.{name}")
    } else {
        name.to_string()
    }
}

// --- Dynamic receiver registration -----------------------------------------------------------

fn check_register_receiver(cx: &mut Typed, call: u32, out: &mut Sink) {
    let args_opt = cx.for_all_callees(call, |cx, callee| {
        if callee.sig.kind != SigKind::Fun || !callee.sig.member {
            return Some(None);
        }
        if !cx.is_subclass_of(&callee.sig.owner, CONTEXT)
            && !cx.is_subclass_of(&callee.sig.owner, CONTEXT_COMPAT)
        {
            return Some(None);
        }
        let args = cx.arguments(call, callee)?;
        let mut flags_expr = None;
        let mut filter_expr = None;
        for (expr, idx) in args {
            let p = callee.sig.params.get(idx)?;
            match ty::fq_of(&p.ty) {
                Some("kotlin.Int" | "java.lang.Integer") => flags_expr = Some(expr),
                Some("android.content.IntentFilter") => filter_expr = Some(expr),
                _ => {}
            }
        }
        Some(Some((flags_expr?, filter_expr?)))
    });
    let Some(Some((flags_expr, filter_expr))) = args_opt else {
        return;
    };
    let Some(flags) = eval_int_const(cx, flags_expr, 0) else {
        return;
    };
    if flags & RECEIVER_NOT_EXPORTED == 0 {
        return;
    }
    let actions = extract_intent_filter_actions(cx, filter_expr, call);
    for act in actions {
        if is_protected_system_broadcast(&act) {
            continue;
        }
        let key = format!("{act}{BROADCAST_SUFFIX}");
        out.fact(DYN_NON_EXPORTED, call, cx.f.span(call).0, key.as_bytes(), b"", b"", 0);
    }
}

/// Conservatively skip Android protected system broadcasts so we never over-report.
fn is_protected_system_broadcast(action: &str) -> bool {
    action.starts_with("android.")
        || action.starts_with("com.android.internal.")
        || action.starts_with("com.android.server.")
}

fn extract_intent_filter_actions(cx: &mut Typed, filter_expr: u32, reg_call: u32) -> Vec<String> {
    let f = cx.f;
    let e = deparenthesize(f, filter_expr);
    let mut actions = Vec::new();
    match f.tree.k(e) {
        K::Call => {
            if callee_name(f, e) == Some(b"IntentFilter") {
                if let Some(arg0) = psi::value_args(f, e).next().and_then(|a| psi::arg_expression(f, a)) {
                    if let Some(s) = eval_string_const(cx, arg0, 0) {
                        actions.push(s);
                    }
                }
            }
        }
        K::DotQualified => {
            // e.g. `IntentFilter().apply { addAction("...") }`
            let (recv, sel) = match qualified_parts(f, e) {
                Some(p) => p,
                None => return actions,
            };
            actions.extend(extract_intent_filter_actions(cx, recv, reg_call));
            if f.tree.k(sel) == K::Call && matches!(callee_name(f, sel), Some(b"apply" | b"also")) {
                if let Some(lambda) = scope_lambda(f, sel) {
                    collect_add_action_in_subtree(cx, lambda, &mut actions);
                }
            }
        }
        K::NameRef => {
            let var_name = f.text(e);
            if let Val::Local(Local::Var(decl)) = cx.sem.resolve_value(e, var_name) {
                if f.tree.k(decl) == K::Property {
                    if let Some(init) = psi::initializer(f, decl) {
                        actions.extend(extract_intent_filter_actions(cx, init, reg_call));
                    }
                    // Scan enclosing block between `decl` and `reg_call` for `var_name.addAction(...)`.
                    if let Some(block) = f.tree.parent_of(decl).filter(|&b| f.tree.k(b) == K::Block) {
                        let start = f.tree.end[decl as usize];
                        let limit = reg_call.min(f.tree.end[block as usize]);
                        for x in start..limit {
                            if f.tree.k(x) == K::DotQualified {
                                if let Some((r, s)) = qualified_parts(f, x) {
                                    if f.tree.k(r) == K::NameRef
                                        && f.text(r) == var_name
                                        && f.tree.k(s) == K::Call
                                        && callee_name(f, s) == Some(b"addAction")
                                    {
                                        if let Some(a0) = psi::value_args(f, s)
                                            .next()
                                            .and_then(|a| psi::arg_expression(f, a))
                                        {
                                            if let Some(act) = eval_string_const(cx, a0, 0) {
                                                actions.push(act);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
    actions
}

fn collect_add_action_in_subtree(cx: &mut Typed, root: u32, actions: &mut Vec<String>) {
    let f = cx.f;
    let end = f.tree.end[root as usize];
    for x in root + 1..end {
        if f.tree.k(x) == K::Call && callee_name(f, x) == Some(b"addAction") {
            if let Some(a0) = psi::value_args(f, x).next().and_then(|a| psi::arg_expression(f, a)) {
                if let Some(act) = eval_string_const(cx, a0, 0) {
                    actions.push(act);
                }
            }
        }
    }
}

/// Evaluate a constant `Int` expression (used here and in `pending_intent_mutable_implicit`).
pub(super) fn eval_int_const(cx: &mut Typed, e: u32, depth: u8) -> Option<i32> {
    if depth > 12 {
        return None;
    }
    let f = cx.f;
    let e = deparenthesize(f, e);
    match f.tree.k(e) {
        K::IntConst => parse_i32_literal(f.text_str(e)),
        K::Prefix if f.op_kind(e) == T::Minus => {
            Some(eval_int_const(cx, f.tree.last_child(e)?, depth + 1)?.wrapping_neg())
        }
        K::Prefix if f.op_kind(e) == T::Plus => eval_int_const(cx, f.tree.last_child(e)?, depth + 1),
        K::Binary => {
            let mut kids = f.tree.children(e).filter(|&c| f.tree.k(c) != K::OperationRef);
            let (l, r) = (kids.next()?, kids.next()?);
            let a = eval_int_const(cx, l, depth + 1)?;
            let b = eval_int_const(cx, r, depth + 1)?;
            Some(match f.op_text(e) {
                b"or" => a | b,
                b"and" => a & b,
                b"xor" => a ^ b,
                b"shl" => a.wrapping_shl(b as u32),
                b"shr" => a.wrapping_shr(b as u32),
                b"ushr" => ((a as u32).wrapping_shr(b as u32)) as i32,
                b"+" => a.wrapping_add(b),
                b"-" => a.wrapping_sub(b),
                b"*" => a.wrapping_mul(b),
                _ => return None,
            })
        }
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            match f.tree.k(sel) {
                K::Call if callee_name(f, sel) == Some(b"inv") && psi::value_args(f, sel).next().is_none() => {
                    Some(!eval_int_const(cx, recv, depth + 1)?)
                }
                K::NameRef => {
                    let sel_name = f.text_str(sel).trim_matches('`');
                    let owner_fq = match cx.sem.qualifier(recv) {
                        Qual::Class(fq) => fq,
                        Qual::Value => ty::fq_of(&cx.sem.type_of(recv))?.into(),
                        _ => return None,
                    };
                    lib_int_const(cx, &owner_fq, sel_name)
                }
                _ => None,
            }
        }
        K::NameRef => {
            let name = f.text(e);
            match cx.sem.resolve_value(e, name) {
                Val::Local(Local::Var(node)) if f.tree.k(node) == K::Property => {
                    eval_int_const(cx, psi::initializer(f, node)?, depth + 1)
                }
                Val::Member(mem) => {
                    if let Some(id) = mem.sig.decl {
                        if cx.sem.w.file_index(cx.sem.fs.file) == Some(id.0) {
                            let node = cx.sem.w.decl(id).node;
                            eval_int_const(cx, psi::initializer(f, node)?, depth + 1)
                        } else {
                            None
                        }
                    } else {
                        lib_int_const(cx, &mem.sig.owner, &mem.sig.name)
                    }
                }
                Val::Top(sigs) if sigs.len() == 1 => {
                    let id = sigs[0].decl?;
                    if cx.sem.w.file_index(cx.sem.fs.file) == Some(id.0) {
                        let node = cx.sem.w.decl(id).node;
                        eval_int_const(cx, psi::initializer(f, node)?, depth + 1)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn lib_int_const(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<i32> {
    let lin = cx.sem.lin(owner_fq);
    for t in lin.items.iter() {
        let Some(fq) = ty::fq_of(t) else { continue };
        if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
            for m in ca.members.iter().flatten() {
                if &*m.name == name {
                    if let Some(Const::Int(v)) = m.constant {
                        return i32::try_from(v).ok();
                    }
                }
            }
        }
    }
    None
}

fn parse_i32_literal(raw: &str) -> Option<i32> {
    let raw = raw.trim();
    if raw.ends_with(['L', 'l', 'U', 'u']) {
        return None;
    }
    let clean = raw.replace('_', "");
    let v = if let Some(h) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        i64::from_str_radix(h, 16).ok()?
    } else if let Some(b) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        i64::from_str_radix(b, 2).ok()?
    } else {
        clean.parse::<i64>().ok()?
    };
    i32::try_from(v).ok()
}

// --- Implicit Intent construction & launch tracking ------------------------------------------

fn check_intent_ctor(cx: &mut Typed, call: u32, out: &mut Sink) {
    if method_of(cx.f, call).is_none() {
        return;
    }
    let is_implicit_ctor = cx.for_all_callees(call, |_, callee| {
        if callee.sig.kind != SigKind::Ctor || &*callee.sig.owner != INTENT {
            return Some(false);
        }
        // Skip constructors taking `Class<?>` or copy constructor `Intent(Intent)`.
        let has_class = callee
            .sig
            .params
            .iter()
            .any(|p| ty::fq_of(&p.ty) == Some("java.lang.Class"));
        let is_copy = callee.sig.params.len() == 1
            && ty::fq_of(&callee.sig.params[0].ty) == Some(INTENT);
        Some(!has_class && !is_copy)
    });
    if is_implicit_ctor != Some(true) {
        return;
    }

    let root_expr = qualified_ctor_root(cx.f, call);
    let mut st = IntentFlow {
        is_implicit: true,
        used_for_activity: false,
        used_for_broadcast: false,
        actions: Vec::new(),
    };
    // Initial action from constructor's first arg (e.g. `Intent("action")`).
    if let Some(a0) = psi::value_args(cx.f, call)
        .next()
        .and_then(|a| psi::arg_expression(cx.f, a))
    {
        if let Some(act) = eval_string_const(cx, a0, 0) {
            st.actions.push((act, cx.f.span(root_expr).0));
        }
    }

    if follow_intent(cx, root_expr, &mut st, 0).is_err() {
        return;
    }
    if !st.is_implicit || (!st.used_for_activity && !st.used_for_broadcast) {
        return;
    }
    for (act, offset) in st.actions {
        if st.used_for_activity {
            let key = format!("{act}{ACTIVITY_SUFFIX}");
            out.fact(SENT_ACTION, call, offset, key.as_bytes(), b"", b"", 0);
        }
        if st.used_for_broadcast {
            let key = format!("{act}{BROADCAST_SUFFIX}");
            out.fact(SENT_ACTION, call, offset, key.as_bytes(), b"", b"", 0);
        }
    }
}

struct IntentFlow {
    is_implicit: bool,
    used_for_activity: bool,
    used_for_broadcast: bool,
    actions: Vec<(String, u32)>,
}

struct Bail;

fn is_assignment(f: &KtFile, b: u32) -> bool {
    matches!(
        f.op_kind(b),
        T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq
    )
}

fn scope_lambda(f: &KtFile, call: u32) -> Option<u32> {
    if value_args(f, call).next().is_some() {
        return None;
    }
    let mut lambdas = f.tree.children(call).filter(|&c| f.tree.k(c) == K::LambdaArgument);
    let (Some(arg), None) = (lambdas.next(), lambdas.next()) else {
        return None;
    };
    let lambda = f.tree.child(arg, K::Lambda)?;
    f.tree.child(lambda, K::FunctionLiteral)
}

fn lambda_param<'a>(f: &KtFile<'a>, literal: u32) -> Result<&'a [u8], Bail> {
    match f.tree.child(literal, K::ValueParameterList) {
        None => Ok(b"it"),
        Some(l) => {
            let mut ps = f.tree.children(l);
            match (ps.next(), ps.next()) {
                (Some(p), None)
                    if f.tree.k(p) == K::ValueParameter
                        && f.tree.child(p, K::DestructuringDeclaration).is_none() =>
                {
                    f.name(p).ok_or(Bail)
                }
                _ => Err(Bail),
            }
        }
    }
}

fn follow_intent(cx: &mut Typed, e: u32, st: &mut IntentFlow, depth: u32) -> Result<(), Bail> {
    if !st.is_implicit {
        return Ok(());
    }
    if depth > 32 {
        return Err(Bail);
    }
    let f = cx.f;
    let tree = f.tree;
    let Some(p) = tree.parent_of(e) else {
        return Ok(());
    };
    match tree.k(p) {
        K::Parenthesized => follow_intent(cx, p, st, depth + 1),
        K::Postfix if f.op_kind(p) == T::ExclExcl => follow_intent(cx, p, st, depth + 1),
        K::DotQualified | K::SafeQualified if tree.first_child(p) == Some(e) => {
            let sel = tree.last_child(p).ok_or(Bail)?;
            match tree.k(sel) {
                K::Call => on_intent_call(cx, sel, p, st, depth),
                K::NameRef => on_intent_prop(cx, sel, p, st),
                _ => Err(Bail),
            }
        }
        K::ValueArgument => {
            let call = tree.parent_of(p).and_then(|l| tree.parent_of(l)).ok_or(Bail)?;
            if tree.k(call) != K::Call {
                return Err(Bail);
            }
            let Some(name) = callee_name(f, call) else {
                return Ok(());
            };
            if name == b"with" {
                let mut args = value_args(f, call);
                if args.next() == Some(p) && args.next().is_none() && !is_named_arg(f, p) {
                    let mut lambdas = tree.children(call).filter(|&c| tree.k(c) == K::LambdaArgument);
                    if let (Some(arg), None) = (lambdas.next(), lambdas.next()) {
                        if let Some(literal) = tree
                            .child(arg, K::Lambda)
                            .and_then(|l| tree.child(l, K::FunctionLiteral))
                        {
                            scan_this(cx, literal, st, depth + 1)?;
                            return Ok(());
                        }
                    }
                }
                return Err(Bail);
            }
            match name {
                b"startActivity" => st.used_for_activity = true,
                b"sendBroadcast" | b"sendBroadcastAsUser" => st.used_for_broadcast = true,
                _ => {}
            }
            Ok(())
        }
        K::Property if initializer(f, p) == Some(e) => {
            let block = tree.parent_of(p).ok_or(Bail)?;
            if tree.k(block) != K::Block || tree.child(p, K::PropertyDelegate).is_some() {
                return Err(Bail);
            }
            let name = f.name(p).ok_or(Bail)?;
            let from = tree.end[p as usize];
            let to = tree.end[block as usize];
            track_range(cx, name, from, to, st, depth)
        }
        K::Block | K::Return => Ok(()),
        _ => Err(Bail),
    }
}

fn on_intent_call(cx: &mut Typed, call: u32, q: u32, st: &mut IntentFlow, depth: u32) -> Result<(), Bail> {
    let f = cx.f;
    let name = callee_name(f, call).ok_or(Bail)?;
    match name {
        b"apply" | b"also" | b"let" | b"run" => {
            let lambda = scope_lambda(f, call).ok_or(Bail)?;
            if name == b"apply" || name == b"run" {
                scan_this(cx, lambda, st, depth + 1)?;
            } else {
                let param = lambda_param(f, lambda)?;
                let body = f.tree.child(lambda, K::Block).ok_or(Bail)?;
                track_range(cx, param, body, f.tree.end[body as usize], st, depth + 1)?;
            }
            if name == b"apply" || name == b"also" {
                follow_intent(cx, q, st, depth + 1)
            } else {
                Ok(())
            }
        }
        b"setClass" | b"setPackage" | b"setComponent" | b"setClassName" => {
            st.is_implicit = false;
            Ok(())
        }
        b"setAction" => {
            if let Some(a0) = psi::value_args(f, call).next().and_then(|a| psi::arg_expression(f, a)) {
                if let Some(act) = eval_string_const(cx, a0, 0) {
                    st.actions.push((act, f.span(q).0));
                }
            }
            follow_intent(cx, q, st, depth + 1)
        }
        _ if RETURNS_INTENT.contains(&name) => follow_intent(cx, q, st, depth + 1),
        _ => Ok(()),
    }
}

fn on_intent_prop(cx: &mut Typed, sel: u32, q: u32, st: &mut IntentFlow) -> Result<(), Bail> {
    let f = cx.f;
    let name = f.text_str(sel).trim_matches('`');
    if let Some(p) = f.tree.parent_of(q) {
        if f.tree.k(p) == K::Binary && f.tree.first_child(p) == Some(q) && f.op_kind(p) == T::Eq {
            match name {
                "component" | "package" => {
                    st.is_implicit = false;
                }
                "action" => {
                    if let Some(rhs) = f.tree.last_child(p) {
                        if let Some(act) = eval_string_const(cx, rhs, 0) {
                            st.actions.push((act, f.span(p).0));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn track_range(cx: &mut Typed, name: &[u8], from: u32, to: u32, st: &mut IntentFlow, depth: u32) -> Result<(), Bail> {
    let f = cx.f;
    let mut uses = Vec::new();
    for x in from..to {
        match f.tree.k(x) {
            K::Property | K::ValueParameter | K::DestructuringEntry | K::Fun | K::Class | K::ObjectDeclaration
                if f.name(x) == Some(name) =>
            {
                return Err(Bail);
            }
            K::FunctionLiteral if name == b"it" && f.tree.child(x, K::ValueParameterList).is_none() => {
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
    for u in uses {
        follow_intent(cx, u, st, depth + 1)?;
    }
    Ok(())
}

fn scan_this(cx: &mut Typed, lambda: u32, st: &mut IntentFlow, depth: u32) -> Result<(), Bail> {
    if depth > 32 {
        return Err(Bail);
    }
    let f = cx.f;
    let body = f.tree.child(lambda, K::Block).ok_or(Bail)?;
    let end = f.tree.end[body as usize];
    for x in body + 1..end {
        if !st.is_implicit {
            return Ok(());
        }
        match f.tree.k(x) {
            K::Lambda | K::ObjectLiteral | K::Class | K::ObjectDeclaration | K::Fun => return Err(Bail),
            K::This => {
                if f.tree.child(x, K::LabelQualifier).is_some() {
                    return Err(Bail);
                }
                follow_intent(cx, x, st, depth + 1)?;
            }
            K::Call => {
                let Some(name) = callee_name(f, x) else { continue };
                let p = f.tree.parent_of(x);
                let qualified = p.is_some_and(|p| {
                    matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)
                        && f.tree.first_child(p) != Some(x)
                });
                if qualified {
                    continue;
                }
                match name {
                    b"setClass" | b"setPackage" | b"setComponent" | b"setClassName" => {
                        st.is_implicit = false;
                        return Ok(());
                    }
                    b"setAction" => {
                        if let Some(a0) = psi::value_args(f, x).next().and_then(|a| psi::arg_expression(f, a)) {
                            if let Some(act) = eval_string_const(cx, a0, 0) {
                                st.actions.push((act, f.span(x).0));
                            }
                        }
                    }
                    _ => {}
                }
            }
            K::NameRef => {
                let name = f.text_str(x).trim_matches('`');
                let p = f.tree.parent_of(x);
                let qualified = p.is_some_and(|p| {
                    matches!(f.tree.k(p), K::DotQualified | K::SafeQualified)
                        && f.tree.first_child(p) != Some(x)
                });
                if qualified || p.is_some_and(|p| f.tree.k(p) == K::Call) {
                    continue;
                }
                if let Some(p) = p {
                    if f.tree.k(p) == K::Binary && f.tree.first_child(p) == Some(x) && f.op_kind(p) == T::Eq {
                        match name {
                            "component" | "package" => {
                                st.is_implicit = false;
                                return Ok(());
                            }
                            "action" => {
                                if let Some(rhs) = f.tree.last_child(p) {
                                    if let Some(act) = eval_string_const(cx, rhs, 0) {
                                        st.actions.push((act, f.span(p).0));
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(())
}
