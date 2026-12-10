//! detekt `AbstractClassCanBeInterface` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/AbstractClassCanBeInterface.kt
//! Default options: {"ignoreSealedClasses": false}
//!
//! A rule of the second pass; the sibling of `AbstractClassCanBeConcreteClass`. detekt visits
//! every class and looks at those that are not interfaces, not local, do not have only private
//! constructors, and are `abstract` or (unless `ignoreSealedClasses`) `sealed`. The finding is the
//! class's name. Its members are the functions and properties of its body and the `val` and `var`
//! parameters of its primary constructor.
//!
//! - A class that inherits from a class (any supertype that is a class and not `Any`) is left out.
//! - With no members it is reported unless a constructor has a parameter, a secondary constructor
//!   has a statement in its body, or a nested class (not an object or companion) is `internal`.
//! - With members, a class that names no supertype is reported when
//!   - some member is abstract-like (`abstract`, or `open` with no backing field: no initializer or
//!     a constant one: a literal that is not a string, or the name of a project's `const val`),
//!   - none of those is `internal` or `protected`, no constructor has a parameter, no secondary
//!     constructor has a statement, no nested class is `internal`,
//!   - and no member is concrete.
//!   A class that names a supertype is never reported: the compiler's member scope holds the
//!     members of `Any` as well, which are concrete.
//!
//! The one question for the resolver is whether a supertype of a class without members is a class
//! (an unresolved supertype leaves the class alone) and, for a property that is `open` and
//! initialized with a name, what the name is.

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::Ty;
use crate::sem::{Cls, Sem, SigKind};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "AbstractClassCanBeInterface",
    origin: Origin::Detekt,
    set: "style",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule {
    ignore_sealed: bool,
}

const ABSTRACT_MESSAGE: &str = "An abstract class without a concrete member can be refactored to an interface.";
const SEALED_MESSAGE: &str = "A sealed class without a concrete member can be refactored to a sealed interface.";

/// Whether a class is local (declared in a function, an accessor, an initializer, a lambda, an
/// object expression).
fn is_local(f: &KtFile, class: u32) -> bool {
    f.tree.ancestor(class, &[K::Fun, K::PropertyAccessor, K::ClassInitializer, K::SecondaryConstructor, K::Lambda, K::ObjectLiteral]).is_some()
}

/// A member of the class: the body's functions and properties, the primary constructor's `val`
/// and `var` parameters.
fn members(f: &KtFile, class: u32) -> Vec<u32> {
    let mut out: Vec<u32> = f.tree.child(class, K::ClassBody).into_iter().flat_map(|b| f.tree.children(b)).filter(|&c| matches!(f.tree.k(c), K::Fun | K::Property)).collect();
    if let Some(pc) = f.tree.child(class, K::PrimaryConstructor) {
        out.extend(value_params(f, pc).filter(|&p| f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some()));
    }
    out
}

/// `hasConstOrNoBackingField`: yes, no, or unknown (`None`).
fn const_or_no_backing_field(cx: &mut Sem, member: u32) -> Option<bool> {
    let f = cx.f;
    if f.tree.k(member) != K::Property {
        return Some(true);
    }
    let Some(init) = initializer(f, member) else { return Some(true) };
    match f.tree.k(init) {
        // Numbers, booleans, characters and `null`; a string is a template, not a constant.
        K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null => Some(true),
        K::NameRef => {
            let raw = f.text(init);
            match cx.resolve_value(init, raw) {
                Val::Top(sigs) => {
                    if sigs.is_empty() {
                        return None;
                    }
                    let consts = sigs.iter().filter(|s| s.kind == SigKind::Prop && s.flags & flag::CONST != 0 && s.decl.is_some()).count();
                    if consts == sigs.len() {
                        Some(true)
                    } else if consts == 0 {
                        Some(false)
                    } else {
                        None
                    }
                }
                Val::Member(m) => Some(m.sig.kind == SigKind::Prop && m.sig.flags & flag::CONST != 0 && m.sig.decl.is_some()),
                Val::Local(_) | Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) => Some(false),
                Val::NodeMember(_) | Val::Unknown(_) => None,
            }
        }
        _ => Some(false),
    }
}

/// Whether the class inherits from a class: `None` where a supertype is not known.
fn has_parent_class(cx: &mut Sem, class: u32, entries: usize) -> Option<bool> {
    let (supers, complete) = cx.node_supers(class);
    if !complete || supers.len() != entries {
        return None;
    }
    for t in &supers {
        let Ty::Class { fq, .. } = t else { return None };
        if &**fq == "kotlin.Any" {
            continue;
        }
        let is_class = match cx.class(fq)? {
            Cls::Proj(id) => cx.w.decl(id).kind == DeclKind::Class,
            Cls::Lib(l) => l.kind == cp::ClassKind::Class,
        };
        if is_class {
            return Some(true);
        }
    }
    Some(false)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.ignore_sealed = cfg.bool("ignoreSealedClasses", false);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if f.name(n).is_none() || is_interface(f, n) || is_local(f, n) {
            return;
        }
        // `hasOnlyPrivateConstructors`
        let primary = f.tree.child(n, K::PrimaryConstructor);
        let secondary: Vec<u32> = f.tree.child(n, K::ClassBody).into_iter().flat_map(|b| f.tree.children(b)).filter(|&c| f.tree.k(c) == K::SecondaryConstructor).collect();
        let private_only = match primary {
            None => !secondary.is_empty() && secondary.iter().all(|&c| f.has_modifier(c, Soft::Private)),
            Some(pc) => f.has_modifier(pc, Soft::Private) && secondary.iter().all(|&c| f.has_modifier(c, Soft::Private)),
        };
        if private_only {
            return;
        }
        let sealed = f.has_modifier(n, Soft::Sealed);
        if sealed {
            if self.ignore_sealed {
                return;
            }
        } else if !f.has_modifier(n, Soft::Abstract) {
            return;
        }
        let message = if sealed { SEALED_MESSAGE } else { ABSTRACT_MESSAGE };

        let entries = f.tree.child(n, K::SuperTypeList).map(|l| f.tree.children(l).count()).unwrap_or(0);
        let ctor_param = primary.is_some_and(|pc| value_params(f, pc).next().is_some()) || secondary.iter().any(|&c| value_params(f, c).next().is_some());
        let ctor_body = secondary.iter().any(|&c| body_block(f, c).is_some_and(|b| f.tree.first_child(b).is_some()));
        let internal_class = f.tree.child(n, K::ClassBody).into_iter().flat_map(|b| f.tree.children(b)).any(|c| f.tree.k(c) == K::Class && f.has_modifier(c, Soft::Internal));

        let members = members(f, n);
        if members.is_empty() {
            if entries > 0 && has_parent_class(cx, n, entries) != Some(false) {
                return;
            }
            if ctor_param || ctor_body || internal_class {
                return;
            }
            out.name_leaf(f, n, message);
            return;
        }
        // With a supertype the compiler's member scope has the concrete members of `Any`.
        if entries > 0 {
            return;
        }
        let mut abstract_like = Vec::new();
        let mut concrete = 0;
        for &m in &members {
            if f.has_modifier(m, Soft::Abstract) {
                abstract_like.push(m);
            } else if f.has_modifier(m, Soft::Open) {
                match const_or_no_backing_field(cx, m) {
                    Some(true) => abstract_like.push(m),
                    Some(false) => concrete += 1,
                    None => return,
                }
            } else {
                concrete += 1;
            }
        }
        if abstract_like.is_empty() || abstract_like.iter().any(|&m| f.has_modifier(m, Soft::Internal) || f.has_modifier(m, Soft::Protected)) || ctor_param || ctor_body || internal_class {
            return;
        }
        if concrete == 0 {
            out.name_leaf(f, n, message);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    /// The rule's option, over its fixture: `config-<name>.yml` beside the real tool's
    /// `expected-<name>.xml`. (The fixture test of every type rule runs the default options.)
    /// Needs `GREENLIGHT_TEST_CLASSPATH`, as that test does.
    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("abstract_class_can_be_interface::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/AbstractClassCanBeInterface");
        for (name, allowed) in [("ignore-sealed", 3)] {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec!["AbstractClassCanBeInterface".to_string()];
            cfg.lint_enabled = false;
            cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join(format!("config-{name}.yml"))).unwrap());
            cfg.detekt_defaults = false;
            cfg.read_classpath_file(Path::new(&classpath));
            let expected = crate::oracle::read_detekt(&dir.join(format!("expected-{name}.xml")), &dir).unwrap();
            let engine = Engine::new(cfg);
            let run = engine.run();
            let table = crate::oracle::compare(&run, &expected, &|_| true, false);
            let p = &table["AbstractClassCanBeInterface"];
            assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed <= allowed, "{name}: both {} missed {} (allowed {allowed}) extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
        }
    }
}
