//! detekt `NullCheckOnMutableProperty` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/NullCheckOnMutableProperty.kt
//! Default options: {}
//!
//! A rule of the second pass. Walks each file in source order, collecting mutable properties
//! (`var` properties, primary-constructor `var` parameters, and `val` properties with a custom
//! getter) that have a `FqName`, and flags references inside an enclosing `if (prop != null)` (or
//! `&&`/`||` chains thereof) other than direct `== null`/`!= null` checks.

use crate::rules::prelude::*;
use crate::sem::fx::{FxMap, FxSet};
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::flag;
use crate::sem::ty::Ty;
use crate::sem::{name_str, Local, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NullCheckOnMutableProperty",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_null_check_op(f: &KtFile, bin: u32, op: T) -> bool {
    if f.tree.k(bin) != K::Binary || f.op_kind(bin) != op {
        return false;
    }
    let mut kids = f.tree.children(bin).filter(|&c| f.tree.k(c) != K::OperationRef);
    let (Some(l), Some(r), None) = (kids.next(), kids.next(), kids.next()) else { return false };
    f.text(l) == b"null" || f.text(r) == b"null"
}

fn is_non_null_check(f: &KtFile, bin: u32) -> bool {
    is_null_check_op(f, bin, T::ExclEq)
}

fn is_null_check(f: &KtFile, bin: u32) -> bool {
    is_null_check_op(f, bin, T::EqEq)
}

fn collect_non_null_checks(f: &KtFile, bin: u32, out: &mut Vec<u32>) {
    if is_non_null_check(f, bin) {
        out.push(bin);
        return;
    }
    let mut kids = f.tree.children(bin).filter(|&c| f.tree.k(c) != K::OperationRef);
    if let Some(l) = kids.next() {
        if f.tree.k(l) == K::Binary {
            collect_non_null_checks(f, l, out);
        }
    }
    if let Some(r) = kids.next() {
        if f.tree.k(r) == K::Binary {
            collect_non_null_checks(f, r, out);
        }
    }
}

fn is_const_expr(k: K) -> bool {
    matches!(k, K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null)
}

fn prop_fq_name(cx: &Sem, prop: u32) -> Option<String> {
    let f = cx.f;
    let name = name_str(f.name(prop)?);
    let parent = f.tree.parent_of(prop)?;
    match f.tree.k(parent) {
        K::File => {
            if cx.fs.package.is_empty() {
                Some(name.to_string())
            } else {
                Some(format!("{}.{name}", cx.fs.package))
            }
        }
        K::ClassBody => {
            let cls = f.tree.parent_of(parent)?;
            let cfq = cx.class_fq_of_node(cls)?;
            Some(if cfq.is_empty() { name.to_string() } else { format!("{cfq}.{name}") })
        }
        K::ValueParameterList => {
            let pc = f.tree.parent_of(parent)?;
            if f.tree.k(pc) != K::PrimaryConstructor {
                return None;
            }
            let cls = f.tree.parent_of(pc)?;
            let cfq = cx.class_fq_of_node(cls)?;
            Some(if cfq.is_empty() { name.to_string() } else { format!("{cfq}.{name}") })
        }
        _ => None,
    }
}

fn resolve_var_fq(cx: &mut Sem, ref_node: u32) -> Option<String> {
    let f = cx.f;
    if let Some(p) = f.tree.parent_of(ref_node) {
        match f.tree.k(p) {
            K::ValueArgumentName | K::UserType | K::ImportDirective | K::PackageDirective | K::CallableRef | K::ClassLiteral => return None,
            K::Call if f.tree.first_child(p) == Some(ref_node) => return None,
            K::DotQualified | K::SafeQualified if f.tree.children(p).nth(1) == Some(ref_node) => {
                let recv = f.tree.first_child(p)?;
                let name = name_str(f.text(ref_node));
                let t = match cx.qualifier(recv) {
                    Qual::Unknown(_) => return None,
                    Qual::Package(pkg) => {
                        let sc = cx.scan_scopes(cx.fs, name);
                        let _ = sc;
                        let h_fq = if pkg.is_empty() { name.to_string() } else { format!("{pkg}.{name}") };
                        return Some(h_fq);
                    }
                    Qual::Class(c) => cx.object_type(&c),
                    Qual::Value => cx.type_of(recv),
                };
                if matches!(t, Ty::Unknown) {
                    return None;
                }
                let (mems, complete) = cx.members(&t, name);
                if !complete {
                    return None;
                }
                let prop = mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none() && m.sig.flags & flag::STATIC == 0)?;
                return Some(if prop.sig.owner.is_empty() { prop.sig.name.to_string() } else { format!("{}.{}", prop.sig.owner, prop.sig.name) });
            }
            _ => {}
        }
    }
    match cx.resolve_value(ref_node, f.text(ref_node)) {
        Val::Local(Local::CtorParam(p)) => prop_fq_name(cx, p),
        Val::Member(m) if m.sig.kind == SigKind::Prop && m.sig.recv.is_none() => {
            Some(if m.sig.owner.is_empty() { m.sig.name.to_string() } else { format!("{}.{}", m.sig.owner, m.sig.name) })
        }
        Val::Top(sigs) => {
            let first = sigs.first()?;
            if first.kind != SigKind::Prop || first.recv.is_some() {
                return None;
            }
            if !sigs.iter().all(|s| s.kind == SigKind::Prop && s.recv.is_none() && s.owner == first.owner && s.name == first.name) {
                return None;
            }
            Some(if first.owner.is_empty() { first.name.to_string() } else { format!("{}.{}", first.owner, first.name) })
        }
        _ => None,
    }
}

fn is_getter_accessor(f: &KtFile, accessor: u32) -> bool {
    let r = f.tok_range(accessor);
    let from = f.tree.child(accessor, K::ModifierList).map_or(r.start, |m| f.tok_range(m).end);
    r.contains(&from) && f.tok_text(from) == b"get"
}

struct Visitor {
    mutable_properties: FxSet<String>,
    candidate_properties: FxMap<String, Vec<u32>>,
    /// How many `if`s are open with a candidate: with none, no reference can be reported, and
    /// none is resolved (resolving every name of a file is what this rule would cost otherwise).
    open: usize,
    /// Whether the file imports a name under an alias: then a reference's text need not be the
    /// name of the property it resolves to.
    aliases: bool,
}

impl Visitor {
    fn visit(&mut self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        match f.tree.k(n) {
            K::PrimaryConstructor => {
                for c in f.tree.children(n).collect::<Vec<_>>() {
                    self.visit(cx, c, out);
                }
                for p in value_params(f, n) {
                    if f.own_token(p, T::Var).is_some() {
                        if let Some(fq) = prop_fq_name(cx, p) {
                            self.mutable_properties.insert(fq);
                        }
                    }
                }
            }
            K::Property => {
                for c in f.tree.children(n).collect::<Vec<_>>() {
                    self.visit(cx, c, out);
                }
                let has_getter = f.tree.children(n).any(|c| f.tree.k(c) == K::PropertyAccessor && is_getter_accessor(f, c));
                if f.own_token(n, T::Var).is_some() || has_getter {
                    if let Some(fq) = prop_fq_name(cx, n) {
                        self.mutable_properties.insert(fq);
                    }
                }
            }
            K::If => {
                let mut checks = Vec::new();
                if let Some(cond) = f.tree.child(n, K::Condition).and_then(|c| f.tree.first_child(c)) {
                    if f.tree.k(cond) == K::Binary {
                        collect_non_null_checks(f, cond, &mut checks);
                    }
                }
                let mut pushed: Vec<String> = Vec::new();
                for check in checks {
                    let mut kids = f.tree.children(check).filter(|&c| f.tree.k(c) != K::OperationRef);
                    let (Some(l), Some(r)) = (kids.next(), kids.next()) else { continue };
                    let candidate = if is_const_expr(f.tree.k(l)) { r } else { l };
                    if f.tree.k(candidate) != K::NameRef {
                        continue;
                    }
                    let Some(fq) = resolve_var_fq(cx, candidate) else { continue };
                    if self.mutable_properties.contains(&fq) {
                        self.candidate_properties.entry(fq.clone()).or_default().push(n);
                        self.open += 1;
                        pushed.push(fq);
                    }
                }
                for c in f.tree.children(n).collect::<Vec<_>>() {
                    self.visit(cx, c, out);
                }
                for fq in pushed {
                    if let Some(stack) = self.candidate_properties.get_mut(&fq) {
                        stack.pop();
                        self.open -= 1;
                    }
                }
            }
            K::NameRef => {
                let skip = self.open == 0 || f.tree.parent_of(n).is_some_and(|p| is_non_null_check(f, p) || is_null_check(f, p));
                // What it resolves to is named as it is written (but through an import alias).
                let named = |fq: &str| fq.rsplit('.').next() == Some(name_str(f.text(n)));
                let skip = skip || (!self.aliases && !self.candidate_properties.iter().any(|(fq, stack)| !stack.is_empty() && named(fq)));
                if !skip {
                    if let Some(fq) = resolve_var_fq(cx, n) {
                        if let Some(&if_node) = self.candidate_properties.get(&fq).and_then(|s| s.last()) {
                            out.node(f, if_node, format!("Null-check is being called on mutable property '{fq}'."));
                        }
                    }
                }
            }
            _ => {
                for c in f.tree.children(n).collect::<Vec<_>>() {
                    self.visit(cx, c, out);
                }
            }
        }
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
        let mut v = Visitor {
            mutable_properties: FxSet::default(),
            candidate_properties: FxMap::default(),
            open: 0,
            aliases: crate::rules::android::imports(cx.f).any(|i| i.alias.is_some()),
        };
        v.visit(cx, 0, out);
    }
}
