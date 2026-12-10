//! detekt `NoNameShadowing` (naming).
//!
//! detekt source: detekt-rules-naming/src/main/kotlin/dev/detekt/rules/naming/NoNameShadowing.kt
//! Default options: {}
//!
//! A rule of the second pass. Two things need resolution, both through detekt's
//! `KtLambdaExpression.hasImplicitParameter()`: whether a lambda without declared parameters has
//! an implicit `it` (the function type expected where it is passed has one parameter), and
//! whether an `it` inside it means that parameter. Where the lambda's expected type is unknown
//! the rule says nothing.

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "NoNameShadowing",
    origin: Origin::Detekt,
    set: "naming",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `KtClassOrObject`.
fn is_class_or_object(k: K) -> bool {
    matches!(k, K::Class | K::ObjectDeclaration | K::EnumEntry)
}

/// `KtClass`: classes, interfaces and enum entries, not objects.
fn is_kt_class(k: K) -> bool {
    matches!(k, K::Class | K::EnumEntry)
}

/// `KtFunction`: named and anonymous functions, lambdas' function literals, constructors.
fn is_kt_function(k: K) -> bool {
    matches!(k, K::Fun | K::FunctionLiteral | K::PrimaryConstructor | K::SecondaryConstructor)
}

/// detekt's `containingClassOrObject()`: the nearest class or object, the element itself included.
fn containing(f: &KtFile, n: u32) -> Option<u32> {
    let mut c = Some(n);
    while let Some(x) = c {
        if is_class_or_object(f.tree.k(x)) {
            return Some(x);
        }
        c = f.tree.parent_of(x);
    }
    None
}

/// PSI's `containingClassOrObject` of a class: the class whose body it is declared in directly.
fn outer_class(f: &KtFile, class: u32) -> Option<u32> {
    let body = f.tree.parent_of(class)?;
    if f.tree.k(body) != K::ClassBody {
        return None;
    }
    f.tree.parent_of(body).filter(|&p| is_class_or_object(f.tree.k(p)))
}

/// The classes whose parameters a declaration can see: its class and, through `inner`, the
/// classes around; for a declaration in an object, every object around it.
fn accessible_classes(f: &KtFile, decl: u32) -> Vec<u32> {
    let mut out = Vec::new();
    match containing(f, decl) {
        Some(c) if is_kt_class(f.tree.k(c)) => {
            let mut cur = Some(c);
            while let Some(c) = cur {
                out.push(c);
                cur = if f.has_modifier(c, Soft::Inner) { outer_class(f, c) } else { None };
            }
        }
        Some(c) => {
            // Walk only directly enclosing named objects (stopping at anonymous `object : ...`
            // literals so methods/properties of an anonymous object inside a companion/object
            // function do not see the enclosing function's parameters).
            let mut cur = Some(c);
            while let Some(x) = cur {
                if f.tree.k(x) == K::ObjectDeclaration {
                    out.push(x);
                }
                cur = outer_class(f, x).filter(|&p| f.tree.k(p) == K::ObjectDeclaration);
            }
        }
        None => {}
    }
    out
}

fn is_unqualified_value_ref(f: &KtFile, n: u32) -> bool {
    let Some(p) = f.tree.parent_of(n) else { return true };
    match f.tree.k(p) {
        K::DotQualified | K::SafeQualified | K::CallableRef => f.tree.first_child(p) == Some(n),
        K::ValueArgumentName | K::LabelQualifier | K::UserType | K::ImportDirective | K::PackageDirective => false,
        _ => true,
    }
}

fn has_param_named(f: &KtFile, owner: u32, name: &[u8]) -> bool {
    value_params(f, owner).any(|p| f.name(p).map(unquote) == Some(name))
}

fn unquote(n: &[u8]) -> &[u8] {
    if n.len() >= 2 && n[0] == b'`' && n[n.len() - 1] == b'`' {
        &n[1..n.len() - 1]
    } else {
        n
    }
}

fn lambda_declares_params(f: &KtFile, lambda: u32) -> bool {
    let lit = f.tree.child(lambda, K::FunctionLiteral).unwrap_or(lambda);
    value_params(f, lit).next().is_some()
}

/// `hasImplicitParameter()`: `Some(true)` when the lambda has an implicit `it`, `None` when the
/// type expected of it is unknown.
fn has_implicit_parameter(cx: &mut Sem, lambda: u32) -> Option<bool> {
    if lambda_declares_params(cx.f, lambda) {
        return Some(false);
    }
    // `{ -> }` declares that it has no parameters.
    let lit = cx.f.tree.child(lambda, K::FunctionLiteral).unwrap_or(lambda);
    if cx.f.own_token(lit, T::Arrow).is_some() {
        return Some(false);
    }
    let sig = cx.lambda_sig(lambda);
    if !sig.known {
        return None;
    }
    Some(sig.arity == 1)
}

impl Rule {
    fn check(&self, cx: &mut Sem, decl: u32, start: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name_node) = f.name_node(decl) else { return };
        // The identifier as written (backticks included) is compared with the names of the
        // parameters around, which are not quoted: a quoted name never matches.
        let name = f.text(name_node);
        if name == b"_" {
            return;
        }
        let acc = accessible_classes(f, decl);
        let in_initializer = f.tree.ancestor(decl, &[K::ClassInitializer]).is_some();
        let decl_class = f.tree.ancestor(decl, &[K::Class, K::EnumEntry]);
        let mut unknown = false;
        let mut p = f.tree.parent_of(start);
        while let Some(a) = p {
            p = f.tree.parent_of(a);
            let k = f.tree.k(a);
            if !(is_kt_class(k) || is_kt_function(k) || k == K::Lambda) {
                continue;
            }
            let accessible = match containing(f, a) {
                None => acc.is_empty(),
                Some(c) => acc.contains(&c),
            };
            if !accessible {
                continue;
            }
            let matched = if is_kt_class(k) {
                in_initializer && decl_class == Some(a) && f.tree.child(a, K::PrimaryConstructor).is_some_and(|pc| has_param_named(f, pc, name))
            } else if is_kt_function(k) {
                has_param_named(f, a, name)
            } else if lambda_declares_params(f, a) {
                let lit = f.tree.child(a, K::FunctionLiteral).unwrap_or(a);
                has_param_named(f, lit, name)
            } else if name == b"it" {
                match has_implicit_parameter(cx, a) {
                    Some(b) => b,
                    None => {
                        unknown = true;
                        false
                    }
                }
            } else {
                false
            };
            if matched {
                out.name_leaf(f, decl, format!("Name shadowed: {}", String::from_utf8_lossy(name)));
                return;
            }
        }
        let _ = unknown;
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Property, K::DestructuringEntry, K::ValueParameter, K::Lambda]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        match f.tree.k(n) {
            K::Property => {
                // detekt's `NoNameShadowing` checks local properties only (`property.isLocal`),
                // not top-level or class/object member properties.
                if matches!(f.tree.parent_of(n).map(|p| f.tree.k(p)), Some(K::ClassBody | K::File)) {
                    return;
                }
                self.check(cx, n, n, out);
            }
            K::DestructuringEntry => {
                if let Some(p) = f.tree.parent_of(n) {
                    self.check(cx, n, p, out);
                }
            }
            K::ValueParameter => {
                // Skip named parameters in function types (`(x: Int) -> Unit`), which are type
                // annotations rather than declarations.
                let parent = f.tree.parent_of(n);
                let gp = parent.and_then(|p| f.tree.parent_of(p));
                if gp.is_some_and(|g| f.tree.k(g) == K::FunctionType) {
                    return;
                }
                // `parameter.parent.parent.parent as? KtLambdaExpression`.
                let ggp = gp.and_then(|p| f.tree.parent_of(p));
                let start = match ggp {
                    Some(l) if f.tree.k(l) == K::Lambda => l,
                    _ => {
                        let Some(fun) = f.tree.ancestor(n, &[K::Fun, K::FunctionLiteral, K::PrimaryConstructor, K::SecondaryConstructor]) else { return };
                        if f.tree.k(fun) == K::PrimaryConstructor {
                            // The class, so that the search starts above it.
                            match f.tree.ancestor(n, &[K::Class, K::EnumEntry]) {
                                Some(c) => c,
                                None => return,
                            }
                        } else {
                            fun
                        }
                    }
                };
                self.check(cx, n, start, out);
            }
            K::Lambda => {
                // An implicit `it` used inside a lambda whose enclosing lambda has one too.
                if lambda_declares_params(f, n) {
                    return;
                }
                let Some(outer) = f.tree.ancestor(n, &[K::Lambda]) else { return };
                if lambda_declares_params(f, outer) {
                    return;
                }
                let its: Vec<u32> = f
                    .tree
                    .descendants(n)
                    .filter(|&d| f.tree.k(d) == K::NameRef && f.text(d) == b"it" && is_unqualified_value_ref(f, d))
                    .collect();
                if its.is_empty() {
                    return;
                }
                if has_implicit_parameter(cx, n) != Some(true) {
                    return;
                }
                let mut refers = false;
                for d in its {
                    if let Val::Local(Local::It(l)) = cx.resolve_value(d, b"it") {
                        if l == n {
                            refers = true;
                            break;
                        }
                    }
                }
                if !refers {
                    return;
                }
                if has_implicit_parameter(cx, outer) == Some(true) {
                    out.node(f, n, "Name shadowed: implicit lambda parameter 'it'");
                }
            }
            _ => {}
        }
    }
}
