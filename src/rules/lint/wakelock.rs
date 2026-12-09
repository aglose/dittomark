//! lint's `WakelockDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WakelockDetector.kt`.
//! Issues:
//! - Wakelock: Incorrect `WakeLock` usage (kotlin-semantic)
//! - WakelockTimeout: Using wakeLock without timeout (kotlin-semantic)
//!
//! Checks:
//! 1. `PowerManager.WakeLock.acquire()` without a timeout argument -> `WakelockTimeout`.
//! 2. `PowerManager.WakeLock.acquire()` anywhere in the project with no `release()` calls anywhere -> `Wakelock` (in `finish`).
//! 3. `PowerManager.WakeLock.release()` called inside `Activity.onDestroy()` -> `Wakelock`.
//! 4. `PowerManager.newWakeLock(flags, tag)` setting both `PARTIAL_WAKE_LOCK` and `ACQUIRE_CAUSES_WAKEUP` -> `Wakelock`.
//! 5. Intra-procedural CFG flow from non-field `acquire()` to `release()` in the same method, reporting
//!    when `release()` is not always reached along all normal/exception paths -> `Wakelock`.

use super::dataflow::{self, ResolvedRef};
use super::deprecated_since_api::qualified_call_offset;
use super::types::Typed;
use crate::classpath::Const;
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::{DeclId, DeclKind};
use crate::sem::ty;
use crate::sem::{Local, Sig, SigKind};

pub const IMPLEMENTED: bool = true;

pub static WAKELOCK: RuleMeta = RuleMeta {
    id: "Wakelock",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static WAKELOCK_TIMEOUT: RuleMeta = RuleMeta {
    id: "WakelockTimeout",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WAKELOCK, &WAKELOCK_TIMEOUT];

pub static UNPORTED: &[(&str, &str)] = &[];

const WAKELOCK_CLS: &str = "android.os.PowerManager.WakeLock";
const POWER_MANAGER_CLS: &str = "android.os.PowerManager";
const ACTIVITY_CLS: &str = "android.app.Activity";

const PARTIAL_WAKE_LOCK: i32 = 0x0000_0001;
const ACQUIRE_CAUSES_WAKEUP: i32 = 0x1000_0000;
const BOTH_FLAGS: i32 = PARTIAL_WAKE_LOCK | ACQUIRE_CAUSES_WAKEUP;

const ACQUIRE_FACT: u16 = 1;
const RELEASE_FACT: u16 = 2;

const SEEN_EXCEPTION: u32 = 1;
const SEEN_EXIT: u32 = 2;

#[derive(Default)]
pub struct Check;

fn unquote(b: &[u8]) -> &[u8] {
    if b.len() >= 2 && b[0] == b'`' && b[b.len() - 1] == b'`' {
        &b[1..b.len() - 1]
    } else {
        b
    }
}

fn call_name_offset(f: &KtFile, call: u32) -> u32 {
    f.tree
        .first_child(call)
        .filter(|&c| f.tree.k(c) == K::NameRef)
        .map_or_else(|| f.span(call).0, |c| f.span(c).0)
}

fn has_any_args(f: &KtFile, call: u32) -> bool {
    value_args(f, call).next().is_some() || f.tree.child(call, K::LambdaArgument).is_some()
}

fn is_member_in_class(cx: &mut Typed, call: u32, class_fq: &str) -> bool {
    cx.for_all_callees(call, |_, c| Some(&*c.sig.owner == class_fq)) == Some(true)
}

fn is_wakelock_release(cx: &mut Typed, call: u32) -> bool {
    callee_name(cx.f, call).map(unquote) == Some(b"release") && is_member_in_class(cx, call, WAKELOCK_CLS)
}

fn is_wakelock_is_held_call(cx: &mut Typed, call: u32) -> bool {
    callee_name(cx.f, call).map(unquote) == Some(b"isHeld") && is_member_in_class(cx, call, WAKELOCK_CLS)
}

/// Checks whether the receiver of `acquire()` resolves to a field/property (matching lint's
/// `node.receiver?.skipParenthesizedExprDown()?.tryResolve() is PsiField`). Returns `Some(true)`
/// for fields, `Some(false)` for locals/calls/implicit receivers, and `None` when uncertain.
fn receiver_is_field(cx: &mut Typed, call: u32) -> Option<bool> {
    let Some(recv) = cx.sem.call_receiver(call) else {
        return Some(false);
    };
    let r = dataflow::skip_parens_down(cx.f, recv);
    match cx.f.tree.k(r) {
        K::NameRef => match dataflow::resolve_ref(cx, r) {
            ResolvedRef::Field => Some(true),
            ResolvedRef::Local(_) | ResolvedRef::Other => Some(false),
            ResolvedRef::Unknown => None,
        },
        K::DotQualified | K::SafeQualified => {
            let (_, sel) = qualified_parts(cx.f, r)?;
            if cx.f.tree.k(sel) == K::NameRef {
                // `this.fieldLock` or `obj.fieldLock`: property access on an object is a field.
                Some(true)
            } else {
                Some(false)
            }
        }
        _ => Some(false),
    }
}

// --- Constant integer evaluation for `newWakeLock(flags, tag)` ----------------------------------

fn eval_int_const(cx: &mut Typed, expr: u32, depth: u8) -> Option<i32> {
    if depth > 8 {
        return None;
    }
    let f = cx.f;
    let e = dataflow::skip_parens_down(f, expr);
    match f.tree.k(e) {
        K::IntConst => parse_int_literal(f.text_str(e)),
        K::Prefix => {
            let op = f.op_kind(e);
            let inner = f.tree.last_child(e)?;
            let v = eval_int_const(cx, inner, depth + 1)?;
            match op {
                T::Minus => Some(v.wrapping_neg()),
                T::Plus => Some(v),
                _ => None,
            }
        }
        K::Binary => {
            let kids: Vec<u32> = f.tree.children(e).collect();
            if kids.len() != 3 {
                return None;
            }
            let (lhs, op_node, rhs) = (kids[0], kids[1], kids[2]);
            let lv = eval_int_const(cx, lhs, depth + 1)?;
            let rv = eval_int_const(cx, rhs, depth + 1)?;
            match f.op_kind(e) {
                T::Plus => Some(lv.wrapping_add(rv)),
                T::Minus => Some(lv.wrapping_sub(rv)),
                T::Mul => Some(lv.wrapping_mul(rv)),
                T::Ident => match f.text_str(op_node) {
                    "or" => Some(lv | rv),
                    "and" => Some(lv & rv),
                    "xor" => Some(lv ^ rv),
                    "shl" => Some(lv.wrapping_shl(rv as u32)),
                    "shr" => Some(lv.wrapping_shr(rv as u32)),
                    "ushr" => Some(((lv as u32).wrapping_shr(rv as u32)) as i32),
                    _ => None,
                },
                _ => None,
            }
        }
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            if f.tree.k(sel) == K::Call && callee_name(f, sel).map(unquote) == Some(b"inv") && !has_any_args(f, sel) {
                return eval_int_const(cx, recv, depth + 1).map(|v| !v);
            }
            // The infix functions written as calls: `A.or(B)`.
            if f.tree.k(sel) == K::Call && f.tree.child(sel, K::LambdaArgument).is_none() {
                let op = callee_name(f, sel).map(unquote);
                let args: Vec<u32> = value_args(f, sel).collect();
                if let (Some(op @ (b"or" | b"and" | b"xor" | b"shl" | b"shr" | b"ushr")), [arg]) = (op, args.as_slice()) {
                    let lv = eval_int_const(cx, recv, depth + 1)?;
                    let rv = eval_int_const(cx, arg_expression(f, *arg)?, depth + 1)?;
                    return Some(match op {
                        b"or" => lv | rv,
                        b"and" => lv & rv,
                        b"xor" => lv ^ rv,
                        b"shl" => lv.wrapping_shl(rv as u32),
                        b"shr" => lv.wrapping_shr(rv as u32),
                        _ => ((lv as u32).wrapping_shr(rv as u32)) as i32,
                    });
                }
            }
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let sel_name = f.text_str(sel).trim_matches('`');
            let owner_fq = match cx.sem.qualifier(recv) {
                Qual::Class(fq) => fq,
                Qual::Value => ty::fq_of(&cx.sem.type_of(recv))?.into(),
                _ => return None,
            };
            if let Some(v) = lib_int_const(cx, &owner_fq, sel_name) {
                return Some(v);
            }
            if let Some(id) = cx.sem.w.classifier(&owner_fq) {
                return proj_class_int_const(cx, id, sel_name, depth + 1);
            }
            None
        }
        K::NameRef => {
            let name_bytes = f.text(e);
            match cx.sem.resolve_value(e, name_bytes) {
                Val::Local(Local::Var(decl)) => {
                    if f.tree.k(decl) == K::Property && f.own_token(decl, T::Var).is_none() {
                        let init = initializer(f, decl)?;
                        eval_int_const(cx, init, depth + 1)
                    } else {
                        None
                    }
                }
                Val::Member(mem) => {
                    if let Some(id) = mem.sig.decl {
                        eval_proj_int_decl(cx, id, depth + 1)
                    } else {
                        lib_int_const(cx, &mem.sig.owner, &mem.sig.name)
                    }
                }
                Val::Top(sigs) if sigs.len() == 1 => {
                    let sig = &sigs[0];
                    if let Some(id) = sig.decl {
                        eval_proj_int_decl(cx, id, depth + 1)
                    } else {
                        lib_int_const(cx, &sig.owner, &sig.name)
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn parse_int_literal(s: &str) -> Option<i32> {
    let clean: String = s.chars().filter(|&c| c != '_').collect();
    let clean = clean.trim_end_matches(['L', 'l', 'u', 'U']);
    let val = if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
        u64::from_str_radix(hex, 16).ok()?
    } else if let Some(bin) = clean.strip_prefix("0b").or_else(|| clean.strip_prefix("0B")) {
        u64::from_str_radix(bin, 2).ok()?
    } else {
        clean.parse::<u64>().ok()?
    };
    Some(val as i32)
}

fn lib_int_const(cx: &mut Typed, owner_fq: &str, name: &str) -> Option<i32> {
    let lin = cx.sem.lin(owner_fq);
    for t in lin.items.iter() {
        let Some(fq) = ty::fq_of(t) else { continue };
        if let Some(ca) = cx.sem.w.cp.class_anns(fq) {
            for m in ca.members.iter().flatten() {
                if &*m.name == name {
                    if let Some(Const::Int(v)) = m.constant {
                        return Some(v as i32);
                    }
                }
            }
        }
    }
    None
}

fn proj_class_int_const(cx: &mut Typed, class_id: DeclId, name: &str, depth: u8) -> Option<i32> {
    let fs = &cx.sem.w.files[class_id.0 as usize];
    let decl = &fs.decls[class_id.1 as usize];
    for &child in &decl.children {
        let cd = &fs.decls[child as usize];
        if cd.kind == DeclKind::Prop && &*cd.name == name {
            return eval_proj_int_decl(cx, (class_id.0, child), depth);
        }
        if cd.kind == DeclKind::Companion {
            if let Some(v) = proj_class_int_const(cx, (class_id.0, child), name, depth) {
                return Some(v);
            }
        }
    }
    None
}

fn eval_proj_int_decl(cx: &mut Typed, id: DeclId, depth: u8) -> Option<i32> {
    let fs = &cx.sem.w.files[id.0 as usize];
    if fs.file != cx.sem.fs.file {
        return None;
    }
    let node = fs.decls[id.1 as usize].node;
    if cx.f.tree.k(node) == K::Property && cx.f.own_token(node, T::Var).is_none() {
        let init = initializer(cx.f, node)?;
        eval_int_const(cx, init, depth + 1)
    } else {
        None
    }
}

// --- Intra-procedural CFG for `checkFlow` -------------------------------------------------------

fn is_jvm_primitive_owner(owner: &str) -> bool {
    matches!(
        owner,
        "kotlin.Int"
            | "kotlin.Long"
            | "kotlin.Short"
            | "kotlin.Byte"
            | "kotlin.Float"
            | "kotlin.Double"
            | "kotlin.Boolean"
            | "kotlin.Char"
            | "java.lang.Integer"
            | "java.lang.Long"
            | "java.lang.Short"
            | "java.lang.Byte"
            | "java.lang.Float"
            | "java.lang.Double"
            | "java.lang.Boolean"
            | "java.lang.Character"
    )
}

fn is_scoping_fn(sig: &Sig) -> bool {
    (sig.owner.is_empty() || &*sig.owner == "kotlin") && matches!(&*sig.name, "let" | "run" | "with" | "apply" | "also")
}

fn project_body_may_be_safe(cx: &Typed, id: DeclId) -> bool {
    let fsd = &cx.sem.w.files[id.0 as usize];
    let decl = &fsd.decls[id.1 as usize];
    let node = decl.node;
    let check_tree = |f: &KtFile, fun: u32| -> bool {
        let tree = f.tree;
        if fun >= tree.len() as u32 || tree.k(fun) != K::Fun {
            return true;
        }
        let has_body = tree.children(fun).any(|c| matches!(tree.k(c), K::Block) || is_expression(tree.k(c)));
        if !has_body {
            return false;
        }
        for n in fun + 1..tree.end[fun as usize] {
            if matches!(tree.k(n), K::Throw | K::Call) {
                return false;
            }
        }
        true
    };
    if fsd.file == cx.sem.fs.file {
        check_tree(cx.f, node)
    } else if !fsd.src.is_empty() {
        let mut ws = KtWorkspace::default();
        ws.parse(&fsd.src);
        let f = KtFile::new("", &fsd.src, &ws.lexed, &ws.tree);
        check_tree(&f, node)
    } else {
        true
    }
}

/// Whether a project function carries `@Throws`, which lint's graph turns into labelled exception
/// edges (`→ java.io.IOException exit`).
fn project_decl_has_throws(cx: &Typed, id: DeclId) -> bool {
    let fsd = &cx.sem.w.files[id.0 as usize];
    let node = fsd.decls[id.1 as usize].node;
    let check = |f: &KtFile| node < f.tree.len() as u32 && f.has_annotation(node, &[b"Throws"]);
    if fsd.file == cx.sem.fs.file {
        check(cx.f)
    } else if !fsd.src.is_empty() {
        let mut ws = KtWorkspace::default();
        ws.parse(&fsd.src);
        let f = KtFile::new("", &fsd.src, &ws.lexed, &ws.tree);
        check(&f)
    } else {
        true
    }
}

/// Whether lint's description of an exception edge out of `call` is known to carry no label: the
/// callees are project functions without `@Throws`, or Kotlin standard-library functions. A Java
/// method's `throws` list labels the edge with the exception types, which greenlight does not read.
fn exception_edge_unlabelled(cx: &mut Typed, call: u32) -> bool {
    let Ok(callees) = cx.callees(call) else { return false };
    !callees.is_empty()
        && callees.iter().all(|c| {
            c.sig.kind != SigKind::Ctor
                && match c.sig.decl {
                    Some(id) => !project_decl_has_throws(cx, id),
                    None => &*c.sig.owner == "kotlin" || c.sig.owner.starts_with("kotlin."),
                }
        })
}

/// A branch condition lint's path description shows nothing for: a name, a constant, `this`, or a
/// property read on one (`lock.isHeld`).
fn is_plain_condition(f: &KtFile, e: u32) -> bool {
    let e = dataflow::skip_parens_down(f, e);
    match f.tree.k(e) {
        K::NameRef | K::BoolConst | K::IntConst | K::CharConst | K::StringTemplate | K::Null | K::This => true,
        K::DotQualified => f.tree.children(e).all(|c| matches!(f.tree.k(c), K::NameRef | K::This)),
        _ => false,
    }
}

/// Whether greenlight's control-flow graph is known to describe this exit path as lint's does. lint's
/// `ControlFlowGraph` visits an `if` before its condition, shows binary operators (`==`), constructor
/// calls (`<init>()`), the thrown or declared exception types, desugars `?:` and `?.`, and walks into
/// lambdas and loops in ways this port does not model; a path through any of them is left to lint
/// rather than reported with another message.
fn flow_is_modelled(cx: &mut Typed, body: u32, cfg: &Cfg, path: &[CfgEdge]) -> bool {
    let f = cx.f;
    for n in f.tree.descendants(body) {
        match f.tree.k(n) {
            K::For | K::While | K::DoWhile | K::Throw | K::Lambda | K::SafeQualified | K::ObjectLiteral => return false,
            K::Binary if f.op_kind(n) == T::Elvis => return false,
            _ => {}
        }
    }
    for edge in path {
        for node in [edge.from, edge.to] {
            let Some(ast) = cfg.nodes[node].ast else { continue };
            match f.tree.k(ast) {
                K::Call => {
                    if cx.callees(ast).map_or(true, |cs| cs.iter().any(|c| c.sig.kind == SigKind::Ctor)) {
                        return false;
                    }
                }
                K::If => {
                    if !f.tree.child(ast, K::Condition).and_then(|c| f.tree.first_child(c)).is_some_and(|c| is_plain_condition(f, c)) {
                        return false;
                    }
                }
                K::When => {
                    for c in f.tree.children(ast) {
                        match f.tree.k(c) {
                            K::WhenEntry => {
                                for cond in f.tree.children(c) {
                                    match f.tree.k(cond) {
                                        K::WhenConditionExpr => {
                                            if !f.tree.first_child(cond).is_some_and(|e| is_plain_condition(f, e)) {
                                                return false;
                                            }
                                        }
                                        K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard => return false,
                                        _ => {}
                                    }
                                }
                            }
                            k if is_expression(k) => {
                                if !is_plain_condition(f, c) {
                                    return false;
                                }
                            }
                            K::Property => return false,
                            _ => {}
                        }
                    }
                }
                K::Binary => return false,
                _ => {}
            }
        }
        if edge.is_exc {
            if let Some(ast) = cfg.nodes[edge.from].ast.filter(|&a| f.tree.k(a) == K::Call) {
                if !exception_edge_unlabelled(cx, ast) {
                    return false;
                }
            }
        }
    }
    true
}

/// `WakelockDetector$checkFlow$graph$1.canThrow`: `acquire`, `release`, `isHeld` never throw;
/// safe/pure methods and unresolved calls do not throw (conservative).
fn call_can_throw(cx: &mut Typed, call: u32) -> bool {
    let Ok(callees) = cx.callees(call) else {
        return false;
    };
    if callees.is_empty() {
        return false;
    }
    for c in &callees {
        let sig = &c.sig;
        if matches!(&*sig.name, "release" | "isHeld" | "acquire" | "emptyList" | "equals" | "isEmpty" | "listOf") {
            return false;
        }
        if is_jvm_primitive_owner(&sig.owner) || is_scoping_fn(sig) {
            return false;
        }
        if let Some(id) = sig.decl {
            if project_body_may_be_safe(cx, id) {
                return false;
            }
        }
    }
    true
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FollowBranch {
    Both,
    Then,
}

/// `WakelockDetector$checkFlow$graph$1.checkBranchPaths`:
/// - `if (lock.isHeld())` (call, NOT property access `lock.isHeld`) -> `Then`
/// - `if (x != null)` / `if (x !== null)` -> `Then`
fn check_branch_paths(cx: &mut Typed, cond: u32) -> FollowBranch {
    let f = cx.f;
    let tree = f.tree;
    let mut e = cond;
    if tree.k(e) == K::Condition {
        let Some(inner) = tree.first_child(e) else { return FollowBranch::Both };
        e = inner;
    }
    e = dataflow::skip_parens_down(f, e);
    let sel = match tree.k(e) {
        K::DotQualified | K::SafeQualified => qualified_parts(f, e).map_or(e, |(_, s)| s),
        _ => e,
    };
    if tree.k(sel) == K::Call && is_wakelock_is_held_call(cx, sel) {
        return FollowBranch::Then;
    }
    if tree.k(sel) == K::Binary && matches!(f.op_kind(sel), T::ExclEq | T::ExclEqEq) {
        if let Some(rhs) = tree.last_child(sel).map(|r| dataflow::skip_parens_down(f, r)) {
            if tree.k(rhs) == K::Null {
                return FollowBranch::Then;
            }
        }
    }
    FollowBranch::Both
}

#[derive(Clone, Debug)]
struct CfgEdge {
    from: usize,
    to: usize,
    is_exc: bool,
    label: Option<&'static str>,
}

#[derive(Clone, Debug)]
struct CfgNode {
    ast: Option<u32>,
    label: Option<String>,
    is_exit: bool,
    is_release: bool,
    edges: Vec<CfgEdge>,
}

struct Cfg {
    nodes: Vec<CfgNode>,
    normal_exit: usize,
    exc_exit: usize,
    ast_to_node: Vec<(u32, usize)>,
}

impl Cfg {
    fn new() -> Self {
        let nodes = vec![
            CfgNode { ast: None, label: Some("exit".into()), is_exit: true, is_release: false, edges: Vec::new() },
            CfgNode { ast: None, label: Some("exit".into()), is_exit: true, is_release: false, edges: Vec::new() },
        ];
        Cfg { nodes, normal_exit: 0, exc_exit: 1, ast_to_node: Vec::new() }
    }

    fn add_node(&mut self, ast: Option<u32>, label: Option<String>, is_release: bool) -> usize {
        let id = self.nodes.len();
        self.nodes.push(CfgNode { ast, label, is_exit: false, is_release, edges: Vec::new() });
        if let Some(a) = ast {
            self.ast_to_node.push((a, id));
        }
        id
    }

    fn add_edge(&mut self, from: usize, to: usize, is_exc: bool, label: Option<&'static str>) {
        if !self.nodes[from].edges.iter().any(|e| e.to == to && e.is_exc == is_exc && e.label == label) {
            self.nodes[from].edges.push(CfgEdge { from, to, is_exc, label });
        }
    }

    fn node_for_ast(&self, ast: u32) -> Option<usize> {
        self.ast_to_node.iter().find(|(a, _)| *a == ast).map(|(_, id)| *id)
    }
}

#[derive(Clone)]
struct LoopCtx {
    label: Option<String>,
    break_target: usize,
    continue_target: usize,
    finally_depth: usize,
}

#[derive(Clone)]
struct TryCtx {
    exc_target: usize,
    catch_entries: Vec<(Option<String>, usize)>,
    catches_exception: bool,
    finally_block: Option<u32>,
}

struct Builder<'b, 's, 'a> {
    cx: &'b mut Typed<'s, 'a>,
    cfg: Cfg,
    loops: Vec<LoopCtx>,
    trys: Vec<TryCtx>,
    finally_clones: usize,
}

impl<'b, 's, 'a> Builder<'b, 's, 'a> {
    fn new(cx: &'b mut Typed<'s, 'a>) -> Self {
        Builder { cx, cfg: Cfg::new(), loops: Vec::new(), trys: Vec::new(), finally_clones: 0 }
    }

    fn current_exc_target(&self) -> usize {
        self.trys.last().map_or(self.cfg.exc_exit, |t| t.exc_target)
    }

    fn wrap_finally(&mut self, stop_depth: usize, final_target: usize) -> (usize, Option<&'static str>) {
        let blocks: Vec<u32> = self.trys[stop_depth..].iter().filter_map(|t| t.finally_block).collect();
        if blocks.is_empty() || self.finally_clones > 64 {
            return (final_target, None);
        }
        let mut target = final_target;
        for fin in blocks {
            self.finally_clones += 1;
            let saved_trys = self.trys.clone();
            if !self.trys.is_empty() {
                self.trys.pop();
            }
            let entry = self.build_node(fin, target);
            self.trys = saved_trys;
            target = entry;
        }
        (target, Some("finally"))
    }

    fn catch_type_fq(&mut self, catch_node: u32) -> Option<String> {
        let f = self.cx.f;
        let tree = f.tree;
        let param = value_params(f, catch_node).next().or_else(|| tree.child(catch_node, K::ValueParameter))?;
        let ty_ref = tree.child(param, K::TypeReference)?;
        let t = self.cx.sem.type_of_ref(ty_ref);
        ty::fq_of(&t).map(str::to_string)
    }

    fn is_broad_catch(&self, fq: Option<&str>) -> bool {
        matches!(fq, Some("java.lang.Exception" | "kotlin.Exception" | "java.lang.Throwable" | "kotlin.Throwable"))
    }

    fn build_node(&mut self, n: u32, next: usize) -> usize {
        let k = self.cx.f.tree.k(n);
        match k {
            K::Block => {
                // Keep a lightweight invisible node (`label: None`) for `UBlockExpression` so
                // `describe_path` emits `→ then → ...` / `→ finally → ...` identically to lint.
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                let mut cur_next = next;
                for &stmt in kids.iter().rev() {
                    cur_next = self.build_node(stmt, cur_next);
                }
                let blk_node = self.cfg.add_node(Some(n), None, false);
                self.cfg.add_edge(blk_node, cur_next, false, None);
                blk_node
            }
            K::Parenthesized | K::Annotated | K::Condition | K::Then | K::Else | K::Body | K::LoopRange => {
                if let Some(inner) = self.cx.f.tree.first_child(n) {
                    self.build_node(inner, next)
                } else {
                    next
                }
            }
            K::Labeled => {
                let label = self
                    .cx
                    .f
                    .tree
                    .child(n, K::LabelQualifier)
                    .map(|l| self.cx.f.text_str(l).trim_end_matches('@').trim_matches('`').to_string());
                let Some(inner) = self.cx.f.tree.last_child(n) else { return next };
                if matches!(self.cx.f.tree.k(inner), K::For | K::While | K::DoWhile) {
                    self.build_loop(inner, label, next)
                } else {
                    self.build_node(inner, next)
                }
            }
            K::Return => {
                if let Some(lbl) = self.cx.f.tree.child(n, K::LabelQualifier) {
                    let lbl_name = self.cx.f.text_str(lbl).trim_start_matches('@').trim_matches('`');
                    let fn_name = self
                        .cx
                        .f
                        .tree
                        .ancestor(n, &[K::Fun])
                        .and_then(|fun| self.cx.f.name_node(fun))
                        .map(|x| self.cx.f.text_str(x).trim_matches('`'));
                    if fn_name != Some(lbl_name) {
                        if let Some(expr) = self.cx.f.tree.children(n).find(|&c| is_expression(self.cx.f.tree.k(c))) {
                            return self.build_node(expr, next);
                        }
                        return next;
                    }
                }
                let (exit, fin_lbl) = self.wrap_finally(0, self.cfg.normal_exit);
                let ret_node = self.cfg.add_node(Some(n), Some("return".into()), false);
                self.cfg.add_edge(ret_node, exit, false, fin_lbl);
                if let Some(expr) = self.cx.f.tree.children(n).find(|&c| is_expression(self.cx.f.tree.k(c))) {
                    self.build_node(expr, ret_node)
                } else {
                    ret_node
                }
            }
            K::Throw => {
                let exc_target = self.current_exc_target();
                let throw_node = self.cfg.add_node(Some(n), Some("throw".into()), false);
                if let Some(t) = self.trys.last().cloned() {
                    for &(_, catch_entry) in &t.catch_entries {
                        self.cfg.add_edge(throw_node, catch_entry, true, Some("catch"));
                    }
                    if !t.catches_exception {
                        self.cfg.add_edge(throw_node, exc_target, true, None);
                    }
                } else {
                    self.cfg.add_edge(throw_node, exc_target, true, None);
                }
                if let Some(expr) = self.cx.f.tree.children(n).find(|&c| is_expression(self.cx.f.tree.k(c))) {
                    self.build_node(expr, throw_node)
                } else {
                    throw_node
                }
            }
            K::Break | K::Continue => {
                let is_break = k == K::Break;
                let label = self
                    .cx
                    .f
                    .tree
                    .child(n, K::LabelQualifier)
                    .map(|l| self.cx.f.text_str(l).trim_start_matches('@').trim_matches('`').to_string());
                let found = match &label {
                    Some(lbl) => self.loops.iter().rev().find(|l| l.label.as_deref() == Some(lbl.as_str())).cloned(),
                    None => self.loops.last().cloned(),
                };
                if let Some(lctx) = found {
                    let raw_target = if is_break { lctx.break_target } else { lctx.continue_target };
                    let (target, fin_lbl) = self.wrap_finally(lctx.finally_depth, raw_target);
                    let lbl = if is_break { "break" } else { "continue" };
                    let jump = self.cfg.add_node(Some(n), Some(lbl.into()), false);
                    self.cfg.add_edge(jump, target, false, fin_lbl);
                    jump
                } else {
                    next
                }
            }
            K::If => {
                let cond = self.cx.f.tree.child(n, K::Condition);
                let then_b = self.cx.f.tree.child(n, K::Then);
                let else_b = self.cx.f.tree.child(n, K::Else);
                let follow = cond.map_or(FollowBranch::Both, |c| check_branch_paths(self.cx, c));
                let then_entry = then_b.map_or(next, |t| self.build_node(t, next));
                let branch = self.cfg.add_node(Some(n), Some("if".into()), false);
                self.cfg.add_edge(branch, then_entry, false, Some("then"));
                if follow == FollowBranch::Both {
                    if let Some(eb) = else_b {
                        let else_entry = self.build_node(eb, next);
                        self.cfg.add_edge(branch, else_entry, false, Some("else"));
                    } else {
                        self.cfg.add_edge(branch, next, false, None);
                    }
                }
                if let Some(c) = cond {
                    self.build_node(c, branch)
                } else {
                    branch
                }
            }
            K::When => {
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                let subject = kids.iter().copied().find(|&c| self.cx.f.tree.k(c) != K::WhenEntry);
                let entries: Vec<u32> = kids.into_iter().filter(|&c| self.cx.f.tree.k(c) == K::WhenEntry).collect();
                let mut has_else = false;
                let dispatch = self.cfg.add_node(Some(n), Some("when".into()), false);
                for entry in entries {
                    let ekids: Vec<u32> = self.cx.f.tree.children(entry).collect();
                    let is_else = !ekids
                        .iter()
                        .any(|&c| matches!(self.cx.f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern));
                    if is_else {
                        has_else = true;
                    }
                    let body = ekids.last().copied().filter(|&c| {
                        !matches!(
                            self.cx.f.tree.k(c),
                            K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard
                        )
                    });
                    let mut entry_start = body.map_or(next, |b| self.build_node(b, next));
                    for &cond_c in ekids.iter().rev() {
                        if matches!(
                            self.cx.f.tree.k(cond_c),
                            K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard
                        ) {
                            entry_start = self.build_node(cond_c, entry_start);
                        }
                    }
                    self.cfg.add_edge(dispatch, entry_start, false, if is_else { Some("else") } else { None });
                }
                if !has_else {
                    self.cfg.add_edge(dispatch, next, false, None);
                }
                if let Some(s) = subject {
                    self.build_node(s, dispatch)
                } else {
                    dispatch
                }
            }
            K::For | K::While | K::DoWhile => self.build_loop(n, None, next),
            K::Try => {
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                let try_block = kids.iter().copied().find(|&c| self.cx.f.tree.k(c) == K::Block);
                let catches: Vec<u32> = kids.iter().copied().filter(|&c| self.cx.f.tree.k(c) == K::Catch).collect();
                let finally_block = kids
                    .iter()
                    .copied()
                    .find(|&c| self.cx.f.tree.k(c) == K::Finally)
                    .and_then(|fin| self.cx.f.tree.child(fin, K::Block));

                let (after_try_normal, fin_normal_edge) = if let Some(fin) = finally_block {
                    let fin_entry = self.build_node(fin, next);
                    let bridge = self.cfg.add_node(None, None, false);
                    self.cfg.add_edge(bridge, fin_entry, false, Some("finally"));
                    (bridge, true)
                } else {
                    (next, false)
                };
                let _ = fin_normal_edge;

                let outer_exc = self.current_exc_target();
                let after_try_exc = if let Some(fin) = finally_block {
                    let saved_trys = self.trys.clone();
                    let fin_exc_entry = self.build_node(fin, outer_exc);
                    self.trys = saved_trys;
                    let bridge = self.cfg.add_node(None, None, false);
                    self.cfg.add_edge(bridge, fin_exc_entry, false, Some("finally"));
                    bridge
                } else {
                    outer_exc
                };

                let mut catch_entries = Vec::new();
                let mut catches_exception = false;
                let mut broad_catch_entry = None;
                self.trys.push(TryCtx {
                    exc_target: after_try_exc,
                    catch_entries: Vec::new(),
                    catches_exception: false,
                    finally_block,
                });
                for c in catches {
                    let fq = self.catch_type_fq(c);
                    let broad = self.is_broad_catch(fq.as_deref());
                    let body_entry = if let Some(blk) = self.cx.f.tree.child(c, K::Block) {
                        self.build_node(blk, after_try_normal)
                    } else {
                        after_try_normal
                    };
                    let catch_node = self.cfg.add_node(Some(c), Some("catch".into()), false);
                    self.cfg.add_edge(catch_node, body_entry, false, None);
                    if broad && broad_catch_entry.is_none() {
                        catches_exception = true;
                        broad_catch_entry = Some(catch_node);
                    }
                    catch_entries.push((fq, catch_node));
                }
                self.trys.pop();

                let exc_dispatch = self.cfg.add_node(None, None, false);
                if let Some(broad_entry) = broad_catch_entry {
                    self.cfg.add_edge(exc_dispatch, broad_entry, true, Some("catch"));
                } else {
                    for &(_, entry) in &catch_entries {
                        self.cfg.add_edge(exc_dispatch, entry, true, Some("catch"));
                    }
                    self.cfg.add_edge(exc_dispatch, after_try_exc, true, None);
                }

                self.trys.push(TryCtx {
                    exc_target: exc_dispatch,
                    catch_entries,
                    catches_exception,
                    finally_block,
                });
                let body_entry = try_block.map_or(after_try_normal, |b| self.build_node(b, after_try_normal));
                self.trys.pop();

                let try_node = self.cfg.add_node(Some(n), Some("try".into()), false);
                self.cfg.add_edge(try_node, body_entry, false, None);
                try_node
            }
            K::Binary => {
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                if kids.len() == 3 {
                    let op = self.cx.f.op_kind(n);
                    let (lhs, rhs) = (kids[0], kids[2]);
                    if matches!(op, T::AndAnd | T::OrOr | T::Elvis) {
                        let rhs_entry = self.build_node(rhs, next);
                        let lbl = match op {
                            T::AndAnd => Some("&&".into()),
                            T::OrOr => Some("||".into()),
                            _ => None,
                        };
                        let branch = self.cfg.add_node(Some(n), lbl, false);
                        self.cfg.add_edge(branch, rhs_entry, false, if op == T::Elvis { Some("elvis") } else { None });
                        self.cfg.add_edge(branch, next, false, None);
                        return self.build_node(lhs, branch);
                    }
                    let rhs_entry = self.build_node(rhs, next);
                    return self.build_node(lhs, rhs_entry);
                }
                self.build_children_seq(n, next)
            }
            K::SafeQualified => {
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                if kids.len() == 2 {
                    let sel_entry = self.build_node(kids[1], next);
                    let branch = self.cfg.add_node(Some(n), None, false);
                    self.cfg.add_edge(branch, sel_entry, false, None);
                    self.cfg.add_edge(branch, next, false, Some("?."));
                    return self.build_node(kids[0], branch);
                }
                self.build_children_seq(n, next)
            }
            K::Call => {
                let is_rel = is_wakelock_release(self.cx, n);
                let name_label = callee_name(self.cx.f, n)
                    .map(unquote)
                    .and_then(|b| std::str::from_utf8(b).ok())
                    .map(|s| format!("{s}()"));
                let call_node = self.cfg.add_node(Some(n), name_label, is_rel);
                self.cfg.add_edge(call_node, next, false, None);
                if call_can_throw(self.cx, n) {
                    let exc = self.current_exc_target();
                    self.cfg.add_edge(call_node, exc, true, None);
                }
                let is_inline_lambda_call = self
                    .cx
                    .f
                    .tree
                    .first_child(n)
                    .filter(|&c| self.cx.f.tree.k(c) == K::NameRef)
                    .is_some_and(|c| matches!(self.cx.f.text_str(c).trim_matches('`'), "let" | "run" | "with" | "apply" | "also" | "synchronized"));

                let mut cur = call_node;
                if is_inline_lambda_call {
                    if let Some(la) = self.cx.f.tree.children(n).find(|&c| self.cx.f.tree.k(c) == K::LambdaArgument) {
                        if let Some(lam) = self.cx.f.tree.first_child(la) {
                            if let Some(blk) = self.cx.f.tree.child(lam, K::Block) {
                                cur = self.build_node(blk, cur);
                            }
                        }
                    }
                }
                if let Some(arg_list) = self.cx.f.tree.child(n, K::ValueArgumentList) {
                    let args: Vec<u32> = self.cx.f.tree.children(arg_list).collect();
                    for &arg in args.iter().rev() {
                        if let Some(expr) = arg_expression(self.cx.f, arg) {
                            if self.cx.f.tree.k(expr) == K::Lambda && is_inline_lambda_call {
                                if let Some(blk) = self.cx.f.tree.child(expr, K::Block) {
                                    cur = self.build_node(blk, cur);
                                }
                            } else {
                                cur = self.build_node(expr, cur);
                            }
                        }
                    }
                }
                cur
            }
            K::Lambda | K::FunctionLiteral | K::ObjectLiteral | K::Class | K::ObjectDeclaration | K::Fun => next,
            _ => self.build_children_seq(n, next),
        }
    }

    fn build_children_seq(&mut self, n: u32, next: usize) -> usize {
        let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
        let mut cur = next;
        for &c in kids.iter().rev() {
            cur = self.build_node(c, cur);
        }
        cur
    }

    fn build_loop(&mut self, n: u32, label: Option<String>, next: usize) -> usize {
        let k = self.cx.f.tree.k(n);
        let node_lbl = if k == K::For { "for" } else { "loop" };
        let header = self.cfg.add_node(Some(n), Some(node_lbl.into()), false);
        self.loops.push(LoopCtx {
            label,
            break_target: next,
            continue_target: header,
            finally_depth: self.trys.len(),
        });
        let body = self.cx.f.tree.child(n, K::Body);
        let cond = if k == K::For { self.cx.f.tree.child(n, K::LoopRange) } else { self.cx.f.tree.child(n, K::Condition) };
        let entry = match k {
            K::DoWhile => {
                let cond_entry = cond.map_or(header, |c| self.build_node(c, header));
                let body_entry = body.map_or(cond_entry, |b| self.build_node(b, cond_entry));
                self.cfg.add_edge(header, body_entry, false, Some("loop"));
                self.cfg.add_edge(header, next, false, None);
                body_entry
            }
            _ => {
                let body_entry = body.map_or(header, |b| self.build_node(b, header));
                let branch = self.cfg.add_node(None, None, false);
                self.cfg.add_edge(branch, body_entry, false, Some("loop"));
                self.cfg.add_edge(branch, next, false, None);
                let cond_entry = cond.map_or(branch, |c| self.build_node(c, branch));
                self.cfg.add_edge(header, cond_entry, false, None);
                header
            }
        };
        self.loops.pop();
        entry
    }
}

struct DfsState {
    visited: Vec<bool>,
    path: Vec<CfgEdge>,
    exit_paths: Vec<Vec<CfgEdge>>,
    release_nodes: Vec<usize>,
}

fn dfs(cfg: &Cfg, node: usize, st: &mut DfsState) -> u32 {
    if st.visited[node] {
        return 0;
    }
    st.visited[node] = true;

    let n = &cfg.nodes[node];
    if n.is_release {
        st.release_nodes.push(node);
        return 0;
    }
    if n.is_exit {
        st.exit_paths.push(st.path.clone());
        let has_exc = st.path.iter().any(|e| e.is_exc);
        return SEEN_EXIT | if has_exc { SEEN_EXCEPTION } else { 0 };
    }

    let mut result = 0;
    for edge in &n.edges {
        st.path.push(edge.clone());
        result |= dfs(cfg, edge.to, st);
        st.path.pop();
        if (result & SEEN_EXIT) != 0 {
            break;
        }
    }
    result
}

fn describe_path(cfg: &Cfg, path: &[CfgEdge]) -> String {
    if path.is_empty() {
        return String::new();
    }
    let mut sb = String::new();
    if let Some(first) = cfg.nodes[path[0].from].label.as_deref() {
        sb.push_str(first);
    }
    for edge in path {
        let label = edge.label;
        let to_desc = cfg.nodes[edge.to].label.as_deref();
        if to_desc.is_none() && label.is_none() {
            continue;
        }
        if !sb.is_empty() {
            let show_label = label.is_some_and(|l| {
                Some(l) != to_desc && l != "java.lang.Exception" && l != "java.lang.RuntimeException" && l != "catch"
            });
            if show_label {
                sb.push_str(" → ");
                sb.push_str(label.unwrap());
                if to_desc.is_none() {
                    continue;
                }
                sb.push(' ');
            } else {
                if to_desc.is_none() {
                    continue;
                }
                sb.push_str(" → ");
            }
        }
        if let Some(d) = to_desc {
            sb.push_str(d);
        }
    }
    sb
}

fn check_flow(cx: &mut Typed, method: u32, acquire_call: u32, out: &mut Sink) {
    // Fast pre-check: method text must mention "release".
    let method_text = cx.f.text(method);
    if !method_text.windows(b"release".len()).any(|w| w == b"release") {
        return;
    }

    // Collect all `WakeLock.release()` calls inside `method`.
    let mut release_calls = Vec::new();
    for n in cx.f.tree.descendants(method) {
        if cx.f.tree.k(n) == K::Call && is_wakelock_release(cx, n) {
            release_calls.push(n);
        }
    }
    if release_calls.is_empty() {
        return;
    }

    let body = cx
        .f
        .tree
        .child(method, K::Block)
        .or_else(|| cx.f.tree.children(method).find(|&c| is_expression(cx.f.tree.k(c))));
    let Some(body) = body else { return };

    let mut builder = Builder::new(cx);
    let normal_exit = builder.cfg.normal_exit;
    builder.build_node(body, normal_exit);
    let cfg = builder.cfg;

    let Some(start) = cfg.node_for_ast(acquire_call) else { return };
    let mut st = DfsState {
        visited: vec![false; cfg.nodes.len()],
        path: Vec::new(),
        exit_paths: Vec::new(),
        release_nodes: Vec::new(),
    };
    let result = dfs(&cfg, start, &mut st);
    if (result & SEEN_EXIT) == 0 {
        return;
    }

    if !flow_is_modelled(cx, body, &cfg, st.exit_paths.first().map_or(&[][..], Vec::as_slice)) {
        return;
    }
    let seen_exception = (result & SEEN_EXCEPTION) != 0;
    let path_str = st.exit_paths.first().map(|p| describe_path(&cfg, p)).unwrap_or_default();

    let mut msg = String::from("The `release()` call is not always reached");
    if !path_str.is_empty() || seen_exception {
        msg.push_str(" (");
        if seen_exception {
            msg.push_str("because of a possible exception");
            if !path_str.is_empty() {
                msg.push_str(" in the path ");
                msg.push_str(&path_str);
            }
        } else {
            msg.push_str("can exit the method via path ");
            msg.push_str(&path_str);
        }
        msg.push_str("; use try/finally to ensure `release` is always called)");
    }

    let release_call = st
        .release_nodes
        .first()
        .and_then(|&nid| cfg.nodes[nid].ast)
        .or_else(|| release_calls.first().copied());
    let Some(release_call) = release_call else { return };

    out.report(&WAKELOCK, acquire_call, call_name_offset(cx.f, release_call), msg);
}

// --- LintCheck implementation -------------------------------------------------------------------

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let Some(name) = callee_name(cx.f, call).map(unquote) else { return };
        match name {
            b"acquire" => {
                if has_any_args(cx.f, call) {
                    return;
                }
                if !is_member_in_class(cx, call, WAKELOCK_CLS) {
                    return;
                }
                let loc = qualified_call_offset(cx.f, call);
                out.fact(ACQUIRE_FACT, call, loc, b"", b"", b"", 0);
                if out.is_enabled(&WAKELOCK_TIMEOUT) {
                    out.report(
                        &WAKELOCK_TIMEOUT,
                        call,
                        loc,
                        "Provide a timeout when requesting a wakelock with `PowerManager.Wakelock.acquire(long timeout)`. This will ensure the OS will cleanup any wakelocks that last longer than you intend, and will save your user's battery.",
                    );
                }
                if !out.is_enabled(&WAKELOCK) {
                    return;
                }
                if receiver_is_field(cx, call) != Some(false) {
                    return;
                }
                if let Some(method) = dataflow::enclosing_method(cx.f, call) {
                    check_flow(cx, method, call, out);
                }
            }
            b"release" => {
                if !is_member_in_class(cx, call, WAKELOCK_CLS) {
                    return;
                }
                let loc = qualified_call_offset(cx.f, call);
                out.fact(RELEASE_FACT, call, loc, b"", b"", b"", 0);
                if !out.is_enabled(&WAKELOCK) {
                    return;
                }
                let Some(method) = dataflow::enclosing_method(cx.f, call) else { return };
                if cx.f.tree.k(method) == K::Fun && cx.f.name(method).map(unquote) == Some(b"onDestroy") {
                    if let Some(class) = cx.f.tree.ancestor(method, &[K::Class, K::ObjectDeclaration, K::ObjectLiteral]) {
                        if cx.class_node_is_subclass_of(class, ACTIVITY_CLS) {
                            out.report(&WAKELOCK, call, loc, "Wakelocks should be released in `onPause`, not `onDestroy`");
                        }
                    }
                }
            }
            b"newWakeLock" => {
                if !out.is_enabled(&WAKELOCK) {
                    return;
                }
                if !is_member_in_class(cx, call, POWER_MANAGER_CLS) {
                    return;
                }
                let args: Vec<u32> = value_args(cx.f, call).collect();
                if args.len() != 2 {
                    return;
                }
                let Some(arg0) = arg_expression(cx.f, args[0]) else { return };
                if let Some(flags) = eval_int_const(cx, arg0, 0) {
                    if (flags & BOTH_FLAGS) == BOTH_FLAGS {
                        out.report(
                            &WAKELOCK,
                            call,
                            cx.f.span(arg0).0,
                            "Should not set both `PARTIAL_WAKE_LOCK` and `ACQUIRE_CAUSES_WAKEUP`. If you do not want the screen to turn on, get rid of `ACQUIRE_CAUSES_WAKEUP`",
                        );
                    }
                }
            }
            _ => {}
        }
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&WAKELOCK) {
            return;
        }
        if !p.own(RELEASE_FACT).is_empty() {
            return;
        }
        if let Some(first) = p.own_lint_order(ACQUIRE_FACT).first().copied() {
            if !out.suppressed_at(&WAKELOCK, first) {
                out.report(&WAKELOCK, first, "Found a wakelock `acquire()` but no `release()` calls anywhere");
            }
        }
    }
}
