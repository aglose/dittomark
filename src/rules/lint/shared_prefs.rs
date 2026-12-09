//! lint's `SharedPrefsDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/SharedPrefsDetector.kt`.
//! Issues:
//! - MutatingSharedPrefs: Mutating an Immutable SharedPrefs Set (kotlin-semantic)
//!
//! Reports mutating calls (`add*`, `remove*`, `retainAll`, `clear`) invoked on the `Set<String>`
//! returned by `android.content.SharedPreferences.getStringSet(...)`, following the value
//! directly through chained calls, `!!`, `?:`, `as`/`as?`, parentheses, and local variables
//! within the enclosing method.

use super::types::Typed;
use crate::rules::prelude::*;
use std::collections::HashSet;

pub const IMPLEMENTED: bool = true;

pub static MUTATING_SHARED_PREFS: RuleMeta = RuleMeta {
    id: "MutatingSharedPrefs",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MUTATING_SHARED_PREFS];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const SHARED_PREFERENCES: &str = "android.content.SharedPreferences";
const MSG: &str = "Do not modify the set returned by `SharedPreferences.getStringSet()``";

#[derive(Default)]
pub struct Check;

fn is_mutating_method(name: &str) -> bool {
    name.starts_with("add") || name.starts_with("remove") || name == "retainAll" || name == "clear"
}

fn enclosing_method(f: &KtFile, n: u32) -> Option<u32> {
    let mut p = Some(n);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Fun if !is_local(f, a) && f.name(a).is_some() => return Some(a),
            K::PropertyAccessor | K::SecondaryConstructor => return Some(a),
            K::ClassInitializer => {
                let class = f.tree.parent_of(a).and_then(|b| f.tree.parent_of(b))?;
                return (!f.has_modifier(class, Soft::Value)).then_some(a);
            }
            K::Property if !is_local(f, a) => return None,
            K::ValueParameter | K::SuperTypeList | K::File => return None,
            _ => {}
        }
        p = f.tree.parent_of(a);
    }
    None
}

/// The qualified expression (`recv.call(...)` / `recv?.call(...)`) that `call` is the selector
/// of, or `call` itself if unqualified.
fn call_expr(f: &KtFile, call: u32) -> u32 {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(call) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call) {
            return p;
        }
    }
    call
}

/// Resolve a local variable or parameter `NameRef` lexically within `method`.
fn resolve_local_decl(f: &KtFile, method: u32, name_ref: u32) -> Option<u32> {
    let name = f.text_str(name_ref).trim_matches('`');
    let tree = f.tree;
    let mut cur = name_ref;
    while let Some(parent) = tree.parent_of(cur) {
        if tree.k(parent) == K::Block {
            for stmt in tree.children(parent) {
                if stmt >= cur {
                    break;
                }
                if tree.k(stmt) == K::Property && f.name_node(stmt).map(|n| f.text_str(n).trim_matches('`')) == Some(name) {
                    return Some(stmt);
                }
            }
        } else if matches!(tree.k(parent), K::Fun | K::SecondaryConstructor | K::PropertyAccessor) {
            for p in value_params(f, parent) {
                if f.name_node(p).map(|n| f.text_str(n).trim_matches('`')) == Some(name) {
                    return Some(p);
                }
            }
        }
        if parent == method {
            break;
        }
        cur = parent;
    }
    None
}

struct Flow<'a> {
    f: &'a KtFile<'a>,
    method: u32,
    seed: u32,
    vars: HashSet<u32>,
    reported: Vec<(u32, u32)>,
}

impl<'a> Flow<'a> {
    fn walk(&mut self, node: u32) -> bool {
        let f = self.f;
        let tree = f.tree;
        if node == self.seed {
            return true;
        }
        match tree.k(node) {
            K::Parenthesized => {
                if let Some(inner) = tree.first_child(node) {
                    return self.walk(inner);
                }
                false
            }
            K::Postfix => {
                let is_bang_bang = tree.child(node, K::OperationRef).is_some_and(|op| f.text(op) == b"!!");
                let mut tracked = false;
                for c in tree.children(node) {
                    if self.walk(c) && is_bang_bang {
                        tracked = true;
                    }
                }
                tracked
            }
            K::BinaryWithType => {
                // `expr as MutableSet<String>` or `expr as? MutableSet<String>`
                let is_cast = tree.child(node, K::OperationRef).is_some_and(|op| matches!(f.text(op), b"as" | b"as?"));
                let mut ch = tree.children(node);
                let lhs_tracked = ch.next().is_some_and(|c| self.walk(c));
                for rest in ch {
                    self.walk(rest);
                }
                is_cast && lhs_tracked
            }
            K::Binary => {
                let op_kind = f.op_kind(node);
                let mut ch = tree.children(node);
                let Some(lhs) = ch.next() else { return false };
                let op_node = tree.child(node, K::OperationRef);
                let rhs = tree.last_child(node).filter(|&r| r != lhs && Some(r) != op_node);
                if op_kind == T::Eq {
                    let rhs_tracked = rhs.is_some_and(|r| self.walk(r));
                    if tree.k(lhs) == K::NameRef {
                        if let Some(decl) = resolve_local_decl(f, self.method, lhs) {
                            if rhs_tracked {
                                self.vars.insert(decl);
                            } else {
                                self.vars.remove(&decl);
                            }
                        }
                    } else {
                        self.walk(lhs);
                    }
                    return false;
                }
                if op_kind == T::Elvis {
                    let lhs_tracked = self.walk(lhs);
                    let rhs_tracked = rhs.is_some_and(|r| self.walk(r));
                    return lhs_tracked || rhs_tracked;
                }
                self.walk(lhs);
                if let Some(r) = rhs {
                    self.walk(r);
                }
                false
            }
            K::Property if is_local(f, node) => {
                if let Some(init) = initializer(f, node) {
                    if self.walk(init) {
                        self.vars.insert(node);
                    }
                }
                false
            }
            K::NameRef => {
                if let Some(decl) = resolve_local_decl(f, self.method, node) {
                    return self.vars.contains(&decl);
                }
                false
            }
            K::DotQualified | K::SafeQualified => {
                let Some(recv) = tree.first_child(node) else { return false };
                let Some(sel) = tree.last_child(node).filter(|&s| s != recv) else { return false };
                let recv_tracked = self.walk(recv);
                if recv_tracked && tree.k(sel) == K::Call {
                    if let Some(callee) = tree.first_child(sel).filter(|&c| tree.k(c) == K::NameRef) {
                        let name = f.text_str(callee).trim_matches('`');
                        if is_mutating_method(name) {
                            self.reported.push((sel, f.span(node).0));
                        }
                    }
                }
                // Walk call arguments (do not re-walk `sel` as a plain NameRef receiver).
                for c in tree.children(sel) {
                    if tree.k(c) != K::NameRef {
                        self.walk(c);
                    }
                }
                false
            }
            K::If => {
                let mut result_tracked = false;
                for c in tree.children(node) {
                    match tree.k(c) {
                        K::Then | K::Else => {
                            if self.walk(c) {
                                result_tracked = true;
                            }
                        }
                        _ => {
                            self.walk(c);
                        }
                    }
                }
                result_tracked
            }
            K::Then | K::Else | K::Block => {
                let mut last_tracked = false;
                for c in tree.children(node) {
                    last_tracked = self.walk(c);
                }
                last_tracked
            }
            // Do not cross into nested classes/objects/local functions.
            K::Class | K::ObjectDeclaration => false,
            K::Fun if node != self.method => false,
            _ => {
                for c in tree.children(node) {
                    self.walk(c);
                }
                false
            }
        }
    }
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
        let Some(callee_node) = tree.first_child(call).filter(|&c| tree.k(c) == K::NameRef) else {
            return;
        };
        if f.text_str(callee_node).trim_matches('`') != "getStringSet" {
            return;
        }
        let is_shared_prefs = cx.for_all_callees(call, |_, callee| Some(&*callee.sig.owner == SHARED_PREFERENCES));
        if is_shared_prefs != Some(true) {
            return;
        }
        let Some(method) = enclosing_method(f, call) else { return };
        let seed = call_expr(f, call);
        let mut flow = Flow { f, method, seed, vars: HashSet::new(), reported: Vec::new() };
        flow.walk(method);
        for (node, off) in flow.reported {
            out.report(&MUTATING_SHARED_PREFS, node, off, MSG);
        }
    }
}
