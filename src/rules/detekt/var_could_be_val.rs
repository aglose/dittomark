//! detekt `VarCouldBeVal` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/VarCouldBeVal.kt
//! Default options: {"ignoreLateinitVar": false}
//!
//! A rule of the second pass. detekt collects the `var`s that may be `val` (local ones, private
//! ones, and the ones of an object literal) and every assignment by the text of what is assigned;
//! a candidate is reported when no assignment with its name resolves to it. Two things are
//! resolved here:
//!
//! - **An assignment's target.** `x = 1`, `x++`, `this.x += 1`, `other.x = 1`: asked of the
//!   resolver the way UnusedPrivateProperty asks about references. An assignment that may mean
//!   the candidate, or cannot be told, counts, and the candidate is not reported. (detekt
//!   reports a `var` whose only assignments it cannot resolve; which those are is not known
//!   here.)
//! - **What escapes.** A `var` of an object literal can be assigned by whoever gets the object,
//!   so detekt drops the properties of a literal that is returned, directly or through a
//!   variable it was assigned to. It keeps a map from the variable's symbol to the literal's
//!   properties while it walks the file, each action after the element's children, and that
//!   order is kept here: a `return o` before `o = object { … }` in that order drops nothing.
//!   Where a name cannot be resolved, everything it might stand for is dropped.

use super::unused_private_property::{owner_of, Cand, Use};
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem};
use std::collections::HashMap;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "VarCouldBeVal",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &["CanBeVal"],
};

#[derive(Default)]
pub struct Rule {
    ignore_lateinit_var: bool,
}

fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

/// The object literal a property is a member of: its `ObjectDeclaration`.
fn literal_of(f: &KtFile, prop: u32) -> Option<u32> {
    let object = owner_of(f, prop).filter(|&o| f.tree.k(o) == K::ObjectDeclaration)?;
    f.tree.parent_of(object).filter(|&p| f.tree.k(p) == K::ObjectLiteral).map(|_| object)
}

/// `KtProperty.isEscapeCandidate()`: a property of an object literal that is not private.
fn is_escape_candidate(f: &KtFile, prop: u32) -> bool {
    !f.has_modifier(prop, Soft::Private) && literal_of(f, prop).is_some()
}

/// The escape candidates in the object literal `literal` (a `K::ObjectLiteral`), nested ones too.
fn escape_candidates(f: &KtFile, literal: u32) -> Vec<u32> {
    f.tree.descendants(literal).filter(|&d| f.tree.k(d) == K::Property && is_escape_candidate(f, d)).collect()
}

/// What a name stands for, as far as two names standing for the same thing goes.
#[derive(PartialEq, Eq, Clone, Debug)]
enum Sym {
    /// A declaration of this file: its node.
    Node(u32),
    /// Something else that is known.
    Other(String),
}

/// A variable an object literal was assigned to, and the literal's properties.
struct Escape {
    /// `None`: what the variable's name meant could not be told.
    sym: Option<Sym>,
    name: Vec<u8>,
    props: Vec<u32>,
}

struct Walk {
    candidates: Vec<u32>,
    escapes: Vec<Escape>,
}

impl Walk {
    /// detekt's `resolveSymbol()` of a name: `Err` when it cannot be told here.
    fn symbol(cx: &mut Sem, r: u32) -> Result<Sym, ()> {
        let name = cx.f.text(r);
        Ok(match cx.resolve_value(r, name) {
            Val::Local(Local::Var(n)) | Val::Local(Local::CtorParam(n)) | Val::Local(Local::Fun(n)) | Val::Local(Local::Class(n)) => Sym::Node(n),
            Val::Local(Local::It(l)) => Sym::Other(format!("it of {l}")),
            Val::Local(Local::Field) => Sym::Other(format!("field at {}", cx.f.tree.ancestor(r, &[K::Property]).unwrap_or(0))),
            Val::Member(m) => match cx.node_of_sig(&m.sig) {
                Some(n) => Sym::Node(n),
                None => Sym::Other(format!("member {}.{}", m.sig.owner, m.sig.name)),
            },
            Val::NodeMember(n) => Sym::Node(n),
            Val::Top(sigs) if sigs.len() == 1 => match cx.node_of_sig(&sigs[0]) {
                Some(n) => Sym::Node(n),
                None => Sym::Other(format!("top {}.{}", sigs[0].owner, sigs[0].name)),
            },
            Val::Classifier(fq) | Val::EnumEntry(fq) => Sym::Other(format!("class {fq}")),
            Val::Package(p) => Sym::Other(format!("package {p}")),
            Val::Top(_) | Val::Unknown(_) => return Err(()),
        })
    }

    /// `evaluateAssignmentExpression`: what is assigned to `sym` is an object literal, or ends in
    /// one on some branch (each literal found replaces what was noted for the symbol before).
    fn assigned(&mut self, f: &KtFile, sym: &Option<Sym>, name: &[u8], e: u32) {
        match f.tree.k(e) {
            K::ObjectLiteral => {
                if sym.is_some() {
                    self.escapes.retain(|x| x.sym != *sym);
                }
                self.escapes.push(Escape { sym: sym.clone(), name: name.to_vec(), props: escape_candidates(f, e) });
            }
            K::If => {
                for branch in [K::Then, K::Else] {
                    if let Some(inner) = f.tree.child(e, branch).and_then(|b| f.tree.first_child(b)) {
                        self.assigned(f, sym, name, inner);
                    }
                }
            }
            K::Block => {
                if let Some(last) = statements(f, e).last() {
                    self.assigned(f, sym, name, last);
                }
            }
            _ => {}
        }
    }

    fn drop_candidates(&mut self, props: &[u32]) {
        self.candidates.retain(|c| !props.contains(c));
    }

    /// `evaluateReturnExpression`: what is returned is an object literal, or a variable one was
    /// assigned to, or ends in one of those on some branch.
    fn returned(&mut self, cx: &mut Sem, e: u32) {
        let f = cx.f;
        match f.tree.k(e) {
            K::ObjectLiteral => {
                let props = escape_candidates(f, e);
                self.drop_candidates(&props);
            }
            K::NameRef => {
                let name = unquote(f.text(e));
                let sym = Self::symbol(cx, e);
                let mut props = Vec::new();
                for x in &self.escapes {
                    let same = match (&sym, &x.sym) {
                        (Ok(s), Some(of)) => s == of,
                        // One of the two could not be told: the same name is taken as the same.
                        _ => x.name == name,
                    };
                    if same {
                        props.extend(&x.props);
                    }
                }
                self.drop_candidates(&props);
            }
            K::If => {
                for branch in [K::Then, K::Else] {
                    if let Some(inner) = f.tree.child(e, branch).and_then(|b| f.tree.first_child(b)) {
                        self.returned(cx, inner);
                    }
                }
            }
            K::Block => {
                if let Some(last) = statements(f, e).last() {
                    self.returned(cx, last);
                }
            }
            _ => {}
        }
    }
}

impl Rule {
    /// `KtProperty.isDeclarationCandidate()`.
    fn is_candidate(&self, f: &KtFile, prop: u32) -> bool {
        if f.own_token(prop, T::Var).is_none() || f.has_modifier(prop, Soft::Override) || (self.ignore_lateinit_var && f.has_modifier(prop, Soft::Lateinit)) {
            return false;
        }
        // A local variable, a private property, or a property of an object literal (which is
        // always inside some declaration that is not local).
        crate::rules::psi::is_local(f, prop) || f.has_modifier(prop, Soft::Private) || literal_of(f, prop).is_some()
    }
}

/// What an assignment assigns to: the expression, and the name reference in it that detekt's
/// key for it is the text of (`x`, or the `x` of `a.x`); `None` for anything else (`a[i]`, `(x)`).
fn target_name(f: &KtFile, assigned: u32) -> Option<u32> {
    match f.tree.k(assigned) {
        K::NameRef => Some(assigned),
        K::DotQualified | K::SafeQualified => f.tree.children(assigned).last().filter(|&s| f.tree.k(s) == K::NameRef),
        _ => None,
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_lateinit_var = cfg.bool("ignoreLateinitVar", false);
    }

    fn wants_sem_file(&self) -> bool {
        true
    }

    fn sem_file(&self, cx: &mut Sem, out: &mut Sink) {
        let f = cx.f;
        // Nothing to report without a `var` that is a candidate.
        if !(0..f.tree.len()).any(|n| f.tree.k(n) == K::Property && self.is_candidate(f, n)) {
            return;
        }
        // detekt acts on each element after its children: the elements in that order.
        let mut events: Vec<u32> = (0..f.tree.len())
            .filter(|&n| match f.tree.k(n) {
                K::Fun | K::Property | K::Return => true,
                K::Binary => matches!(f.op_kind(n), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq),
                K::Prefix | K::Postfix => matches!(f.op_kind(n), T::PlusPlus | T::MinusMinus),
                _ => false,
            })
            .collect();
        events.sort_by_key(|&n| (f.tree.end[n as usize], std::cmp::Reverse(n)));

        let mut walk = Walk { candidates: Vec::new(), escapes: Vec::new() };
        // The targets of the assignments, by the text detekt files them under.
        let mut assignments: HashMap<&[u8], Vec<u32>> = HashMap::new();
        for n in events {
            match f.tree.k(n) {
                K::Fun => {
                    if let Some(body) = body_expression(f, n) {
                        walk.returned(cx, body);
                    }
                }
                K::Property => {
                    if self.is_candidate(f, n) {
                        walk.candidates.push(n);
                    }
                    if let (Some(init), Some(name)) = (initializer(f, n), f.name(n)) {
                        walk.assigned(f, &Some(Sym::Node(n)), unquote(name), init);
                    }
                }
                K::Return => {
                    if let Some(e) = f.tree.children(n).find(|&c| f.tree.k(c) != K::LabelQualifier) {
                        walk.returned(cx, e);
                    }
                }
                K::Binary => {
                    let mut parts = f.tree.children(n).filter(|&c| f.tree.k(c) != K::OperationRef);
                    let (Some(left), right) = (parts.next(), parts.next()) else { continue };
                    if let Some(r) = target_name(f, left) {
                        assignments.entry(f.text(r)).or_default().push(r);
                    }
                    if let (Some(right), K::NameRef) = (right, f.tree.k(left)) {
                        // Only an object literal on the right is of interest: do not resolve
                        // the left of every assignment.
                        if matches!(f.tree.k(right), K::ObjectLiteral | K::If | K::Block) {
                            let sym = Walk::symbol(cx, left).ok();
                            walk.assigned(f, &sym, unquote(f.text(left)), right);
                        }
                    }
                }
                _ => {
                    if let Some(r) = f.tree.children(n).find(|&c| f.tree.k(c) != K::OperationRef).and_then(|base| target_name(f, base)) {
                        assignments.entry(f.text(r)).or_default().push(r);
                    }
                }
            }
        }

        for &prop in &walk.candidates {
            let Some(name) = f.name(prop).map(unquote) else { continue };
            let assigned = match assignments.get(name) {
                None => false,
                Some(targets) => {
                    let owner = owner_of(f, prop);
                    // In an `actual` class detekt counts an assignment it cannot resolve as one
                    // to the class's property of that name. Which those are is not known here:
                    // any assignment to the name counts.
                    if owner.is_some_and(|o| f.has_modifier(o, Soft::Actual)) {
                        true
                    } else {
                        let local = crate::rules::psi::is_local(f, prop);
                        let cand = Cand {
                            node: prop,
                            owner,
                            extension: !local && crate::sem::stub::receiver_and_type(f, prop).0.is_some(),
                            scoped: f.has_modifier(prop, Soft::Private),
                            local,
                        };
                        targets.iter().any(|&r| cand.classify(cx, r) != Use::No)
                    }
                }
            };
            if !assigned {
                // `Entity.from(property)`: where the element starts, its KDoc included.
                out.at(prop, psi_start(f, prop), format!("Variable '{}' could be val.", String::from_utf8_lossy(name)));
            }
        }
    }
}
