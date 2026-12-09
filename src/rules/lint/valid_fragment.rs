//! lint's `FragmentDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/FragmentDetector.kt`.
//! Issues:
//! - ValidFragment: Fragment not instantiatable (kotlin-semantic)
//!
//! Checks subclasses of `android.app.Fragment` and `android.support.v4.app.Fragment`
//! (not `androidx.fragment.app.Fragment`):
//! - anonymous subclasses (`object : Fragment() {}`) are not static;
//! - non-abstract/non-sealed subclasses must be public;
//! - nested subclasses must be static (not `inner class`);
//! - must have a public no-arg default constructor, and avoid non-default constructors.

use super::types::Typed;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static VALID_FRAGMENT: RuleMeta = RuleMeta {
    id: "ValidFragment",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VALID_FRAGMENT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

#[derive(Default)]
pub struct Check;

const PLATFORM_FRAGMENT: &str = "android.app.Fragment";
const SUPPORT_V4_FRAGMENT: &str = "android.support.v4.app.Fragment";

fn is_non_public(f: &KtFile, node: u32) -> bool {
    f.has_modifier(node, Soft::Private)
        || f.has_modifier(node, Soft::Protected)
        || f.has_modifier(node, Soft::Internal)
}

/// Byte offset of the `constructor` keyword in a primary or secondary constructor, else the `(`
/// of its parameter list.
fn ctor_name_offset(f: &KtFile, ctor: u32) -> u32 {
    let tree = f.tree;
    let s = tree.tok_start[ctor as usize];
    let e = tree.tok_end[ctor as usize];
    // Skip any leading ModifierList tokens when searching for `constructor`.
    let scan_from = tree
        .child(ctor, K::ModifierList)
        .map_or(s, |ml| tree.tok_end[ml as usize]);
    for ti in scan_from..e {
        let tok = f.lexed.toks[ti as usize];
        if tok.kind == T::Ident && tok.soft() == Soft::Constructor {
            return tok.start;
        }
        if tok.kind == T::LPar {
            return tok.start;
        }
    }
    if let Some(vpl) = tree.child(ctor, K::ValueParameterList) {
        return f.span(vpl).0;
    }
    f.span(ctor).0
}

fn param_has_default(f: &KtFile, param: u32) -> bool {
    let s = f.tree.tok_start[param as usize];
    let e = f.tree.tok_end[param as usize];
    (s..e).any(|ti| f.lexed.toks[ti as usize].kind == T::Eq)
}

fn is_fragment_subclass(cx: &mut Typed, class_node: u32) -> bool {
    cx.class_node_is_subclass_of(class_node, PLATFORM_FRAGMENT)
        || cx.class_node_is_subclass_of(class_node, SUPPORT_V4_FRAGMENT)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Typed, node: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let kind = tree.k(node);

        // Anonymous `object : Fragment() {}`: K::ObjectDeclaration inside K::ObjectLiteral.
        if kind == K::ObjectDeclaration {
            if let Some(parent) = tree.parent_of(node).filter(|&p| tree.k(p) == K::ObjectLiteral) {
                if is_fragment_subclass(cx, node) {
                    out.report(
                        &VALID_FRAGMENT,
                        parent,
                        f.span(parent).0,
                        "Fragments should be static such that they can be re-instantiated by the system, and anonymous classes are not static",
                    );
                }
                return;
            }
        }

        // Interfaces, annotation classes, and enum classes cannot instantiate Fragment, and
        // abstract / sealed classes are skipped by FragmentDetector.
        if kind == K::Class
            && (is_interface(f, node)
                || f.has_modifier(node, Soft::Abstract)
                || f.has_modifier(node, Soft::Sealed)
                || f.has_modifier(node, Soft::Annotation)
                || f.has_modifier(node, Soft::Enum))
        {
            return;
        }

        // Fast syntax check: must have a supertype list to extend Fragment.
        if tree.child(node, K::SuperTypeList).is_none() {
            return;
        }

        if !is_fragment_subclass(cx, node) {
            return;
        }

        let Some(name_node) = f.name_node(node) else { return };
        let name_off = f.span(name_node).0;
        let fq = cx
            .sem
            .class_fq_of_node(node)
            .unwrap_or_else(|| f.text_str(name_node).trim_matches('`').to_string());

        if is_non_public(f, node) {
            out.report(
                &VALID_FRAGMENT,
                node,
                name_off,
                format!("This fragment class should be public ({fq})"),
            );
            return;
        }

        // A nested class in Kotlin is static unless declared `inner`.
        if kind == K::Class && f.has_modifier(node, Soft::Inner) {
            let in_class = tree
                .parent_of(node)
                .is_some_and(|p| tree.k(p) == K::ClassBody);
            if in_class {
                out.report(
                    &VALID_FRAGMENT,
                    node,
                    name_off,
                    format!("This fragment inner class should be static ({fq})"),
                );
                return;
            }
        }

        // Kotlin `object` declarations have an implicit private 0-arg constructor.
        if kind == K::ObjectDeclaration {
            out.report(
                &VALID_FRAGMENT,
                node,
                name_off,
                "The default constructor must be public",
            );
            return;
        }

        let primary = tree.child(node, K::PrimaryConstructor);
        let secondaries: Vec<u32> = tree
            .child(node, K::ClassBody)
            .map(|body| {
                tree.children(body)
                    .filter(|&c| tree.k(c) == K::SecondaryConstructor)
                    .collect()
            })
            .unwrap_or_default();

        if primary.is_none() && secondaries.is_empty() {
            // Implicit public no-arg constructor.
            return;
        }

        let mut has_default_ctor = false;
        let mut has_ctor = false;

        if let Some(prim) = primary {
            has_ctor = true;
            let params: Vec<u32> = value_params(f, prim).collect();
            let public = !is_non_public(f, prim);
            let loc = ctor_name_offset(f, prim);
            if params.is_empty() {
                if public {
                    has_default_ctor = true;
                } else {
                    out.report(
                        &VALID_FRAGMENT,
                        prim,
                        loc,
                        "The default constructor must be public",
                    );
                    return;
                }
            } else {
                out.report(
                    &VALID_FRAGMENT,
                    prim,
                    loc,
                    "Avoid non-default constructors in fragments: use a default constructor plus `Fragment#setArguments(Bundle)` instead",
                );
                // Kotlin generates a synthetic 0-arg constructor when every primary constructor
                // parameter has a default value.
                if params.iter().all(|&p| param_has_default(f, p)) {
                    if public {
                        has_default_ctor = true;
                    } else {
                        out.report(
                            &VALID_FRAGMENT,
                            prim,
                            loc,
                            "The default constructor must be public",
                        );
                        return;
                    }
                }
            }
        }

        for sec in secondaries {
            has_ctor = true;
            let params: Vec<u32> = value_params(f, sec).collect();
            let public = !is_non_public(f, sec);
            let loc = ctor_name_offset(f, sec);
            if params.is_empty() {
                if public {
                    has_default_ctor = true;
                } else {
                    out.report(
                        &VALID_FRAGMENT,
                        sec,
                        loc,
                        "The default constructor must be public",
                    );
                    return;
                }
            } else {
                out.report(
                    &VALID_FRAGMENT,
                    sec,
                    loc,
                    "Avoid non-default constructors in fragments: use a default constructor plus `Fragment#setArguments(Bundle)` instead",
                );
                if f.has_annotation(sec, &[b"JvmOverloads"])
                    && params.iter().all(|&p| param_has_default(f, p))
                {
                    if public {
                        has_default_ctor = true;
                    } else {
                        out.report(
                            &VALID_FRAGMENT,
                            sec,
                            loc,
                            "The default constructor must be public",
                        );
                        return;
                    }
                }
            }
        }

        if !has_default_ctor && has_ctor {
            out.report(
                &VALID_FRAGMENT,
                node,
                name_off,
                format!("This fragment should provide a default constructor (a public constructor with no arguments) (`{fq}`)"),
            );
        }
    }
}
