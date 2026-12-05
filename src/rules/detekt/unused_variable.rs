//! detekt `UnusedVariable` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnusedVariable.kt
//! Default options: {"allowedNames": "ignored|_"}
//!
//! A rule of the second pass. detekt registers the local variables (a local property, a `when`
//! subject's included), every destructuring entry (of a declaration, a lambda's parameter or a
//! `for` loop) and a `for` loop's variable, resolves every name reference of the file, and
//! reports the variables no reference resolves to. A write is a reference too (`x = 1`, `x++`);
//! a doc comment's `[x]` is not.
//!
//! A variable is only seen in its own scope, so here every reference of the file with the
//! variable's name is asked what it means:
//!
//! - certainly something else (a nearer local of that name, a member after a dot, an argument's
//!   name, a type): not a use;
//! - the variable, or "cannot tell": a use, and the variable is not reported.
//!
//! So a reference this code cannot resolve never produces a finding.

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem};
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnusedVariable",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["UNUSED_VARIABLE", "unused"],
};

pub struct Rule {
    allowed_names: Option<Regex>,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { allowed_names: None };
        r.configure(&RuleConfig::empty());
        r
    }
}

fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

/// The variables detekt registers, in the order of the file.
fn candidates(f: &KtFile) -> Vec<u32> {
    let mut out = Vec::new();
    for n in 0..f.tree.len() {
        match f.tree.k(n) {
            K::Property if is_local(f, n) => out.push(n),
            K::DestructuringEntry => out.push(n),
            // A `for` loop's variable (not a destructuring one, whose entries are registered).
            K::ValueParameter if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::For) && f.name(n).is_some() => out.push(n),
            _ => {}
        }
    }
    out
}

/// Where a variable can be referenced from: the block, lambda, loop or `when` it is declared in.
fn scope_of(f: &KtFile, var: u32) -> Option<u32> {
    let mut p = f.tree.parent_of(var)?;
    loop {
        match f.tree.k(p) {
            K::Block | K::FunctionLiteral | K::For | K::When | K::Script | K::File => return Some(p),
            _ => p = f.tree.parent_of(p)?,
        }
    }
}

/// Whether the reference `r`, which has the variable's name, is the variable or may be.
fn is_use(cx: &mut Sem, var: u32, r: u32) -> bool {
    let f = cx.f;
    let Some(p) = f.tree.parent_of(r) else { return true };
    match f.tree.k(p) {
        // A type's name; `f(name = …)`, which names the callee's parameter.
        K::UserType | K::ValueArgumentName => return false,
        // `x.name`, `x?.name`: a member.
        K::DotQualified | K::SafeQualified if f.tree.first_child(p) != Some(r) => return false,
        // `x::name`, a member; `::name`, which detekt does not resolve to a local variable
        // (a reference to one is not supported).
        K::CallableRef if f.tree.last_child(p) == Some(r) => return false,
        _ => {}
    }
    // In its own initializer the compiler still resolves the name to it (an error).
    if let Some(init) = initializer(f, var) {
        if init <= r && r < f.tree.end[init as usize] {
            return true;
        }
    }
    match cx.resolve_value(r, f.text(r)) {
        Val::Local(Local::Var(n)) => n == var,
        Val::Unknown(_) => true,
        _ => false,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allowed_names = cfg.regex("allowedNames", "ignored|_");
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        let cands: Vec<(u32, &[u8])> = candidates(f)
            .into_iter()
            .filter_map(|v| Some((v, unquote(f.name(v)?))))
            .filter(|(_, name)| !self.allowed_names.as_ref().is_some_and(|r| r.matches(&String::from_utf8_lossy(name))))
            .collect();
        if cands.is_empty() {
            return;
        }
        // Every name reference of the file with a candidate's name.
        let mut refs: HashMap<&[u8], Vec<u32>> = cands.iter().map(|&(_, name)| (name, Vec::new())).collect();
        for n in 0..f.tree.len() {
            if f.tree.k(n) == K::NameRef {
                if let Some(v) = refs.get_mut(unquote(f.text(n))) {
                    v.push(n);
                }
            }
        }
        for &(var, name) in &cands {
            let scope = scope_of(f, var);
            let used = refs[name].iter().any(|&r| scope.is_none_or(|s| f.tree.descendants(s).contains(&r)) && is_use(cx, var, r));
            if !used {
                out.name(f, var, format!("Variable `{}` is unused.", String::from_utf8_lossy(name)));
            }
        }
    }
}
