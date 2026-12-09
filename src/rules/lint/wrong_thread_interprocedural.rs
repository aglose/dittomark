//! lint's `WrongThreadInterproceduralDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/WrongThreadInterproceduralDetector.kt`
//! and lint-api `com/android/tools/lint/detector/api/interprocedural/CallGraph.kt`.
//! Issues:
//! - WrongThreadInterprocedural: Wrong Thread (Interprocedural) (opt-in, kotlin-semantic)
//!
//! Builds a bounded contextual intra-project call graph across project Kotlin files (tracking
//! direct calls, instantiated receiver types, functional/lambda parameters, and overrides),
//! identifies `@UiThread` and `@WorkerThread` nodes, and searches for shortest vertex-disjoint
//! violating call paths in both directions (`UiThread -> WorkerThread` and
//! `WorkerThread -> UiThread`).
//!
//! A node's thread is lint's `AnnotationUtil.isAnnotated(…, CHECK_HIERARCHY | CHECK_EXTERNAL)`:
//! the annotation by its resolved name (not a same-named class of another package, not a
//! meta-annotation) on the method or a method it overrides, or on its class or one of that
//! class's supertypes (not an outer class); on a lambda, its own. An annotation that does not
//! resolve, and could be one, makes the node a possible source and sink.
//!
//! lint's search takes its sources and each node's edges in the order of hash maps, which
//! differs from run to run: where two paths of the same length compete for a node, or a node
//! is reached from two others at the same depth, which one it reports is not knowable, and
//! such paths are left to lint (as is every path that could meet one).

use super::types::Typed;
use crate::classpath::Ann;
use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind, NONE};
use crate::sem::{ty, SigKind};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

pub static WRONG_THREAD_INTERPROCEDURAL: RuleMeta = RuleMeta {
    id: "WrongThreadInterprocedural",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&WRONG_THREAD_INTERPROCEDURAL];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const UI_ANN_NEW: &str = "androidx.annotation.UiThread";
const UI_ANN_OLD: &str = "android.support.annotation.UiThread";
const WORKER_ANN_NEW: &str = "androidx.annotation.WorkerThread";
const WORKER_ANN_OLD: &str = "android.support.annotation.WorkerThread";

const BIT_UI: u64 = 1 << 0;
const BIT_WORKER: u64 = 1 << 1;
/// Possibly `@UiThread` / `@WorkerThread`: an annotation that does not resolve could be one.
const BIT_UI_MAYBE: u64 = 1 << 2;
const BIT_WORKER_MAYBE: u64 = 1 << 3;
const BITS: u64 = BIT_UI | BIT_WORKER | BIT_UI_MAYBE | BIT_WORKER_MAYBE;
const MAYBE: u64 = BIT_UI_MAYBE | BIT_WORKER_MAYBE;

/// `CALL_EDGE`'s `n`: an unqualified call.
const EDGE_UNQUALIFIED: u64 = 1;
/// `CALL_EDGE`'s `n`: one of several declarations the resolver does not choose between.
const EDGE_UNCERTAIN: u64 = 2;

/// Matches `CallGraphKt.GRAPH_EXPANSION_LIMIT` to keep contextual graph exploration bounded.
const GRAPH_EXPANSION_LIMIT: usize = 5000;

/// Callable node (method or lambda) in the intra-project call graph:
/// - `a`: canonical node key (`M:<file>:<decl>` or `L:<file>:<node>`)
/// - `b`: short display name (`Owner#method` or `Owner#method#lambda`)
/// - `c`: owner FQ (for methods) or empty (for lambdas)
/// - `n`: thread annotation bits (`BIT_UI | BIT_WORKER`, and the `_MAYBE` ones)
const NODE_DEF: u16 = 1;

/// Method parameter carrying `@UiThread` / `@WorkerThread`:
/// - `a`: method node key (`M:<file>:<decl>`)
/// - `n`: `(param_index << 4) | thread_bits`
const PARAM_ANN: u16 = 2;

/// Call edge from caller node to project callee node, anchored at the call site:
/// - `a`: caller node key
/// - `b`: callee node key (`M:<file>:<decl>`)
/// - `c`: `<recv_cls_fq>|<param_idx>=<lambda_key>;...`
/// - `n`: `EDGE_UNQUALIFIED | EDGE_UNCERTAIN`
const CALL_EDGE: u16 = 3;

/// Call invoking a functional parameter of the enclosing method, anchored at the call site:
/// - `a`: caller node key
/// - `n`: parameter index
const PARAM_CALL: u16 = 4;

/// Override relation between project methods (for dynamic dispatch):
/// - `a`: base method node key
/// - `b`: overriding method node key
/// - `c`: overriding class FQ
const OVERRIDE_EDGE: u16 = 5;

#[derive(Default)]
pub struct Check {
    classpath: Vec<PathBuf>,
}

fn file_facade_name(f: &KtFile) -> String {
    let tree = f.tree;
    if let Some(file_node) = tree.children(0).next().or(Some(0)) {
        let root = if tree.k(0) == K::File { 0 } else { file_node };
        if let Some(fal) = tree.child(root, K::FileAnnotationList) {
            for a in tree.children(fal).filter(|&c| tree.k(c) == K::AnnotationEntry) {
                if let Some(tr) = tree.child(a, K::TypeReference) {
                    if matches!(f.text(tr), b"JvmName" | b"kotlin.jvm.JvmName") {
                        if let Some(lit) = tree.descendants(a).find(|&d| tree.k(d) == K::LiteralStringEntry) {
                            return f.text_str(lit).to_string();
                        }
                    }
                }
            }
        }
    }
    let file = f.path.rsplit('/').next().unwrap_or(f.path);
    let stem = file.strip_suffix(".kt").unwrap_or(file);
    let mut chars = stem.chars();
    let mut out = String::with_capacity(stem.len() + 2);
    if let Some(c) = chars.next() {
        for uc in c.to_uppercase() {
            out.push(uc);
        }
    }
    out.push_str(chars.as_str());
    out.push_str("Kt");
    out
}

/// The thread bits of an annotation's resolved name.
fn bit_of(fq: &str) -> u64 {
    match fq {
        UI_ANN_NEW | UI_ANN_OLD => BIT_UI,
        WORKER_ANN_NEW | WORKER_ANN_OLD => BIT_WORKER,
        _ => 0,
    }
}

fn bits_of(anns: Option<&[Arc<Ann>]>) -> u64 {
    match anns {
        Some(list) => list.iter().fold(0, |b, a| b | bit_of(&a.fq)),
        None => MAYBE,
    }
}

/// The thread bits of the annotations written on a node of this file, each resolved where it
/// is written. One that does not resolve and could name a thread annotation (its name ends in
/// `Thread`, or it is an import alias) makes both possible.
fn written_thread_bits(cx: &mut Typed, node: u32) -> u64 {
    let f = cx.f;
    let entries: Vec<u32> = f.annotations(node).collect();
    let mut bits = 0;
    for entry in entries {
        match cx.annotation_fq(entry) {
            Some(fq) => bits |= bit_of(&fq),
            None => {
                let Some(tr) = f.tree.child(entry, K::TypeReference) else {
                    bits |= MAYBE;
                    continue;
                };
                let name = f.text_str(tr).split('<').next().unwrap_or("").trim();
                let first = name.split('.').next().unwrap_or(name);
                let last = name.rsplit('.').next().unwrap_or(name);
                if last.ends_with("Thread") || cx.sem.fs.imports.iter().any(|i| i.aliased && &*i.name == first) {
                    bits |= MAYBE;
                }
            }
        }
    }
    bits
}

/// lint's `isAnnotatedWith` for a function of this file: its own annotations, those of the
/// methods it overrides, and those of its class and the class's supertypes.
fn decl_thread_bits(cx: &mut Typed, decl_idx: u32) -> u64 {
    let fs = cx.sem.fs;
    let d = &fs.decls[decl_idx as usize];
    let (node, parent, flags) = (d.node, d.parent, d.flags);
    let mut bits = written_thread_bits(cx, node);
    if parent == NONE {
        return bits;
    }
    if flags & flag::OVERRIDE != 0 {
        match cx.sem.w.file_index(fs.file) {
            Some(fi) => {
                let sig = cx.sem.proj_sig((fi, decl_idx));
                bits |= bits_of(cx.super_method_anns(&sig).as_deref());
            }
            None => bits |= MAYBE,
        }
    }
    let pd = &fs.decls[parent as usize];
    let (class_node, class_fq) = (pd.node, pd.fq.clone());
    bits |= written_thread_bits(cx, class_node);
    if class_fq.is_empty() {
        bits |= MAYBE;
    } else {
        bits |= bits_of(cx.supertype_anns(&class_fq).as_deref());
    }
    bits
}

fn method_key(engine_file: u32, decl_idx: u32) -> String {
    format!("M:{engine_file}:{decl_idx}")
}

fn lambda_key(engine_file: u32, lambda_node: u32) -> String {
    format!("L:{engine_file}:{lambda_node}")
}

fn owner_short_name(f: &KtFile, fs: &crate::sem::stub::FileStub, parent_decl: u32) -> String {
    if parent_decl == NONE {
        return file_facade_name(f);
    }
    let pd = &fs.decls[parent_decl as usize];
    if pd.kind == DeclKind::Companion && (pd.name.is_empty() || &*pd.name == "Companion") {
        if pd.parent != NONE {
            let gp = &fs.decls[pd.parent as usize];
            if !gp.name.is_empty() {
                return gp.name.to_string();
            }
        }
        return "anon".to_string();
    }
    if pd.name.is_empty() {
        "anon".to_string()
    } else {
        pd.name.to_string()
    }
}

/// Find the enclosing `K::Lambda` or `K::Fun` inside which `node` is directly executed.
fn enclosing_callable<'a>(
    f: &KtFile,
    node: u32,
    fun_keys: &'a HashMap<u32, (String, Vec<Box<[u8]>>)>,
    engine_file: u32,
) -> Option<(String, Option<&'a [Box<[u8]>]>)> {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Lambda => {
                return Some((lambda_key(engine_file, p), None));
            }
            K::Fun => {
                if let Some((k, params)) = fun_keys.get(&p) {
                    return Some((k.clone(), Some(params.as_slice())));
                }
                return None;
            }
            K::Class | K::ObjectDeclaration | K::File => return None,
            _ => {}
        }
        cur = tree.parent_of(p);
    }
    None
}

fn instantiated_receiver_fq(cx: &mut Typed, call: u32) -> Option<String> {
    let f = cx.f;
    let tree = f.tree;
    let parent = tree.parent_of(call)?;
    if !matches!(tree.k(parent), K::DotQualified | K::SafeQualified) || tree.last_child(parent) != Some(call) {
        return None;
    }
    let recv = deparenthesize(f, tree.first_child(parent)?);
    if tree.k(recv) == K::Call {
        // Explicit constructor call `Foo().bar()`
        let ctor_owner = cx.for_all_callees(recv, |_, c| {
            if c.sig.kind == SigKind::Ctor {
                Some(Some(c.sig.owner.to_string()))
            } else {
                Some(None)
            }
        });
        if let Some(Some(fq)) = ctor_owner {
            return Some(fq);
        }
    }
    None
}

fn collect_lambda_args(f: &KtFile, call: u32, engine_file: u32, param_count: usize) -> Vec<(u32, String)> {
    let tree = f.tree;
    let mut out = Vec::new();
    let mut idx = 0u32;
    for arg in value_args(f, call) {
        if let Some(expr) = arg_expression(f, arg) {
            let inner = deparenthesize(f, expr);
            if tree.k(inner) == K::Lambda {
                out.push((idx, lambda_key(engine_file, inner)));
            }
        }
        idx += 1;
    }
    if let Some(la) = tree.children(call).find(|&c| tree.k(c) == K::LambdaArgument) {
        if let Some(lam) = tree.children(la).find(|&c| tree.k(c) == K::Lambda) {
            let p_idx = if param_count > 0 {
                (param_count as u32).saturating_sub(1).max(idx)
            } else {
                idx
            };
            out.push((p_idx, lambda_key(engine_file, lam)));
        }
    }
    out
}

fn encode_call_meta(recv_fq: Option<&str>, lambda_args: &[(u32, String)]) -> String {
    let mut s = String::new();
    if let Some(r) = recv_fq {
        s.push_str(r);
    }
    s.push('|');
    for (i, (pidx, lkey)) in lambda_args.iter().enumerate() {
        if i > 0 {
            s.push(';');
        }
        s.push_str(&pidx.to_string());
        s.push('=');
        s.push_str(lkey);
    }
    s
}

fn decode_call_meta(s: &str) -> (Option<&str>, Vec<(u32, &str)>) {
    let (recv_part, args_part) = s.split_once('|').unwrap_or((s, ""));
    let recv = if recv_part.is_empty() { None } else { Some(recv_part) };
    let mut args = Vec::new();
    for item in args_part.split(';').filter(|x| !x.is_empty()) {
        if let Some((p, lk)) = item.split_once('=') {
            if let Ok(pidx) = p.parse::<u32>() {
                args.push((pidx, lk));
            }
        }
    }
    (recv, args)
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct ParamCtx {
    implicit_this: Option<String>,
    param_lambdas: Vec<(u32, String)>,
}

impl ParamCtx {
    fn empty() -> Self {
        ParamCtx { implicit_this: None, param_lambdas: Vec::new() }
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct CtxNode {
    node: String,
    ctx: ParamCtx,
}

/// Unique identity of a `ContextualEdge`: `(target_node, cause_id)` where `cause_id` is
/// `None` for root source edges (`ContextualEdge(src, src.element)`) and `Some((file, off))`
/// for call edges (`ContextualEdge(callee, call_expr)`).
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct CtxEdgeKey {
    node: CtxNode,
    cause: Option<(u32, u32)>,
}

#[derive(Clone, Copy)]
struct EdgeCause<'a> {
    fact: &'a Fact,
    /// Whether lint's graph certainly has this edge.
    certain: bool,
}

struct NodeInfo {
    short_name: String,
    thread_bits: u64,
    param_anns: Vec<(u32, u64)>,
}

struct RawCall<'a> {
    callee: String,
    recv_fq: Option<String>,
    is_unqualified: bool,
    certain: bool,
    lambda_args: Vec<(u32, String)>,
    fact: &'a Fact,
}

struct RawParamCall<'a> {
    param_idx: u32,
    fact: &'a Fact,
}

/// Whether a node ends a search: lint's sink, or possibly one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SinkKind {
    No,
    Yes,
    /// Possibly a sink: a path to it is not certain, and the search goes on through it (lint's
    /// does if it is not one).
    Maybe,
}

/// A path lint's search can find, as (contextual edge, the edge's cause) from a source.
type Path<'a> = Vec<(CtxNode, Option<EdgeCause<'a>>)>;

/// lint's `searchForPaths`: a breadth-first search from all sources at once that stops at
/// sinks and keeps a path only if it shares no contextual edge with one kept before. The paths
/// returned are those lint keeps whatever order its hash maps give it.
fn search_for_paths<'a>(
    sources: &[(CtxNode, bool)],
    sink: &dyn Fn(&CtxNode) -> SinkKind,
    edges: &HashMap<CtxNode, Vec<(CtxNode, EdgeCause<'a>)>>,
) -> Vec<Path<'a>> {
    // Every key's depth, and its predecessors at the depth before (more than one: lint takes
    // whichever its order gives it).
    let mut depth: HashMap<CtxEdgeKey, u32> = HashMap::new();
    let mut preds: HashMap<CtxEdgeKey, Vec<(CtxEdgeKey, EdgeCause<'a>)>> = HashMap::new();
    // Keys a path through which is not certain: an uncertain source or edge, or an edge out of a
    // node that is possibly a sink.
    let mut shaky: HashSet<CtxEdgeKey> = HashSet::new();
    let mut frontier: Vec<CtxEdgeKey> = Vec::new();
    for (src, certain) in sources {
        let key = CtxEdgeKey { node: src.clone(), cause: None };
        if !*certain {
            shaky.insert(key.clone());
        }
        if !depth.contains_key(&key) {
            depth.insert(key.clone(), 0);
            frontier.push(key);
        }
    }

    let mut used: HashSet<CtxEdgeKey> = HashSet::new();
    let mut maybe_used: HashSet<CtxEdgeKey> = HashSet::new();
    let mut results: Vec<Path<'a>> = Vec::new();
    let mut d = 0u32;
    while !frontier.is_empty() {
        let mut next: Vec<CtxEdgeKey> = Vec::new();
        let mut candidates: Vec<(CtxEdgeKey, bool)> = Vec::new();
        for key in &frontier {
            let kind = sink(&key.node);
            if kind != SinkKind::No {
                candidates.push((key.clone(), kind == SinkKind::Yes));
                if kind == SinkKind::Yes {
                    continue;
                }
            }
            let from_shaky = kind == SinkKind::Maybe;
            if let Some(nbrs) = edges.get(&key.node) {
                for (nbr, cause) in nbrs {
                    let nk = CtxEdgeKey { node: nbr.clone(), cause: Some((cause.fact.file, cause.fact.off)) };
                    match depth.get(&nk) {
                        None => {
                            depth.insert(nk.clone(), d + 1);
                            preds.insert(nk.clone(), vec![(key.clone(), *cause)]);
                            next.push(nk.clone());
                        }
                        Some(&nd) if nd == d + 1 => {
                            let p = preds.get_mut(&nk).unwrap();
                            if !p.iter().any(|(pk, _)| pk == key) {
                                p.push((key.clone(), *cause));
                            }
                        }
                        Some(_) => continue,
                    }
                    if from_shaky || !cause.certain {
                        shaky.insert(nk);
                    }
                }
            }
        }

        // The candidates of this depth, in an order lint does not fix: each with every key it
        // can have come through, and its one path if there is only one.
        struct Cand<'a> {
            closure: HashSet<CtxEdgeKey>,
            path: Option<Vec<(CtxEdgeKey, Option<EdgeCause<'a>>)>>,
            certain: bool,
        }
        let mut cands: Vec<Cand<'a>> = Vec::new();
        for (key, sink_certain) in candidates {
            let mut closure: HashSet<CtxEdgeKey> = HashSet::new();
            let mut stack = vec![key.clone()];
            let mut unique = true;
            let mut certain = sink_certain;
            while let Some(k) = stack.pop() {
                if !closure.insert(k.clone()) {
                    continue;
                }
                if shaky.contains(&k) {
                    certain = false;
                }
                if let Some(ps) = preds.get(&k) {
                    unique &= ps.len() == 1;
                    stack.extend(ps.iter().map(|(pk, _)| pk.clone()));
                }
            }
            let path = unique.then(|| {
                let mut rev = vec![(key.clone(), None)];
                let mut k = key.clone();
                while let Some([(pk, pc)]) = preds.get(&k).map(Vec::as_slice) {
                    rev.last_mut().unwrap().1 = Some(*pc);
                    rev.push((pk.clone(), None));
                    k = pk.clone();
                }
                rev.reverse();
                rev
            });
            cands.push(Cand { closure, path, certain: certain && unique });
        }
        // A path that meets one lint certainly kept before is certainly not kept.
        let live: Vec<bool> = cands
            .iter()
            .map(|c| match &c.path {
                Some(p) => !p.iter().any(|(k, _)| used.contains(k)),
                None => true,
            })
            .collect();
        let mut kept: Vec<usize> = Vec::new();
        for (i, c) in cands.iter().enumerate() {
            if !live[i] {
                continue;
            }
            let contested = cands.iter().enumerate().any(|(j, o)| j != i && live[j] && !o.closure.is_disjoint(&c.closure));
            if c.certain && !contested && c.closure.is_disjoint(&maybe_used) {
                kept.push(i);
            }
        }
        for (i, c) in cands.iter().enumerate() {
            if !live[i] {
                continue;
            }
            if kept.contains(&i) {
                let path = c.path.as_ref().unwrap();
                used.extend(path.iter().map(|(k, _)| k.clone()));
                results.push(path.iter().map(|(k, cause)| (k.node.clone(), *cause)).collect());
            } else {
                maybe_used.extend(c.closure.iter().cloned());
            }
        }
        frontier = next;
        d += 1;
    }
    results
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.classpath = cfg.classpath.to_vec();
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Typed, out: &mut Sink) {
        if self.classpath.is_empty() || !out.is_enabled(&WRONG_THREAD_INTERPROCEDURAL) || cx.is_test_source() {
            return;
        }
        let fs = cx.sem.fs;
        let engine_file = fs.file;
        let f = cx.f;
        let tree = f.tree;

        // 1. Register every function declaration in this file.
        let mut fun_keys: HashMap<u32, (String, Vec<Box<[u8]>>)> = HashMap::new();
        let mut fun_short: HashMap<u32, (String, String)> = HashMap::new();

        for (idx, d) in fs.decls.iter().enumerate() {
            if d.kind != DeclKind::Fun {
                continue;
            }
            let key = method_key(engine_file, idx as u32);
            let owner_short = owner_short_name(f, fs, d.parent);
            let short_name = format!("{owner_short}#{}", d.name);
            let owner_fq = if d.parent != NONE {
                fs.decls[d.parent as usize].fq.as_ref()
            } else {
                ""
            };
            let bits = decl_thread_bits(cx, idx as u32);
            out.fact(NODE_DEF, d.node, f.span(d.node).0, key.as_bytes(), short_name.as_bytes(), owner_fq.as_bytes(), bits);

            // Collect parameter names and parameter thread annotations.
            let mut param_names: Vec<Box<[u8]>> = Vec::new();
            if let Some(pl) = tree.child(d.node, K::ValueParameterList) {
                for (pidx, pnode) in tree.children(pl).filter(|&c| tree.k(c) == K::ValueParameter).enumerate() {
                    let pname = f.name(pnode).unwrap_or(b"");
                    param_names.push(pname.into());
                    let pbits = written_thread_bits(cx, pnode);
                    if pbits != 0 {
                        let packed = ((pidx as u64) << 4) | pbits;
                        out.fact(PARAM_ANN, pnode, f.span(pnode).0, key.as_bytes(), b"", b"", packed);
                    }
                }
            }

            // Record overrides of project supertype methods for dynamic dispatch.
            if d.parent != NONE && !owner_fq.is_empty() {
                let lin = cx.sem.lin(owner_fq);
                for t in lin.items.iter().skip(1) {
                    if let Some(sfq) = ty::fq_of(t) {
                        if let Some((sfid, sdid)) = cx.sem.w.classifier(sfq) {
                            let sfile_stub = &cx.sem.w.files[sfid as usize];
                            let scls = &sfile_stub.decls[sdid as usize];
                            for &cid in &scls.children {
                                let cd = &sfile_stub.decls[cid as usize];
                                if cd.kind == DeclKind::Fun && cd.name == d.name && cd.params.len() == d.params.len() {
                                    let base_key = method_key(sfile_stub.file, cid);
                                    out.fact(
                                        OVERRIDE_EDGE,
                                        d.node,
                                        f.span(d.node).0,
                                        base_key.as_bytes(),
                                        key.as_bytes(),
                                        owner_fq.as_bytes(),
                                        0,
                                    );
                                }
                            }
                        }
                    }
                }
            }

            fun_keys.insert(d.node, (key, param_names));
            fun_short.insert(d.node, (owner_short, d.name.to_string()));
        }

        // 2. Register every lambda expression in this file.
        for n in 0..tree.len() as u32 {
            if tree.k(n) != K::Lambda {
                continue;
            }
            let lkey = lambda_key(engine_file, n);
            let mut enc_fun: Option<u32> = None;
            let mut cur = tree.parent_of(n);
            while let Some(p) = cur {
                if tree.k(p) == K::Fun && fun_short.contains_key(&p) {
                    enc_fun = Some(p);
                    break;
                }
                cur = tree.parent_of(p);
            }
            let short_name = match enc_fun.and_then(|ef| fun_short.get(&ef)) {
                Some((owner, mname)) => format!("{owner}#{mname}#lambda"),
                None => format!("{}#anon#lambda", file_facade_name(f)),
            };
            let bits = written_thread_bits(cx, n);
            out.fact(NODE_DEF, n, f.span(n).0, lkey.as_bytes(), short_name.as_bytes(), b"", bits);
        }

        // 3. Collect calls inside methods and lambdas.
        for n in 0..tree.len() as u32 {
            if tree.k(n) != K::Call {
                continue;
            }
            let Some((caller_key, caller_params)) = enclosing_callable(f, n, &fun_keys, engine_file) else {
                continue;
            };
            let Some(callee_name_node) = tree.first_child(n).filter(|&c| tree.k(c) == K::NameRef) else {
                continue;
            };
            let callee_text = f.text(callee_name_node);
            let call_off = f.span(n).0;

            // Check if this is an unqualified invocation of a functional parameter of the enclosing method (`block()` / `r()`).
            let is_qualified = tree
                .parent_of(n)
                .is_some_and(|p| matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(n));
            if !is_qualified {
                if let Some(params) = caller_params {
                    if let Some(pidx) = params.iter().position(|p| p.as_ref() == callee_text) {
                        out.fact(PARAM_CALL, n, call_off, caller_key.as_bytes(), b"", b"", pidx as u64);
                        continue;
                    }
                }
            }

            // Resolve call to project method(s).
            let Ok(callees) = cx.callees(n) else { continue };
            let recv_fq = instantiated_receiver_fq(cx, n);
            // Several: overloads the resolver does not choose between, of which lint's graph has
            // the one the compiler picks.
            let uncertain = if callees.len() > 1 { EDGE_UNCERTAIN } else { 0 };
            for callee in callees {
                if callee.sig.kind != SigKind::Fun {
                    continue;
                }
                let Some((cfid, cdid)) = callee.sig.decl else { continue };
                let c_engine_file = cx.sem.w.files[cfid as usize].file;
                let c_key = method_key(c_engine_file, cdid);
                let lam_args = collect_lambda_args(f, n, engine_file, callee.sig.params.len());
                let meta = encode_call_meta(recv_fq.as_deref(), &lam_args);
                out.fact(
                    CALL_EDGE,
                    n,
                    call_off,
                    caller_key.as_bytes(),
                    c_key.as_bytes(),
                    meta.as_bytes(),
                    if is_qualified { 0 } else { EDGE_UNQUALIFIED } | uncertain,
                );
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if self.classpath.is_empty() || !out.is_enabled(&WRONG_THREAD_INTERPROCEDURAL) {
            return;
        }
        let node_defs = p.own(NODE_DEF);
        if node_defs.is_empty() {
            return;
        }
        let gradle = !p.modules.is_empty();

        // Build per-module (or global in CLI) call graph.
        let mut nodes: HashMap<String, NodeInfo> = HashMap::new();
        let mut node_order: Vec<String> = Vec::new();
        for nd in node_defs {
            if gradle && p.in_test_sources(nd.file) {
                continue;
            }
            let key = p.str(nd.a).to_string();
            let short = p.str(nd.b);
            let entry = nodes.entry(key.clone()).or_insert_with(|| {
                node_order.push(key);
                NodeInfo {
                    short_name: short.to_string(),
                    thread_bits: 0,
                    param_anns: Vec::new(),
                }
            });
            if entry.short_name.is_empty() && !short.is_empty() {
                entry.short_name = short.to_string();
            }
            entry.thread_bits |= nd.n;
        }

        for pa in p.own(PARAM_ANN) {
            if gradle && p.in_test_sources(pa.file) {
                continue;
            }
            let key = p.str(pa.a);
            let pidx = (pa.n >> 4) as u32;
            let bits = pa.n & BITS;
            if let Some(info) = nodes.get_mut(key) {
                info.param_anns.push((pidx, bits));
            }
        }

        // Quick bailout if project has no UiThread or no WorkerThread annotations at all.
        let ui_bits = BIT_UI | BIT_UI_MAYBE;
        let worker_bits = BIT_WORKER | BIT_WORKER_MAYBE;
        let any_ui = nodes
            .values()
            .any(|n| (n.thread_bits & ui_bits != 0) || n.param_anns.iter().any(|&(_, b)| b & ui_bits != 0));
        let any_worker = nodes
            .values()
            .any(|n| (n.thread_bits & worker_bits != 0) || n.param_anns.iter().any(|&(_, b)| b & worker_bits != 0));
        if !any_ui || !any_worker {
            return;
        }

        let mut raw_calls: HashMap<String, Vec<RawCall<'_>>> = HashMap::new();
        for ce in p.own(CALL_EDGE) {
            if gradle && p.in_test_sources(ce.file) {
                continue;
            }
            let caller = p.str(ce.a).to_string();
            let callee = p.str(ce.b).to_string();
            let (recv_fq, lam_args) = decode_call_meta(p.str(ce.c));
            raw_calls.entry(caller).or_default().push(RawCall {
                callee,
                recv_fq: recv_fq.map(str::to_string),
                is_unqualified: ce.n & EDGE_UNQUALIFIED != 0,
                certain: ce.n & EDGE_UNCERTAIN == 0,
                lambda_args: lam_args.into_iter().map(|(i, k)| (i, k.to_string())).collect(),
                fact: ce,
            });
        }

        let mut raw_param_calls: HashMap<String, Vec<RawParamCall<'_>>> = HashMap::new();
        for pc in p.own(PARAM_CALL) {
            if gradle && p.in_test_sources(pc.file) {
                continue;
            }
            raw_param_calls.entry(p.str(pc.a).to_string()).or_default().push(RawParamCall {
                param_idx: pc.n as u32,
                fact: pc,
            });
        }

        let mut overrides: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for ov in p.own(OVERRIDE_EDGE) {
            if gradle && p.in_test_sources(ov.file) {
                continue;
            }
            overrides
                .entry(p.str(ov.a).to_string())
                .or_default()
                .push((p.str(ov.b).to_string(), p.str(ov.c).to_string()));
        }

        // Build bounded contextual call graph starting from every base node with empty context,
        // mirroring `CallGraphKt.buildContextualCallGraph`.
        let mut ctx_edges: HashMap<CtxNode, Vec<(CtxNode, EdgeCause<'_>)>> = HashMap::new();
        let mut ctx_nodes: Vec<CtxNode> = Vec::new();
        let mut ctx_seen: HashSet<CtxNode> = HashSet::new();
        let mut work: VecDeque<CtxNode> = VecDeque::new();

        for key in &node_order {
            let cn = CtxNode { node: key.clone(), ctx: ParamCtx::empty() };
            if ctx_seen.insert(cn.clone()) {
                ctx_nodes.push(cn.clone());
                work.push_back(cn);
            }
        }

        while let Some(cur) = work.pop_front() {
            if ctx_nodes.len() >= GRAPH_EXPANSION_LIMIT {
                break;
            }
            let mut out_edges: Vec<(CtxNode, EdgeCause<'_>)> = Vec::new();

            if let Some(calls) = raw_calls.get(&cur.node) {
                for rc in calls {
                    let eff_recv = rc.recv_fq.clone().or_else(|| {
                        if rc.is_unqualified {
                            cur.ctx.implicit_this.clone()
                        } else {
                            None
                        }
                    });
                    let next_ctx = ParamCtx {
                        implicit_this: eff_recv.clone(),
                        param_lambdas: rc.lambda_args.clone(),
                    };
                    // Dispatch to matching override(s) if concrete receiver matches, else base + overrides.
                    let mut targets: Vec<String> = Vec::new();
                    if let Some(ref rfq) = eff_recv {
                        if let Some(ovs) = overrides.get(&rc.callee) {
                            for (ov_key, ov_cls) in ovs {
                                if ov_cls == rfq {
                                    targets.push(ov_key.clone());
                                }
                            }
                        }
                    }
                    if targets.is_empty() {
                        targets.push(rc.callee.clone());
                        if eff_recv.is_none() {
                            if let Some(ovs) = overrides.get(&rc.callee) {
                                for (ov_key, _) in ovs {
                                    targets.push(ov_key.clone());
                                }
                            }
                        }
                    }
                    for tgt in targets {
                        let next = CtxNode { node: tgt, ctx: next_ctx.clone() };
                        out_edges.push((next.clone(), EdgeCause { fact: rc.fact, certain: rc.certain }));
                        if ctx_nodes.len() < GRAPH_EXPANSION_LIMIT && ctx_seen.insert(next.clone()) {
                            ctx_nodes.push(next.clone());
                            work.push_back(next);
                        }
                    }
                }
            }

            if let Some(pcalls) = raw_param_calls.get(&cur.node) {
                for pc in pcalls {
                    for (pidx, lkey) in &cur.ctx.param_lambdas {
                        if *pidx == pc.param_idx {
                            let next = CtxNode { node: lkey.clone(), ctx: ParamCtx::empty() };
                            out_edges.push((next.clone(), EdgeCause { fact: pc.fact, certain: true }));
                            if ctx_nodes.len() < GRAPH_EXPANSION_LIMIT && ctx_seen.insert(next.clone()) {
                                ctx_nodes.push(next.clone());
                                work.push_back(next);
                            }
                        }
                    }
                }
            }

            ctx_edges.insert(cur, out_edges);
        }

        // Sources and sinks: annotated nodes, and lambdas passed to annotated parameters
        // (`paramSearchNodes`); `(node, certain)`, with the bits each certainly or possibly has.
        let mut marked: Vec<(CtxNode, u64)> = Vec::new();
        for cn in &ctx_nodes {
            if let Some(info) = nodes.get(&cn.node) {
                if info.thread_bits != 0 {
                    marked.push((cn.clone(), info.thread_bits));
                }
            }
        }
        for cn in &ctx_nodes {
            if let Some(info) = nodes.get(&cn.node) {
                for &(pidx, bits) in &info.param_anns {
                    for (arg_idx, lkey) in &cn.ctx.param_lambdas {
                        if *arg_idx == pidx {
                            marked.push((CtxNode { node: lkey.clone(), ctx: ParamCtx::empty() }, bits));
                        }
                    }
                }
            }
        }
        let mut node_bits: HashMap<CtxNode, u64> = HashMap::new();
        for (cn, bits) in &marked {
            *node_bits.entry(cn.clone()).or_default() |= bits;
        }
        let sources_of = |sure: u64, maybe: u64| -> Vec<(CtxNode, bool)> {
            marked
                .iter()
                .filter(|(_, b)| b & (sure | maybe) != 0)
                .map(|(cn, _)| (cn.clone(), node_bits[cn] & sure != 0))
                .collect()
        };
        let sink_of = |sure: u64, maybe: u64| {
            let node_bits = &node_bits;
            move |cn: &CtxNode| match node_bits.get(cn) {
                Some(b) if b & sure != 0 => SinkKind::Yes,
                Some(b) if b & maybe != 0 => SinkKind::Maybe,
                _ => SinkKind::No,
            }
        };
        let ui_to_worker = search_for_paths(&sources_of(BIT_UI, BIT_UI_MAYBE), &sink_of(BIT_WORKER, BIT_WORKER_MAYBE), &ctx_edges);
        let worker_to_ui = search_for_paths(&sources_of(BIT_WORKER, BIT_WORKER_MAYBE), &sink_of(BIT_UI, BIT_UI_MAYBE), &ctx_edges);

        for (paths, from_ann, to_ann) in [
            (ui_to_worker, "UiThread", "WorkerThread"),
            (worker_to_ui, "WorkerThread", "UiThread"),
        ] {
            for path in paths {
                if path.len() <= 1 {
                    continue;
                }
                let Some(cause) = path[1].1 else { continue };
                let path_str = path
                    .iter()
                    .map(|(cn, _)| {
                        nodes
                            .get(&cn.node)
                            .map(|i| i.short_name.as_str())
                            .filter(|s| !s.is_empty())
                            .unwrap_or("[unresolved invoke]")
                    })
                    .collect::<Vec<_>>()
                    .join(" -> ");
                out.report(
                    &WRONG_THREAD_INTERPROCEDURAL,
                    cause.fact,
                    format!("Interprocedural thread annotation violation ({from_ann} to {to_ann}):\n{path_str}"),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WRONG_THREAD_INTERPROCEDURAL;
    use crate::config::Config;
    use crate::engine::Engine;

    #[test]
    fn wrong_thread_interprocedural_is_opt_in_by_default() {
        assert!(!WRONG_THREAD_INTERPROCEDURAL.default_active);
        let dir = std::env::temp_dir().join(format!("greenlight-wti-optin-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src/pkg")).unwrap();
        std::fs::write(dir.join("AndroidManifest.xml"), "<manifest package=\"pkg\"><application/></manifest>\n").unwrap();
        std::fs::write(dir.join("src/pkg/A.kt"), "package pkg\nfun a() {}\n").unwrap();

        let mut default_cfg = Config::new(dir.clone());
        default_cfg.detekt_enabled = false;
        let engine_off = Engine::new(default_cfg);
        assert!(
            !engine_off
                .metas
                .iter()
                .zip(&engine_off.states)
                .any(|(m, s)| m.id == "WrongThreadInterprocedural" && s.active)
        );
        let run_off = engine_off.run();
        assert!(
            run_off
                .findings
                .iter()
                .all(|f| run_off.metas[f.rule as usize].id != "WrongThreadInterprocedural")
        );

        std::fs::write(
            dir.join("greenlight.toml"),
            "[lint]\nenable = [\"WrongThreadInterprocedural\"]\n",
        )
        .unwrap();
        let mut enabled_cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
        enabled_cfg.detekt_enabled = false;
        let engine_on = Engine::new(enabled_cfg);
        assert!(
            engine_on
                .metas
                .iter()
                .zip(&engine_on.states)
                .any(|(m, s)| m.id == "WrongThreadInterprocedural" && s.active)
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
