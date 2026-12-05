//! detekt `MultilineLambdaItParameter` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/MultilineLambdaItParameter.kt
//! Default options: {}
//!
//! A rule of the second pass. detekt visits every lambda whose body is multiline: more than one
//! statement, or a single statement whose text spans lines. It reports the lambda when it
//! declares a parameter named `it`, or when it declares none, the compiler gives it exactly one
//! (the implicit `it`), and a name `it` somewhere under it means that parameter.
//!
//! The second needs the lambda's expected function type, and for every `it` under it, which
//! lambda's parameter it is. The rule reports when the resolver knows the lambda has one
//! parameter and some `it` under it resolves to it; when that is not known, it says nothing.

use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::{Local, Sem};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "MultilineLambdaItParameter",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// `isMultiline()`: more than one statement, or one whose text spans lines.
fn is_multiline(f: &KtFile, lit: u32) -> bool {
    let Some(body) = f.tree.child(lit, K::Block) else { return false };
    let mut st = statements(f, body);
    match (st.next(), st.next()) {
        (None, _) => false,
        (Some(s), None) => f.text(s).contains(&b'\n'),
        _ => true,
    }
}

/// Whether some `it` under the lambda means its implicit parameter (`None`: not known).
fn uses_implicit_it(cx: &mut Sem, lambda: u32) -> Option<bool> {
    let f = cx.f;
    let sig = cx.lambda_sig(lambda);
    if !sig.known {
        return None;
    }
    if sig.arity != 1 {
        return Some(false);
    }
    let mut unknown = false;
    for n in f.tree.descendants(lambda) {
        if f.tree.k(n) != K::NameRef || f.text(n) != b"it" {
            continue;
        }
        // A selector (`a.it`) or an argument's name is not the parameter.
        let p = f.tree.parent_of(n);
        if let Some(p) = p {
            match f.tree.k(p) {
                K::DotQualified | K::SafeQualified | K::CallableRef if f.tree.first_child(p) != Some(n) => continue,
                K::ValueArgumentName | K::UserType => continue,
                _ => {}
            }
        }
        match cx.resolve_value(n, b"it") {
            Val::Local(Local::It(l)) if l == lambda => return Some(true),
            Val::Local(_) | Val::Member(_) | Val::NodeMember(_) | Val::Top(_) | Val::Classifier(_) | Val::EnumEntry(_) | Val::Package(_) => {}
            Val::Unknown(_) => unknown = true,
        }
    }
    if unknown {
        None
    } else {
        Some(false)
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Lambda]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(lit) = f.tree.child(n, K::FunctionLiteral) else { return };
        if !is_multiline(f, lit) {
            return;
        }
        let has_params = f.tree.child(lit, K::ValueParameterList).is_some() || f.own_token(lit, T::Arrow).is_some();
        if value_params(f, lit).any(|p| f.name(p) == Some(b"it")) {
            out.node(f, n, "The parameter name in a multiline lambda should not be an explicit `it`. Consider giving your parameter a readable and descriptive name.");
        } else if !has_params && uses_implicit_it(cx, n) == Some(true) {
            out.node(f, n, "The implicit `it` should not be used in a multiline lambda. Consider giving your parameter a readable and descriptive name.");
        }
    }
}
