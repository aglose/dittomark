//! detekt `ForbiddenMethodCall` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ForbiddenMethodCall.kt
//! Default options: {"methods": ["kotlin.io.print", "kotlin.io.println", "java.math.BigDecimal.<init>(kotlin.Double)", "java.math.BigDecimal.<init>(kotlin.String)", "kotlin.system.measureTimeMillis"]}

use super::call_args;
use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::infer::{Cand, Qual, Val};
use crate::sem::stub::flag;
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Sem, Sig, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ForbiddenMethodCall",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const DEFAULT_METHODS: &[(&str, Option<&str>)] = &[
    ("kotlin.io.print", Some("print does not allow you to configure the output stream. Use a logger instead.")),
    ("kotlin.io.println", Some("println does not allow you to configure the output stream. Use a logger instead.")),
    ("java.math.BigDecimal.<init>(kotlin.Double)", Some("using `BigDecimal(Double)` can result in unexpected floating point precision behavior. Use `BigDecimal.valueOf(Double)` or `String.toBigDecimalOrNull()` instead.")),
    ("java.math.BigDecimal.<init>(kotlin.String)", Some("using `BigDecimal(String)` can result in a `NumberFormatException`. Use `String.toBigDecimalOrNull()`")),
    ("kotlin.system.measureTimeMillis", Some("It is marked as obsolete. Use `kotlin.time.measureTime` instead.")),
];

#[derive(Clone, Debug)]
pub(super) struct FnMatcher {
    pub(super) name: String,
    pub(super) params: Option<Vec<String>>,
    pub(super) display: String,
}

fn split_params(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut cur = String::new();
    for c in s.chars() {
        if c == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            if c == '(' {
                depth += 1;
            }
            if c == ')' {
                depth -= 1;
            }
            cur.push(c);
        }
    }
    let last = cur.trim();
    if !last.is_empty() {
        out.push(last.to_string());
    }
    out
}

fn lambda_param(p: &str) -> Option<String> {
    let inner = if let Some(rest) = p.strip_prefix('(') {
        rest.to_string()
    } else {
        let i = p.find(".(").filter(|&i| i > 0)?;
        format!("{}, {}", &p[..i], &p[i + 2..])
    };
    let mut depth = 0i32;
    let mut end = None;
    for (i, c) in inner.char_indices() {
        if c == '(' {
            depth += 1;
        }
        if c == ')' {
            if depth == 0 {
                end = Some(i);
                break;
            }
            depth -= 1;
        }
    }
    let end = end?;
    if !inner[end + 1..].trim().starts_with("->") {
        return None;
    }
    Some(format!("kotlin.Function{}", split_params(&inner[..end]).len()))
}

fn type_name(t: &Ty) -> Option<String> {
    match t {
        Ty::Param { name, .. } => Some(name.to_string()),
        Ty::Class { .. } => ty::fq_of(t).map(str::to_string),
        Ty::Unknown => None,
    }
}

impl FnMatcher {
    pub(super) fn parse(sig: &str) -> FnMatcher {
        let (name, params) = match sig.find('(') {
            Some(i) if sig.ends_with(')') => (&sig[..i], Some(&sig[i + 1..sig.len() - 1])),
            _ => (sig, None),
        };
        let name = name.replace('`', "");
        let params: Option<Vec<String>> = params.map(|p| split_params(p).into_iter().map(|x| lambda_param(&x).unwrap_or(x)).collect());
        let display = match &params {
            None => name.clone(),
            Some(ps) => format!("{name}({})", ps.join(", ")),
        };
        FnMatcher { name, params, display }
    }

    pub(super) fn matches_sig(&self, sig: &Sig) -> Option<bool> {
        if sig.flags & flag::FN_INVOKE != 0 || sig.owner.is_empty() {
            return None;
        }
        let fq = if sig.kind == SigKind::Ctor {
            format!("{}.<init>", sig.owner)
        } else {
            format!("{}.{}", sig.owner, sig.name)
        };
        let fq = fq.trim_start_matches('.');
        if fq != self.name {
            return Some(false);
        }
        let Some(want) = &self.params else { return Some(true) };
        let mut have = Vec::new();
        if let Some(r) = &sig.recv {
            have.push(type_name(r)?);
        }
        for p in &sig.params {
            let t = type_name(&p.ty)?;
            have.push(if p.vararg { format!("vararg {t}") } else { t });
        }
        Some(&have == want)
    }

    pub(super) fn matches_accessor(&self, owner: &str, prop_name: &str, is_setter: bool) -> bool {
        if let Some(want) = &self.params {
            let expected_arity = usize::from(is_setter);
            if want.len() != expected_arity {
                return false;
            }
            if is_setter {
                // Without comparing the exact property type against `want[0]`, stay silent.
                return false;
            }
        }
        let mut chars = prop_name.chars();
        let Some(first) = chars.next() else { return false };
        let prefix = if is_setter { "set" } else { "get" };
        let cap: String = first.to_uppercase().collect();
        let acc = format!("{prefix}{cap}{}", chars.as_str());
        let fq = if owner.is_empty() { acc } else { format!("{owner}.{acc}") };
        fq == self.name
    }
}

#[derive(Clone, Debug)]
pub(super) struct ForbiddenMethod {
    pub(super) matcher: FnMatcher,
    pub(super) reason: Option<String>,
}

/// Checks if `sig` (or any overridden member of `sig` in its supertypes) matches a `ForbiddenMethod`
/// in `methods`. Returns `Some(Some(idx))` on a definite match, `Some(None)` on definite non-match,
/// and `None` when uncertain.
pub(super) fn match_sig_or_overridden(cx: &mut Sem, sig: &Sig, methods: &[ForbiddenMethod]) -> Option<Option<usize>> {
    let mut uncertain = false;
    for (i, m) in methods.iter().enumerate() {
        match m.matcher.matches_sig(sig) {
            Some(true) => return Some(Some(i)),
            Some(false) => {}
            None => uncertain = true,
        }
    }
    if uncertain {
        return None;
    }
    if sig.member && sig.kind != SigKind::Ctor && !sig.owner.is_empty() && sig.flags & flag::STATIC == 0 {
        let lin = cx.lin(&sig.owner);
        let items: Vec<Ty> = lin.items.iter().skip(1).cloned().collect();
        for item in &items {
            let Some(sfq) = ty::fq_of(item) else { continue };
            let (mems, complete) = cx.members(&ty::cls(sfq), &sig.name);
            for mem in mems {
                if mem.sig.kind != sig.kind || mem.sig.flags & (flag::PRIVATE | flag::STATIC) != 0 {
                    continue;
                }
                if mem.sig.recv.is_some() != sig.recv.is_some() || mem.sig.params.len() != sig.params.len() {
                    continue;
                }
                for (i, m) in methods.iter().enumerate() {
                    match m.matcher.matches_sig(&mem.sig) {
                        Some(true) => return Some(Some(i)),
                        Some(false) => {}
                        None => return None,
                    }
                }
            }
            if !complete {
                return None;
            }
        }
        if !lin.complete {
            return None;
        }
    }
    Some(None)
}

pub(super) fn match_cands(cx: &mut Sem, cands: &[Cand], methods: &[ForbiddenMethod]) -> Option<usize> {
    let mut agreed: Option<Option<usize>> = None;
    for c in cands {
        if c.sig.kind == SigKind::Prop {
            return None;
        }
        let hit = match_sig_or_overridden(cx, &c.sig, methods)?;
        match agreed {
            None => agreed = Some(hit),
            Some(prev) if prev == hit => {}
            Some(_) => return None,
        }
    }
    agreed.flatten()
}

#[derive(Default)]
pub struct Rule {
    methods: Vec<ForbiddenMethod>,
}

impl Rule {
    fn report_at(&self, f: &KtFile, node: u32, idx: usize, out: &mut Sink) {
        let m = &self.methods[idx];
        let msg = match &m.reason {
            Some(r) => format!("The method `{}` has been forbidden: {r}", m.matcher.display),
            None => format!("The method `{}` has been forbidden in the detekt config.", m.matcher.display),
        };
        out.node(f, node, msg);
    }

    fn check_call(&self, cx: &mut Sem, call: u32, out: &mut Sink) {
        let Ok(cands) = cx.call_cands(call) else { return };
        if let Some(all) = cx.call_fitting(call) {
            if all.len() > 1 {
                if let Some(idx) = match_cands(cx, &all, &self.methods) {
                    self.report_at(cx.f, call, idx, out);
                    return;
                }
                let args: Vec<u32> = value_args(cx.f, call).collect();
                if !call_args::decidable(cx, &all, &args, 0) {
                    return;
                }
            }
        }
        if let Some(idx) = match_cands(cx, &cands, &self.methods) {
            self.report_at(cx.f, call, idx, out);
        }
    }

    fn check_dot_qualified(&self, cx: &mut Sem, dq: u32, out: &mut Sink) {
        let f = cx.f;
        if strict_parent(f, dq, K::ImportDirective).is_some() || strict_parent(f, dq, K::PackageDirective).is_some() {
            return;
        }
        let Some((recv, sel)) = qualified_parts(f, dq) else { return };
        if f.tree.k(sel) != K::NameRef {
            return;
        }
        // Check if `dq` is a Java synthetic getter/setter or Kotlin property access.
        let is_setter = f.tree.parent_of(dq).is_some_and(|p| f.tree.k(p) == K::Binary && f.op_kind(p) == T::Eq);
        if !is_setter {
            if let Ok(Some(cand)) = cx.java_getter(recv, sel) {
                if let Some(idx) = match_cands(cx, &[cand], &self.methods) {
                    self.report_at(f, dq, idx, out);
                }
                return;
            }
        }
        let recv_ty = match cx.qualifier(recv) {
            Qual::Value => cx.type_of(recv),
            Qual::Class(c) => match cx.class(&c) {
                Some(Cls::Lib(l)) if l.origin == cp::Origin::Java => return,
                _ => match cx.object_type(&c) {
                    Ty::Unknown => return,
                    t => t,
                },
            },
            Qual::Package(_) => {
                // Top-level property in package `p` — check if `Val::Top` resolves it cleanly.
                if let Qual::Package(p) = cx.qualifier(recv) {
                    let name = crate::sem::name_str(f.text(sel));
                    let v = cx.resolve_value(sel, f.text(sel));
                    let _ = (p, name, v);
                }
                return;
            }
            Qual::Unknown(_) => return,
        };
        if matches!(recv_ty, Ty::Unknown) {
            return;
        }
        let prop_name = crate::sem::name_str(f.text(sel));
        let (mems, complete) = cx.members(&recv_ty, prop_name);
        if !complete {
            return;
        }
        let props: Vec<_> = mems.into_iter().filter(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none() && m.sig.flags & flag::STATIC == 0).collect();
        let Some(first) = props.first() else { return };
        if first.sig.decl.is_none() {
            // Check if library class is Java (a Java field is not a KaPropertySymbol).
            if matches!(cx.class(&first.sig.owner), Some(Cls::Lib(l)) if l.origin == cp::Origin::Java) {
                return;
            }
        }
        if is_setter && first.sig.flags & flag::VAR == 0 {
            return;
        }
        let mut matched = None;
        for (i, m) in self.methods.iter().enumerate() {
            if m.matcher.matches_accessor(&first.sig.owner, &first.sig.name, is_setter) {
                matched = Some(i);
                break;
            }
        }
        if matched.is_none() {
            let lin = cx.lin(&first.sig.owner);
            for item in lin.items.iter().skip(1) {
                let Some(sfq) = ty::fq_of(item) else { continue };
                let (smems, scomp) = cx.members(&ty::cls(sfq), prop_name);
                if !scomp {
                    return;
                }
                for sm in smems {
                    if sm.sig.kind != SigKind::Prop || sm.sig.flags & (flag::PRIVATE | flag::STATIC) != 0 {
                        continue;
                    }
                    for (i, m) in self.methods.iter().enumerate() {
                        if m.matcher.matches_accessor(&sm.sig.owner, &sm.sig.name, is_setter) {
                            matched = Some(i);
                            break;
                        }
                    }
                    if matched.is_some() {
                        break;
                    }
                }
                if matched.is_some() {
                    break;
                }
            }
        }
        if let Some(idx) = matched {
            self.report_at(f, dq, idx, out);
        }
    }

    fn check_operator(&self, cx: &mut Sem, expr: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(opref) = f.tree.child(expr, K::OperationRef) else { return };
        let text = f.text(opref);
        let operands: Vec<u32> = f.tree.children(expr).filter(|&c| c != opref && is_expression(f.tree.k(c))).collect();
        let (recv, arity, op_names): (u32, usize, Vec<&str>) = match f.tree.k(expr) {
            K::Binary => {
                let (Some(&l), Some(&r)) = (operands.first(), operands.get(1)) else { return };
                match text {
                    b"+" => (l, 1, vec!["plus"]),
                    b"-" => (l, 1, vec!["minus"]),
                    b"*" => (l, 1, vec!["times"]),
                    b"/" => (l, 1, vec!["div"]),
                    b"%" => (l, 1, vec!["rem"]),
                    b".." => (l, 1, vec!["rangeTo"]),
                    b"..<" => (l, 1, vec!["rangeUntil"]),
                    b"<" | b">" | b"<=" | b">=" => (l, 1, vec!["compareTo"]),
                    b"+=" => (l, 1, vec!["plusAssign", "plus"]),
                    b"-=" => (l, 1, vec!["minusAssign", "minus"]),
                    b"*=" => (l, 1, vec!["timesAssign", "times"]),
                    b"/=" => (l, 1, vec!["divAssign", "div"]),
                    b"%=" => (l, 1, vec!["remAssign", "rem"]),
                    b"in" | b"!in" => (r, 1, vec!["contains"]),
                    b"==" | b"!=" | b"===" | b"!==" | b"&&" | b"||" | b"?:" | b"=" | b"?." | b"." | b"as" | b"as?" | b"is" | b"!is" | b"->" => return,
                    _ => (l, 1, vec![crate::sem::name_str(text)]),
                }
            }
            K::Prefix | K::Postfix => {
                let Some(&e) = operands.first() else { return };
                match (f.tree.k(expr), text) {
                    (_, b"++") => (e, 0, vec!["inc"]),
                    (_, b"--") => (e, 0, vec!["dec"]),
                    (K::Prefix, b"-") => {
                        let d = deparenthesize(f, e);
                        if f.tree.k(d) == K::IntConst && !f.text(d).last().is_some_and(|c| matches!(c, b'L' | b'l' | b'u' | b'U')) {
                            return;
                        }
                        (e, 0, vec!["unaryMinus"])
                    }
                    (K::Prefix, b"+") => {
                        let d = deparenthesize(f, e);
                        if f.tree.k(d) == K::IntConst && !f.text(d).last().is_some_and(|c| matches!(c, b'L' | b'l' | b'u' | b'U')) {
                            return;
                        }
                        (e, 0, vec!["unaryPlus"])
                    }
                    (K::Prefix, b"!") => (e, 0, vec!["not"]),
                    _ => return,
                }
            }
            _ => return,
        };
        let recv_ty = cx.type_of(recv);
        if !matches!(recv_ty, Ty::Class { .. }) {
            return;
        }
        for op_name in op_names {
            let (mems, complete) = cx.members(&recv_ty, op_name);
            if !complete {
                return;
            }
            let cands: Vec<Cand> = mems
                .into_iter()
                .filter(|m| m.sig.kind == SigKind::Fun && m.sig.recv.is_none() && m.sig.params.len() == arity)
                .map(|m| Cand { sig: m.sig, env: m.env, recv: Some(recv_ty.clone()) })
                .collect();
            if !cands.is_empty() {
                if let Some(idx) = match_cands(cx, &cands, &self.methods) {
                    self.report_at(f, opref, idx, out);
                }
                return;
            }
        }
    }

    fn check_callable_ref(&self, cx: &mut Sem, cref: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(ref_node) = f.tree.last_child(cref).filter(|&c| f.tree.k(c) == K::NameRef) else { return };
        let name = crate::sem::name_str(f.text(ref_node));
        let first = f.tree.first_child(cref);
        let cands: Vec<Cand> = match first {
            Some(recv) if recv != ref_node => {
                let recv_ty = match cx.qualifier(recv) {
                    Qual::Class(c) => ty::cls(&c),
                    Qual::Value => cx.type_of(recv),
                    Qual::Package(_) | Qual::Unknown(_) => return,
                };
                if !matches!(recv_ty, Ty::Class { .. }) {
                    return;
                }
                let (mems, complete) = cx.members(&recv_ty, name);
                if !complete {
                    return;
                }
                let funs: Vec<Cand> = mems
                    .into_iter()
                    .filter(|m| m.sig.kind == SigKind::Fun && m.sig.recv.is_none())
                    .map(|m| Cand { sig: m.sig, env: m.env, recv: Some(recv_ty.clone()) })
                    .collect();
                if funs.is_empty() {
                    return;
                }
                funs
            }
            _ => {
                if let Val::Top(sigs) = cx.resolve_value(ref_node, f.text(ref_node)) {
                    sigs.into_iter().filter(|s| s.kind == SigKind::Fun).map(|s| Cand { sig: s, env: Vec::new(), recv: None }).collect()
                } else {
                    return;
                }
            }
        };
        if cands.is_empty() {
            return;
        }
        if let Some(idx) = match_cands(cx, &cands, &self.methods) {
            self.report_at(f, ref_node, idx, out);
        }
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.methods = cfg
            .values_with_reason("methods", DEFAULT_METHODS)
            .into_iter()
            .map(|(v, r)| ForbiddenMethod { matcher: FnMatcher::parse(&v), reason: r })
            .collect();
    }

    fn sem_kinds(&self) -> &'static [K] {
        if self.methods.is_empty() {
            &[]
        } else {
            &[K::Call, K::DotQualified, K::Binary, K::Prefix, K::Postfix, K::CallableRef]
        }
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        match cx.f.tree.k(n) {
            K::Call => self.check_call(cx, n, out),
            K::DotQualified => self.check_dot_qualified(cx, n, out),
            K::Binary | K::Prefix | K::Postfix => self.check_operator(cx, n, out),
            K::CallableRef => self.check_callable_ref(cx, n, out),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("forbidden_method_call::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/ForbiddenMethodCall");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["ForbiddenMethodCall".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-active.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-active.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["ForbiddenMethodCall"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "active: both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
