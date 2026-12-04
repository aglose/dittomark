//! compose-rules' `DefaultsVisibility` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)
//!
//! A `XDefaults` class or object less visible than the most visible composable `X` of the file
//! that refers to it (by a name reference in a parameter's default value or in its block body).

use super::compose_common::{
    default_value, fun_body_block, fun_name, is_composable_function, is_local_declaration, visibility, report_at_name};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "DefaultsVisibility",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    // `visitClassOrObject`: classes, objects (companions and object literals included) and enum
    // entries.
    fn kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration, K::EnumEntry]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(defaults) = f.name(n) else { return };
        let Some(composable) = defaults.strip_suffix(b"Defaults") else { return };
        if composable.is_empty() {
            return;
        }
        // The most visible of the file's composables named `composable` that use `defaults`.
        let mut best: Option<u32> = None;
        let mut best_rank = 0;
        for fun in 0..f.tree.len() {
            if !matches!(f.tree.k(fun), K::Fun | K::PrimaryConstructor | K::SecondaryConstructor)
                || fun_name(f, fun) != Some(composable)
                || !is_composable_function(f, fun)
            {
                continue;
            }
            let in_defaults = value_params(f, fun).filter_map(|p| default_value(f, p)).any(|d| refers_to(f, d, defaults));
            if !in_defaults && !fun_body_block(f, fun).map_or(false, |b| refers_to(f, b, defaults)) {
                continue;
            }
            let rank = visibility_rank(f, fun).1;
            // `maxByOrNull`: the first of the largest.
            if best.is_none() || rank > best_rank {
                best = Some(fun);
                best_rank = rank;
            }
        }
        let Some(fun) = best else { return };
        let (own, own_rank) = visibility_rank(f, n);
        if own_rank < best_rank {
            let (theirs, _) = visibility_rank(f, fun);
            let name = String::from_utf8_lossy(defaults);
            report_at_name(f, n, out,
                format!(
                    "`Defaults` objects should match visibility of the composables they serve. `{name}` is {own} but it should be {theirs}.\n\
See https://mrmans0n.github.io/compose-rules/rules/#componentdefaults-object-should-match-the-composable-visibility for more information."
                ),
            );
        }
    }
}

/// `findAllChildrenByClass<KtReferenceExpression>().any { it.text == name }`, the node itself
/// included. Of the reference expressions only a simple name can have that text (a label
/// reference's text has its `@`).
fn refers_to(f: &KtFile, root: u32, name: &[u8]) -> bool {
    (root..f.tree.end[root as usize]).any(|n| f.tree.k(n) == K::NameRef && f.text(n) == name)
}

/// `visibilityString` and `visibilityInt`.
fn visibility_rank(f: &KtFile, decl: u32) -> (&'static str, i32) {
    let v = visibility(f, decl);
    // `isPublic`: not local, and `public` or no visibility written.
    if !is_local_declaration(f, decl) && matches!(v, None | Some(Soft::Public)) {
        return ("public", 4);
    }
    match v {
        Some(Soft::Protected) => ("protected", 2),
        Some(Soft::Internal) => ("internal", 3),
        Some(Soft::Private) => ("private", 1),
        _ => ("not supported", 0),
    }
}
