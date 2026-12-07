//! detekt `PropertyUsedBeforeDeclaration` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/PropertyUsedBeforeDeclaration.kt
//! Default options: {}
//!
//! A rule of the second pass. Walks the non-class members of each named class/object in source
//! order, flagging references to properties declared later in the same class body (including
//! transitive calls to private methods of the same class from `init` blocks and property
//! initializers).

use crate::rules::prelude::*;
use crate::sem::fx::{FxMap, FxSet};
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::flag;
use crate::sem::ty::Ty;
use crate::sem::{name_b, name_str, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PropertyUsedBeforeDeclaration",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn construction_initializer(f: &KtFile, member: u32) -> Option<u32> {
    match f.tree.k(member) {
        K::ClassInitializer => f.tree.child(member, K::Block),
        K::Property => initializer(f, member),
        _ => None,
    }
}

fn refers_to_target_prop(cx: &mut Sem, ref_node: u32, target_prop: u32, prop_name: &str) -> bool {
    let f = cx.f;
    let Some(p) = f.tree.parent_of(ref_node) else { return false };
    match f.tree.k(p) {
        K::ValueArgumentName | K::UserType | K::ImportDirective | K::PackageDirective | K::CallableRef | K::ClassLiteral => return false,
        K::Call if f.tree.first_child(p) == Some(ref_node) => return false,
        K::DotQualified | K::SafeQualified if f.tree.children(p).nth(1) == Some(ref_node) => {
            let Some(recv) = f.tree.first_child(p) else { return false };
            let t = match cx.qualifier(recv) {
                Qual::Class(c) => cx.object_type(&c),
                Qual::Value => cx.type_of(recv),
                _ => return false,
            };
            if matches!(t, Ty::Unknown) {
                return false;
            }
            let (mems, complete) = cx.members(&t, prop_name);
            if !complete {
                return false;
            }
            let Some(prop) = mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none() && m.sig.flags & flag::STATIC == 0) else {
                return false;
            };
            return cx.node_of_sig(&prop.sig) == Some(target_prop);
        }
        _ => {}
    }
    match cx.resolve_value(ref_node, f.text(ref_node)) {
        Val::Member(m) => m.sig.kind == SigKind::Prop && m.sig.recv.is_none() && cx.node_of_sig(&m.sig) == Some(target_prop),
        Val::NodeMember(nd) => nd == target_prop,
        _ => false,
    }
}

fn report_if_used_before(
    cx: &mut Sem,
    all_properties: &FxMap<Box<[u8]>, u32>,
    declared: &FxSet<u32>,
    reported: &mut FxSet<u32>,
    ref_node: u32,
    out: &mut Sink,
) {
    let f = cx.f;
    let key = name_b(f.text(ref_node));
    let Some(&target_prop) = all_properties.get(key) else { return };
    if declared.contains(&target_prop) {
        return;
    }
    let prop_name = name_str(f.text(ref_node));
    if !refers_to_target_prop(cx, ref_node, target_prop, prop_name) {
        return;
    }
    if reported.insert(ref_node) {
        out.node(f, ref_node, format!("'{}' is used before declaration.", f.text_str(ref_node)));
    }
}

fn resolve_private_class_fun(cx: &mut Sem, call: u32, body: u32) -> Option<u32> {
    let f = cx.f;
    let cands = cx.call_cands(call).ok()?;
    let [c] = cands.as_slice() else { return None };
    if c.sig.kind != SigKind::Fun {
        return None;
    }
    let fn_node = cx.node_of_sig(&c.sig)?;
    if f.tree.k(fn_node) != K::Fun || f.tree.parent_of(fn_node) != Some(body) || !f.has_modifier(fn_node, Soft::Private) {
        return None;
    }
    Some(fn_node)
}

fn walk_ignoring_nested(
    cx: &mut Sem,
    root: u32,
    cur: u32,
    body: u32,
    all_properties: &FxMap<Box<[u8]>, u32>,
    declared: &FxSet<u32>,
    reported: &mut FxSet<u32>,
    visited_funs: &mut FxSet<u32>,
    check_refs: bool,
    out: &mut Sink,
) {
    let f = cx.f;
    let k = f.tree.k(cur);
    if cur != root && matches!(k, K::Fun | K::Class | K::ObjectDeclaration) {
        return;
    }
    if k == K::Call {
        if let Some(fn_node) = resolve_private_class_fun(cx, cur, body) {
            if visited_funs.insert(fn_node) {
                walk_ignoring_nested(cx, fn_node, fn_node, body, all_properties, declared, reported, visited_funs, true, out);
            }
        }
    } else if check_refs && k == K::NameRef {
        report_if_used_before(cx, all_properties, declared, reported, cur, out);
    }
    for c in f.tree.children(cur).collect::<Vec<_>>() {
        walk_ignoring_nested(cx, root, c, body, all_properties, declared, reported, visited_funs, check_refs, out);
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        // Local classes and anonymous objects have `callableId == null` in K2, so detekt skips them.
        if cx.class_fq_of_node(n).is_none() {
            return;
        }
        let Some(body) = f.tree.child(n, K::ClassBody) else { return };
        let members: Vec<u32> = f.tree.children(body).filter(|&c| !matches!(f.tree.k(c), K::Class | K::ObjectDeclaration)).collect();
        let mut all_properties: FxMap<Box<[u8]>, u32> = FxMap::default();
        for &m in &members {
            if f.tree.k(m) == K::Property {
                if let Some(nm) = f.name(m) {
                    all_properties.insert(name_b(nm).into(), m);
                }
            }
        }
        if all_properties.is_empty() {
            return;
        }
        let mut declared: FxSet<u32> = FxSet::default();
        let mut reported: FxSet<u32> = FxSet::default();
        for &m in &members {
            for d in m..f.tree.end[m as usize] {
                if f.tree.k(d) == K::NameRef {
                    report_if_used_before(cx, &all_properties, &declared, &mut reported, d, out);
                }
            }
            if let Some(init) = construction_initializer(f, m) {
                let mut visited_funs = FxSet::default();
                walk_ignoring_nested(cx, init, init, body, &all_properties, &declared, &mut reported, &mut visited_funs, false, out);
            }
            if f.tree.k(m) == K::Property {
                declared.insert(m);
            }
        }
    }
}
