//! lint's `TraceSectionDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TraceSectionDetector.kt`.
//! Issues:
//! - UnclosedTrace: Incorrect trace section usage (kotlin-semantic)
//!
//! Builds an intra-procedural control-flow graph of the enclosing function for each resolved call
//! to `android.os.Trace.beginSection`, `android.os.Trace.traceBegin`, or
//! `androidx.tracing.Trace.beginSection`, then performs lint's depth-tracking DFS looking for any
//! path that reaches a `suspend` call, an early/normal return, or an uncaught exception before the
//! matching `endSection` / `traceEnd`.

use super::types::Typed;
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclId};
use crate::sem::ty;
use crate::sem::Sig;

pub const IMPLEMENTED: bool = true;

pub static UNCLOSED_TRACE: RuleMeta = RuleMeta {
    id: "UnclosedTrace",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNCLOSED_TRACE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const PLATFORM_TRACE_FQ: &str = "android.os.Trace";
const ANDROIDX_TRACE_FQ: &str = "androidx.tracing.Trace";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TraceFamily {
    PlatformPublic, // android.os.Trace.beginSection / endSection
    PlatformSystem, // android.os.Trace.traceBegin / traceEnd
    AndroidX,       // androidx.tracing.Trace.beginSection / endSection
}

impl TraceFamily {
    fn begin_name(self) -> &'static str {
        match self {
            TraceFamily::PlatformSystem => "traceBegin",
            TraceFamily::PlatformPublic | TraceFamily::AndroidX => "beginSection",
        }
    }

    fn end_name(self) -> &'static str {
        match self {
            TraceFamily::PlatformSystem => "traceEnd",
            TraceFamily::PlatformPublic | TraceFamily::AndroidX => "endSection",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum SearchResult {
    FoundNothing,
    FoundSuspend,
    FoundReturn,
    FoundException,
}

#[derive(Default)]
pub struct Check;

fn classify_begin_call(cx: &mut Typed, call: u32) -> Option<TraceFamily> {
    let f = cx.f;
    let callee = f.tree.first_child(call).filter(|&c| f.tree.k(c) == K::NameRef)?;
    let name = f.text_str(callee).trim_matches('`');
    if !matches!(name, "beginSection" | "traceBegin") {
        return None;
    }
    cx.for_all_callees(call, |_, c| match (name, &*c.sig.owner) {
        ("beginSection", PLATFORM_TRACE_FQ) => Some(TraceFamily::PlatformPublic),
        ("traceBegin", PLATFORM_TRACE_FQ) => Some(TraceFamily::PlatformSystem),
        ("beginSection", ANDROIDX_TRACE_FQ) => Some(TraceFamily::AndroidX),
        _ => None,
    })
}

fn classify_end_call(cx: &mut Typed, call: u32) -> Option<TraceFamily> {
    let f = cx.f;
    let callee = f.tree.first_child(call).filter(|&c| f.tree.k(c) == K::NameRef)?;
    let name = f.text_str(callee).trim_matches('`');
    if !matches!(name, "endSection" | "traceEnd") {
        return None;
    }
    cx.for_all_callees(call, |_, c| match (name, &*c.sig.owner) {
        ("endSection", PLATFORM_TRACE_FQ) => Some(TraceFamily::PlatformPublic),
        ("traceEnd", PLATFORM_TRACE_FQ) => Some(TraceFamily::PlatformSystem),
        ("endSection", ANDROIDX_TRACE_FQ) => Some(TraceFamily::AndroidX),
        _ => None,
    })
}

fn is_trace_enabled_cond(cx: &mut Typed, expr: u32) -> bool {
    let f = cx.f;
    let tree = f.tree;
    let mut e = expr;
    if tree.k(e) == K::Condition {
        let Some(inner) = tree.first_child(e) else { return false };
        e = inner;
    }
    e = deparenthesize(f, e);
    let call = match tree.k(e) {
        K::Call => e,
        K::DotQualified | K::SafeQualified => match tree.last_child(e) {
            Some(c) if tree.k(c) == K::Call => c,
            _ => return false,
        },
        _ => return false,
    };
    let Some(callee) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return false };
    let name = f.text_str(callee).trim_matches('`');
    if !matches!(name, "isEnabled" | "isTagEnabled") {
        return false;
    }
    cx.for_all_callees(call, |_, c| {
        let ok = match (name, &*c.sig.owner) {
            ("isEnabled", PLATFORM_TRACE_FQ | ANDROIDX_TRACE_FQ) => true,
            ("isTagEnabled", PLATFORM_TRACE_FQ) => true,
            _ => false,
        };
        Some(ok)
    }) == Some(true)
}

fn is_trace_api_sig(sig: &Sig) -> bool {
    matches!(&*sig.owner, PLATFORM_TRACE_FQ | ANDROIDX_TRACE_FQ)
        && matches!(&*sig.name, "beginSection" | "endSection" | "traceBegin" | "traceEnd" | "isEnabled" | "isTagEnabled")
}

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
    sig.owner.is_empty() || &*sig.owner == "kotlin"
        && matches!(&*sig.name, "let" | "run" | "with" | "apply" | "also")
}

/// Conservative check for lint's `ControlFlowGraph.Builder.isSafe(UExpression)` on a project
/// Kotlin function body: returns `true` if the body is definitely safe (or might be considered
/// safe by lint), `false` only when it definitely contains a `throw` or a call.
fn project_body_may_be_safe(cx: &Typed, id: DeclId) -> bool {
    let fsd = &cx.sem.w.files[id.0 as usize];
    let decl = &fsd.decls[id.1 as usize];
    let node = decl.node;
    let check_tree = |f: &KtFile, fun: u32| -> bool {
        let tree = f.tree;
        if fun >= tree.len() as u32 || tree.k(fun) != K::Fun {
            return true;
        }
        // Abstract / bodyless function (interface or abstract class) cannot be proved safe by lint.
        let has_body = tree.children(fun).any(|c| matches!(tree.k(c), K::Block) || is_expression(tree.k(c)));
        if !has_body {
            return false;
        }
        // Scan body for `throw` or any `K::Call`: if none, lint's `isSafe(UExpression)` returns true.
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

/// Whether `call` can throw an exception in lint's default Kotlin CFG (`strict = false`).
/// Conservative: returns `false` on unresolved calls or safe methods so we never over-report.
fn call_can_throw(cx: &mut Typed, call: u32) -> bool {
    let Ok(callees) = cx.callees(call) else {
        return false;
    };
    if callees.is_empty() {
        return false;
    }
    for c in &callees {
        let sig = &c.sig;
        if is_trace_api_sig(sig) {
            return false;
        }
        if matches!(&*sig.name, "emptyList" | "equals" | "isEmpty" | "listOf") {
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

fn call_is_suspend(cx: &mut Typed, call: u32) -> bool {
    cx.for_all_callees(call, |_, c| Some((c.sig.flags & flag::SUSPEND) != 0)) == Some(true)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CallKind {
    Normal,
    Begin(TraceFamily),
    End(TraceFamily),
    Suspend,
}

#[derive(Clone, Debug)]
struct CfgNode {
    call_kind: Option<CallKind>,
    is_exit: bool,
    edges: Vec<(usize, bool)>, // (target_node, is_exception_edge)
}

struct Cfg {
    nodes: Vec<CfgNode>,
    normal_exit: usize,
    exc_exit: usize,
    /// Map from AST node id (`K::Call` of beginSection/traceBegin) to CFG node index.
    ast_to_node: Vec<(u32, usize)>,
}

impl Cfg {
    fn new() -> Self {
        let mut nodes = Vec::new();
        nodes.push(CfgNode { call_kind: None, is_exit: true, edges: Vec::new() }); // 0 = normal_exit
        nodes.push(CfgNode { call_kind: None, is_exit: true, edges: Vec::new() }); // 1 = exc_exit
        Cfg { nodes, normal_exit: 0, exc_exit: 1, ast_to_node: Vec::new() }
    }

    fn add_node(&mut self, ast: Option<u32>, call_kind: Option<CallKind>) -> usize {
        let id = self.nodes.len();
        self.nodes.push(CfgNode { call_kind, is_exit: false, edges: Vec::new() });
        if let Some(a) = ast {
            self.ast_to_node.push((a, id));
        }
        id
    }

    fn add_edge(&mut self, from: usize, to: usize, is_exc: bool) {
        if !self.nodes[from].edges.contains(&(to, is_exc)) {
            self.nodes[from].edges.push((to, is_exc));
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
    /// Target for `java.lang.Exception` (either a catch clause catching Exception/Throwable, or
    /// the outer exc target / finally).
    exc_target: usize,
    /// All catch clause entry nodes (so explicit `throw` / calls inside try can enter them).
    catch_entries: Vec<(Option<String>, usize)>,
    /// Whether one of the catch clauses catches `Exception` or `Throwable` (so default Kotlin call
    /// exceptions do NOT escape this try).
    catches_exception: bool,
    /// AST node of `finally` block (cloned for normal/return/break/continue/exception exits).
    finally_block: Option<u32>,
}

struct Builder<'b, 's, 'a> {
    cx: &'b mut Typed<'s, 'a>,
    cfg: Cfg,
    loops: Vec<LoopCtx>,
    trys: Vec<TryCtx>,
    /// Guard against pathological finally nesting explosion.
    finally_clones: usize,
}

impl<'b, 's, 'a> Builder<'b, 's, 'a> {
    fn new(cx: &'b mut Typed<'s, 'a>) -> Self {
        Builder { cx, cfg: Cfg::new(), loops: Vec::new(), trys: Vec::new(), finally_clones: 0 }
    }

    fn current_exc_target(&self) -> usize {
        self.trys.last().map_or(self.cfg.exc_exit, |t| t.exc_target)
    }

    /// Build a chain of enclosing `finally` blocks from top of stack down to `stop_depth`,
    /// terminating at `final_target` (with `is_exc` edge flag on the final jump).
    fn wrap_finally(&mut self, stop_depth: usize, final_target: usize, is_exc: bool) -> usize {
        let blocks: Vec<u32> = self.trys[stop_depth..].iter().filter_map(|t| t.finally_block).collect();
        if blocks.is_empty() || self.finally_clones > 64 {
            return final_target;
        }
        let mut target = final_target;
        // Innermost finally runs first, outermost runs last -> build from outermost backwards.
        for fin in blocks {
            self.finally_clones += 1;
            let saved_trys = self.trys.clone();
            // Inside a finally clone, pop its try frame so exceptions inside finally escape outward.
            if !self.trys.is_empty() {
                self.trys.pop();
            }
            let entry = self.build_node(fin, target);
            self.trys = saved_trys;
            let _ = is_exc;
            target = entry;
        }
        target
    }

    fn catch_type_fq(&mut self, catch_node: u32) -> Option<String> {
        let f = self.cx.f;
        let tree = f.tree;
        let param = value_params(f, catch_node)
            .next()
            .or_else(|| tree.child(catch_node, K::ValueParameter))?;
        let ty_ref = tree.child(param, K::TypeReference)?;
        let t = self.cx.sem.type_of_ref(ty_ref);
        ty::fq_of(&t).map(str::to_string)
    }

    fn is_broad_catch(&self, fq: Option<&str>) -> bool {
        matches!(
            fq,
            Some("java.lang.Exception" | "kotlin.Exception" | "java.lang.Throwable" | "kotlin.Throwable")
        )
    }

    /// Build CFG for AST node `n`, returning its entry CFG node index. Normal completion flows to `next`.
    fn build_node(&mut self, n: u32, next: usize) -> usize {
        let k = self.cx.f.tree.k(n);
        match k {
            K::Block => {
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                let mut cur_next = next;
                for &stmt in kids.iter().rev() {
                    cur_next = self.build_node(stmt, cur_next);
                }
                cur_next
            }
            K::Parenthesized | K::Annotated | K::Condition | K::Then | K::Else | K::Body | K::LoopRange => {
                if let Some(inner) = self.cx.f.tree.first_child(n) {
                    self.build_node(inner, next)
                } else {
                    next
                }
            }
            K::Labeled => {
                let label = self.cx.f.tree.child(n, K::LabelQualifier).map(|l| {
                    self.cx.f.text_str(l).trim_end_matches('@').trim_matches('`').to_string()
                });
                let Some(inner) = self.cx.f.tree.last_child(n) else { return next };
                if matches!(self.cx.f.tree.k(inner), K::For | K::While | K::DoWhile) {
                    self.build_loop(inner, label, next)
                } else {
                    self.build_node(inner, next)
                }
            }
            K::Return => {
                // Local labeled returns (e.g. `return@forEach`) don't exit the enclosing function.
                if let Some(lbl) = self.cx.f.tree.child(n, K::LabelQualifier) {
                    let lbl_name = self.cx.f.text_str(lbl).trim_start_matches('@').trim_matches('`');
                    let fn_name = self.cx.f.tree.ancestor(n, &[K::Fun])
                        .and_then(|fun| self.cx.f.name_node(fun))
                        .map(|x| self.cx.f.text_str(x).trim_matches('`'));
                    if fn_name != Some(lbl_name) {
                        if let Some(expr) = self.cx.f.tree.children(n).find(|&c| is_expression(self.cx.f.tree.k(c))) {
                            return self.build_node(expr, next);
                        }
                        return next;
                    }
                }
                let exit = self.wrap_finally(0, self.cfg.normal_exit, false);
                let ret_node = self.cfg.add_node(Some(n), None);
                self.cfg.add_edge(ret_node, exit, false);
                if let Some(expr) = self.cx.f.tree.children(n).find(|&c| is_expression(self.cx.f.tree.k(c))) {
                    self.build_node(expr, ret_node)
                } else {
                    ret_node
                }
            }
            K::Throw => {
                let exc_target = self.current_exc_target();
                let throw_node = self.cfg.add_node(Some(n), None);
                // If inside a try with specific catch clauses, allow entering them too.
                if let Some(t) = self.trys.last().cloned() {
                    for &(_, catch_entry) in &t.catch_entries {
                        self.cfg.add_edge(throw_node, catch_entry, true);
                    }
                    if !t.catches_exception {
                        self.cfg.add_edge(throw_node, exc_target, true);
                    }
                } else {
                    self.cfg.add_edge(throw_node, exc_target, true);
                }
                if let Some(expr) = self.cx.f.tree.children(n).find(|&c| is_expression(self.cx.f.tree.k(c))) {
                    self.build_node(expr, throw_node)
                } else {
                    throw_node
                }
            }
            K::Break | K::Continue => {
                let is_break = k == K::Break;
                let label = self.cx.f.tree.child(n, K::LabelQualifier).map(|l| {
                    self.cx.f.text_str(l).trim_start_matches('@').trim_matches('`').to_string()
                });
                let found = match &label {
                    Some(lbl) => self.loops.iter().rev().find(|l| l.label.as_deref() == Some(lbl.as_str())).cloned(),
                    None => self.loops.last().cloned(),
                };
                if let Some(lctx) = found {
                    let raw_target = if is_break { lctx.break_target } else { lctx.continue_target };
                    let target = self.wrap_finally(lctx.finally_depth, raw_target, false);
                    let jump = self.cfg.add_node(Some(n), None);
                    self.cfg.add_edge(jump, target, false);
                    jump
                } else {
                    next
                }
            }
            K::If => {
                let cond = self.cx.f.tree.child(n, K::Condition);
                let then_b = self.cx.f.tree.child(n, K::Then);
                let else_b = self.cx.f.tree.child(n, K::Else);
                let trace_enabled = cond.is_some_and(|c| is_trace_enabled_cond(self.cx, c));
                let then_entry = then_b.map_or(next, |t| self.build_node(t, next));
                let branch = self.cfg.add_node(Some(n), None);
                self.cfg.add_edge(branch, then_entry, false);
                if !trace_enabled {
                    let else_entry = else_b.map_or(next, |e| self.build_node(e, next));
                    self.cfg.add_edge(branch, else_entry, false);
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
                let dispatch = self.cfg.add_node(Some(n), None);
                for entry in entries {
                    let ekids: Vec<u32> = self.cx.f.tree.children(entry).collect();
                    let is_else = !ekids.iter().any(|&c| matches!(self.cx.f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern));
                    if is_else {
                        has_else = true;
                    }
                    let body = ekids.last().copied().filter(|&c| !matches!(self.cx.f.tree.k(c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard));
                    let mut entry_start = body.map_or(next, |b| self.build_node(b, next));
                    for &cond_c in ekids.iter().rev() {
                        if matches!(self.cx.f.tree.k(cond_c), K::WhenConditionExpr | K::WhenConditionInRange | K::WhenConditionIsPattern | K::WhenGuard) {
                            entry_start = self.build_node(cond_c, entry_start);
                        }
                    }
                    self.cfg.add_edge(dispatch, entry_start, false);
                }
                if !has_else {
                    self.cfg.add_edge(dispatch, next, false);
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

                // Normal exit from try (and catches) runs `finally` then `next`.
                let after_try_normal = if let Some(fin) = finally_block {
                    self.build_node(fin, next)
                } else {
                    next
                };

                // Exception exit from try runs `finally` (if any) then outer exc target.
                let outer_exc = self.current_exc_target();
                let after_try_exc = if let Some(fin) = finally_block {
                    let saved_trys = self.trys.clone();
                    let fin_exc_entry = self.build_node(fin, outer_exc);
                    self.trys = saved_trys;
                    fin_exc_entry
                } else {
                    outer_exc
                };

                // Build catch clauses: normal completion goes to `after_try_normal`, exceptions go to `after_try_exc`.
                let mut catch_entries = Vec::new();
                let mut catches_exception = false;
                let mut broad_catch_entry = None;
                // Push a frame for catch clauses so exceptions/returns inside catch still run `finally`!
                self.trys.push(TryCtx {
                    exc_target: after_try_exc,
                    catch_entries: Vec::new(),
                    catches_exception: false,
                    finally_block,
                });
                for c in catches {
                    let fq = self.catch_type_fq(c);
                    let broad = self.is_broad_catch(fq.as_deref());
                    let entry = if let Some(blk) = self.cx.f.tree.child(c, K::Block) {
                        self.build_node(blk, after_try_normal)
                    } else {
                        after_try_normal
                    };
                    if broad && broad_catch_entry.is_none() {
                        catches_exception = true;
                        broad_catch_entry = Some(entry);
                    }
                    catch_entries.push((fq, entry));
                }
                self.trys.pop();

                // Exception dispatch node for inside `try_block`:
                let exc_dispatch = self.cfg.add_node(None, None);
                if let Some(broad_entry) = broad_catch_entry {
                    self.cfg.add_edge(exc_dispatch, broad_entry, true);
                } else {
                    for &(_, entry) in &catch_entries {
                        self.cfg.add_edge(exc_dispatch, entry, true);
                    }
                    self.cfg.add_edge(exc_dispatch, after_try_exc, true);
                }

                self.trys.push(TryCtx {
                    exc_target: exc_dispatch,
                    catch_entries,
                    catches_exception,
                    finally_block,
                });
                let try_entry = try_block.map_or(after_try_normal, |b| self.build_node(b, after_try_normal));
                self.trys.pop();
                try_entry
            }
            K::Binary => {
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                if kids.len() == 3 {
                    let op = self.cx.f.op_kind(n);
                    let (lhs, rhs) = (kids[0], kids[2]);
                    if matches!(op, T::AndAnd | T::OrOr | T::Elvis) {
                        // Short-circuit: lhs can go directly to `next` OR evaluate `rhs -> next`.
                        let rhs_entry = self.build_node(rhs, next);
                        let branch = self.cfg.add_node(Some(n), None);
                        self.cfg.add_edge(branch, rhs_entry, false);
                        self.cfg.add_edge(branch, next, false);
                        return self.build_node(lhs, branch);
                    }
                    let rhs_entry = self.build_node(rhs, next);
                    return self.build_node(lhs, rhs_entry);
                }
                self.build_children_seq(n, next)
            }
            K::SafeQualified => {
                // `recv?.sel`: if `recv` is null, `sel` is skipped.
                let kids: Vec<u32> = self.cx.f.tree.children(n).collect();
                if kids.len() == 2 {
                    let sel_entry = self.build_node(kids[1], next);
                    let branch = self.cfg.add_node(Some(n), None);
                    self.cfg.add_edge(branch, sel_entry, false);
                    self.cfg.add_edge(branch, next, false);
                    return self.build_node(kids[0], branch);
                }
                self.build_children_seq(n, next)
            }
            K::Call => {
                let kind = if let Some(fam) = classify_begin_call(self.cx, n) {
                    CallKind::Begin(fam)
                } else if let Some(fam) = classify_end_call(self.cx, n) {
                    CallKind::End(fam)
                } else if call_is_suspend(self.cx, n) {
                    CallKind::Suspend
                } else {
                    CallKind::Normal
                };
                let call_node = self.cfg.add_node(Some(n), Some(kind));
                self.cfg.add_edge(call_node, next, false);
                if call_can_throw(self.cx, n) {
                    let exc = self.current_exc_target();
                    self.cfg.add_edge(call_node, exc, true);
                }
                // Check if this is a scoping function (`let`/`run`/`with`/`apply`/`also`) or `synchronized`
                // whose trailing/last lambda runs inline synchronously!
                let is_inline_lambda_call = self.cx.f.tree.first_child(n)
                    .filter(|&c| self.cx.f.tree.k(c) == K::NameRef)
                    .is_some_and(|c| matches!(self.cx.f.text_str(c).trim_matches('`'), "let" | "run" | "with" | "apply" | "also" | "synchronized"));

                // Evaluate value arguments before the call.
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
            // Do not descend into nested declarations / non-inlined lambdas / anonymous objects.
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
        let header_placeholder = self.cfg.add_node(Some(n), None);
        self.loops.push(LoopCtx {
            label,
            break_target: next,
            continue_target: header_placeholder,
            finally_depth: self.trys.len(),
        });
        let body = self.cx.f.tree.child(n, K::Body);
        let cond = if k == K::For { self.cx.f.tree.child(n, K::LoopRange) } else { self.cx.f.tree.child(n, K::Condition) };
        let entry = match k {
            K::DoWhile => {
                let cond_entry = cond.map_or(header_placeholder, |c| self.build_node(c, header_placeholder));
                let body_entry = body.map_or(cond_entry, |b| self.build_node(b, cond_entry));
                self.cfg.add_edge(header_placeholder, body_entry, false);
                self.cfg.add_edge(header_placeholder, next, false);
                body_entry
            }
            _ => {
                let body_entry = body.map_or(header_placeholder, |b| self.build_node(b, header_placeholder));
                let branch = self.cfg.add_node(None, None);
                self.cfg.add_edge(branch, body_entry, false);
                self.cfg.add_edge(branch, next, false);
                let cond_entry = cond.map_or(branch, |c| self.build_node(c, branch));
                self.cfg.add_edge(header_placeholder, cond_entry, false);
                header_placeholder
            }
        };
        self.loops.pop();
        entry
    }
}

fn dfs(cfg: &Cfg, visited: &mut [bool], node: usize, family: TraceFamily, mut depth: i32, is_exc: bool) -> SearchResult {
    if visited[node] {
        return SearchResult::FoundNothing;
    }
    visited[node] = true;

    let n = &cfg.nodes[node];
    if depth > 0 && n.is_exit {
        return if is_exc { SearchResult::FoundException } else { SearchResult::FoundReturn };
    }

    if let Some(ck) = n.call_kind {
        match ck {
            CallKind::End(fam) if fam == family => {
                depth -= 1;
                if depth <= 0 {
                    return SearchResult::FoundNothing;
                }
            }
            CallKind::Begin(fam) => {
                if fam == family {
                    depth += 1;
                }
            }
            CallKind::Suspend => {
                return SearchResult::FoundSuspend;
            }
            _ => {}
        }
    }

    for &(target, edge_exc) in &n.edges {
        let res = dfs(cfg, visited, target, family, depth, is_exc || edge_exc);
        if res != SearchResult::FoundNothing {
            return res;
        }
    }
    SearchResult::FoundNothing
}

/// Find the enclosing function/constructor/init block, returning `None` if `call` is inside a
/// non-inlined lambda, local function, or nested class where CFG reachability is uncertain.
fn enclosing_method(f: &KtFile, call: u32) -> Option<u32> {
    let tree = f.tree;
    let mut cur = tree.parent_of(call);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Lambda | K::FunctionLiteral => {
                // Allow lambdas passed directly to inline scoping functions (`let`/`run`/`with`/`apply`/`also`/`synchronized`).
                let arg_parent = tree.parent_of(p);
                let call_parent = arg_parent.and_then(|ap| match tree.k(ap) {
                    K::LambdaArgument => tree.parent_of(ap),
                    K::ValueArgument => tree.parent_of(ap).and_then(|al| tree.parent_of(al)),
                    _ => None,
                });
                let inline_ok = call_parent
                    .filter(|&c| tree.k(c) == K::Call)
                    .and_then(|c| tree.first_child(c).filter(|&x| tree.k(x) == K::NameRef))
                    .is_some_and(|x| matches!(f.text_str(x).trim_matches('`'), "let" | "run" | "with" | "apply" | "also" | "synchronized"));
                if !inline_ok {
                    return None;
                }
            }
            K::Fun => {
                // Stay silent on local functions nested inside another function (UAST treats them as lambdas).
                let is_local = tree.parent_of(p).is_some_and(|gp| !matches!(tree.k(gp), K::File | K::ClassBody));
                if is_local {
                    return None;
                }
                return Some(p);
            }
            K::SecondaryConstructor | K::ClassInitializer => return Some(p),
            K::Class | K::ObjectDeclaration | K::ObjectLiteral | K::File => return None,
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else { return };
        let written = f.text_str(callee_node).trim_matches('`');
        if !matches!(written, "beginSection" | "traceBegin") {
            return;
        }
        let Some(family) = classify_begin_call(cx, call) else { return };
        let Some(method) = enclosing_method(f, call) else { return };
        let body = tree
            .child(method, K::Block)
            .or_else(|| tree.children(method).find(|&c| is_expression(tree.k(c))));
        let Some(body) = body else { return };

        let mut builder = Builder::new(cx);
        let normal_exit = builder.cfg.normal_exit;
        builder.build_node(body, normal_exit);
        let cfg = builder.cfg;

        let Some(start) = cfg.node_for_ast(call) else { return };
        let mut visited = vec![false; cfg.nodes.len()];
        let res = dfs(&cfg, &mut visited, start, family, 0, false);

        let begin = family.begin_name();
        let end = family.end_name();
        let msg = match res {
            SearchResult::FoundNothing => return,
            SearchResult::FoundSuspend => format!(
                "The `{begin}()` call is not always closed with a matching `{end}()` because the code in between may suspend"
            ),
            SearchResult::FoundReturn => format!(
                "The `{begin}()` call is not always closed with a matching `{end}()` because the code in between may return early"
            ),
            SearchResult::FoundException => format!(
                "The `{begin}()` call is not always closed with a matching `{end}()` because the code in between may throw an exception"
            ),
        };
        out.report(&UNCLOSED_TRACE, call, f.span(callee_node).0, msg);
    }
}
