//! detekt `UnnecessaryInnerClass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UnnecessaryInnerClass.kt
//! Default options: {}

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::flag;
use crate::sem::ty::{self, Ty};
use crate::sem::{Cls, Local, Sem, SigKind};
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UnnecessaryInnerClass",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn find_parent_classes(f: &KtFile, mut class: u32) -> Vec<u32> {
    let mut out = Vec::new();
    while let Some(p) = strict_parent(f, class, K::Class) {
        out.push(p);
        class = p;
    }
    out
}

/// Remove `current_class` and all ancestors up to (not including) `used_idx` from `candidates`.
fn mark_used_index(class_chain: &[u32], candidates: &mut HashMap<u32, Vec<u32>>, used_idx: usize) {
    let Some(&cur) = class_chain.last() else { return };
    if let Some(parents) = candidates.remove(&cur) {
        for &anc in &parents[..used_idx] {
            candidates.remove(&anc);
        }
    }
}

/// Conservatively remove `current_class` and all its candidate parent classes when an expression
/// inside `current_class` cannot be resolved (so it might reference any enclosing class).
fn mark_all_unknown(class_chain: &[u32], candidates: &mut HashMap<u32, Vec<u32>>) {
    let Some(&cur) = class_chain.last() else { return };
    if let Some(parents) = candidates.remove(&cur) {
        for anc in parents {
            candidates.remove(&anc);
        }
    }
}

/// Check if an expression/reference inside the current class uses one of `parents` (returning the
/// index in `parents`, or `Err(())` if unknown and must conservatively cancel all).
fn check_node_usage(cx: &mut Sem, n: u32, parents: &[u32], parent_fqs: &[Option<String>]) -> Result<Option<usize>, ()> {
    let f = cx.f;
    let match_fq = |fq: &str| -> Option<usize> {
        parent_fqs.iter().position(|pf| pf.as_deref() == Some(fq))
    };
    match f.tree.k(n) {
        K::This => match cx.this_type(n) {
            Ty::Unknown => Err(()),
            t => Ok(ty::fq_of(&t).and_then(match_fq)),
        },
        K::Call => {
            let Some(callee) = f.tree.first_child(n).filter(|&c| f.tree.k(c) == K::NameRef) else { return Ok(None) };
            let _ = callee;
            if let Some(recv) = cx.call_receiver(n) {
                match cx.qualifier(recv) {
                    Qual::Class(_) | Qual::Package(_) => return Ok(None),
                    Qual::Unknown(_) => return Err(()),
                    Qual::Value => {
                        return match cx.type_of(recv) {
                            Ty::Unknown => Err(()),
                            t => Ok(ty::fq_of(&t).and_then(match_fq)),
                        };
                    }
                }
            }
            let Ok(cands) = cx.call_cands(n) else { return Err(()) };
            let mut hit: Option<usize> = None;
            for c in &cands {
                if c.sig.kind == SigKind::Ctor {
                    let is_inner = match cx.class(&c.sig.owner) {
                        Some(Cls::Proj(id)) => cx.w.decl(id).flags & flag::INNER != 0,
                        Some(Cls::Lib(l)) => l.flags & cp::class_flags::INNER != 0,
                        None => return Err(()),
                    };
                    if is_inner {
                        // Inner class constructor call: its `owner` is `Outer.OtherInner`, whose
                        // outer class is `Outer`.
                        if let Some(outer_fq) = c.sig.owner.rsplit_once('.').map(|(o, _)| o) {
                            if let Some(i) = match_fq(outer_fq) {
                                hit = Some(hit.map_or(i, |prev| prev.min(i)));
                            }
                        }
                    }
                } else if c.sig.member && c.sig.recv.is_none() {
                    if let Some(r) = &c.recv {
                        if let Some(fq) = ty::fq_of(r) {
                            if let Some(i) = match_fq(fq) {
                                hit = Some(hit.map_or(i, |prev| prev.min(i)));
                            }
                        } else if matches!(r, Ty::Unknown) {
                            return Err(());
                        }
                    }
                }
            }
            Ok(hit)
        }
        K::NameRef => {
            if strict_parent(f, n, K::ImportDirective).is_some()
                || strict_parent(f, n, K::PackageDirective).is_some()
                || strict_parent(f, n, K::TypeReference).is_some()
                || strict_parent(f, n, K::LabelQualifier).is_some()
                || strict_parent(f, n, K::ValueArgumentName).is_some()
            {
                return Ok(None);
            }
            if let Some(p) = f.tree.parent_of(n) {
                match f.tree.k(p) {
                    K::Call if f.tree.first_child(p) == Some(n) => return Ok(None),
                    K::DotQualified | K::SafeQualified => {
                        if let Some((recv, sel)) = qualified_parts(f, p) {
                            if sel == n {
                                return match cx.qualifier(recv) {
                                    Qual::Class(_) | Qual::Package(_) => Ok(None),
                                    Qual::Unknown(_) => Err(()),
                                    Qual::Value => match cx.type_of(recv) {
                                        Ty::Unknown => Err(()),
                                        t => Ok(ty::fq_of(&t).and_then(match_fq)),
                                    },
                                };
                            }
                        }
                    }
                    K::CallableRef => {
                        if f.tree.last_child(p) == Some(n) && f.tree.first_child(p) != Some(n) {
                            if let Some(recv) = f.tree.first_child(p) {
                                return match cx.qualifier(recv) {
                                    Qual::Class(_) | Qual::Package(_) => Ok(None),
                                    Qual::Unknown(_) => Err(()),
                                    Qual::Value => match cx.type_of(recv) {
                                        Ty::Unknown => Err(()),
                                        t => Ok(ty::fq_of(&t).and_then(match_fq)),
                                    },
                                };
                            }
                        }
                    }
                    _ => {}
                }
            }
            match cx.resolve_value(n, f.text(n)) {
                Val::Local(Local::Var(_) | Local::CtorParam(_) | Local::It(_) | Local::Field | Local::Fun(_)) => Ok(None),
                Val::Top(_) | Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) => Ok(None),
                Val::Local(Local::Class(_)) | Val::Unknown(_) => Err(()),
                Val::Member(_) | Val::NodeMember(_) => {
                    match cx.last_owner {
                        Some((owner_node, false)) => Ok(parents.iter().position(|&p| p == owner_node)),
                        Some((_, true)) => Ok(None),
                        None => Err(()),
                    }
                }
            }
        }
        K::OperationRef => {
            let Some(p) = f.tree.parent_of(n) else { return Ok(None) };
            let op = f.text(n);
            if matches!(f.tree.k(p), K::Binary) && matches!(op, b"==" | b"!=" | b"===" | b"!==" | b"&&" | b"||" | b"?:" | b"=" | b"?." | b"." | b"as" | b"as?" | b"is" | b"!is" | b"->") {
                return Ok(None);
            }
            let recv = match f.tree.k(p) {
                K::Binary if matches!(op, b"in" | b"!in") => f.tree.children(p).filter(|&c| c != n && is_expression(f.tree.k(c))).nth(1),
                K::Binary | K::Prefix | K::Postfix => f.tree.children(p).find(|&c| c != n && is_expression(f.tree.k(c))),
                _ => return Ok(None),
            };
            let Some(recv) = recv else { return Ok(None) };
            match cx.type_of(recv) {
                Ty::Unknown => Err(()),
                t => Ok(ty::fq_of(&t).and_then(match_fq)),
            }
        }
        _ => Ok(None),
    }
}

fn walk_tree(
    cx: &mut Sem,
    node: u32,
    class_chain: &mut Vec<u32>,
    candidates: &mut HashMap<u32, Vec<u32>>,
    out: &mut Sink,
) {
    let f = cx.f;
    let is_class = f.tree.k(node) == K::Class && !is_interface(f, node);
    if is_class {
        class_chain.push(node);
        if f.has_modifier(node, Soft::Inner) {
            candidates.insert(node, find_parent_classes(f, node));
        }
    }

    if let Some(&cur) = class_chain.last() {
        if let Some(parents) = candidates.get(&cur).cloned() {
            let parent_fqs: Vec<Option<String>> = parents.iter().map(|&p| cx.class_fq_of_node(p)).collect();
            match check_node_usage(cx, node, &parents, &parent_fqs) {
                Ok(Some(idx)) => mark_used_index(class_chain, candidates, idx),
                Ok(None) => {}
                Err(()) => mark_all_unknown(class_chain, candidates),
            }
        }
    }

    let kids: Vec<u32> = f.tree.children(node).collect();
    for c in kids {
        walk_tree(cx, c, class_chain, candidates, out);
    }

    if is_class {
        let parent_class = candidates.get(&node).and_then(|v| v.first().copied());
        if f.has_modifier(node, Soft::Inner)
            && candidates.contains_key(&node)
            && parent_class.is_none_or(|pc| !f.has_modifier(pc, Soft::Inner) || candidates.contains_key(&pc))
        {
            let name = f.name(node).map(crate::sem::name_str).unwrap_or("");
            out.node(f, node, format!("Class '{name}' does not require `inner` keyword."));
            candidates.remove(&node);
        }
        class_chain.pop();
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        // Skip files without any `inner` modifier fast.
        if !(0..f.tree.len()).any(|n| f.tree.k(n) == K::Class && f.has_modifier(n, Soft::Inner)) {
            return;
        }
        let mut class_chain = Vec::new();
        let mut candidates = HashMap::new();
        walk_tree(cx, 0, &mut class_chain, &mut candidates, out);
    }
}
