//! detekt `DataClassShouldBeImmutable` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/DataClassShouldBeImmutable.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DataClassShouldBeImmutable",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn report(f: &KtFile, out: &mut Sink, class: u32, decl: u32, start: u32) {
    let msg = format!("The data class {} contains a mutable property. The offending property is called {}", text(f.name(class)), text(f.name(decl)));
    out.at(decl, start, msg);
}

/// Where the compiler's tree starts a constructor parameter (`Entity.from`): at its doc comment,
/// if it has one. Unlike a member, a parameter does not take in the plain comments above it:
/// the Kotlin parser binds only doc comments to parameters.
fn parameter_start(f: &KtFile, param: u32) -> u32 {
    let first = f.span(param).0;
    let t = f.tree.tok_start[param as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    // The nearest doc comment between the previous token and the parameter.
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    comments[..hi].iter().rev().take_while(|c| c.start >= prev_end).find(|c| c.kind == CommentKind::KDoc).map_or(first, |c| c.start)
}

/// A name as Kotlin's string template prints it: `null` when there is none.
fn text(name: Option<&[u8]>) -> std::borrow::Cow<'_, str> {
    name.map_or("null".into(), String::from_utf8_lossy)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        if !f.has_modifier(n, Soft::Data) {
            return;
        }
        // `var` parameters of the primary constructor, then `var` properties of the body.
        if let Some(ctor) = tree.child(n, K::PrimaryConstructor) {
            for param in value_params(f, ctor).filter(|&p| f.own_token(p, T::Var).is_some()) {
                report(f, out, n, param, parameter_start(f, param));
            }
        }
        for prop in members(f, n).filter(|&m| tree.k(m) == K::Property && f.own_token(m, T::Var).is_some()) {
            // A property starts at the comments bound to it, plain ones included.
            report(f, out, n, prop, psi_start(f, prop));
        }
    }
}
