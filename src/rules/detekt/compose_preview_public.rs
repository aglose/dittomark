//! compose-rules' `PreviewPublic` (io.nlopez.compose.rules 0.6.8, the detekt flavour).
//!
//! Source: https://github.com/mrmans0n/compose-rules/tree/v0.6.8 (rules/common/src/main/kotlin/io/nlopez/compose/rules/, the
//! detekt wrapper under rules/detekt/). Configured under `Compose:` in a detekt configuration,
//! as the plugin is. Default options (the plugin's config/config.yml):
//!   (none)

use super::compose_common::{is_composable, is_preview, report_at_name, visibility};
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "PreviewPublic",
    origin: Origin::Detekt,
    set: "Compose",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

const COMPOSABLES_PREVIEW_SHOULD_NOT_BE_PUBLIC: &str = "Composables annotated with @Preview that are used only for previewing the UI should not be public.\n\
See https://mrmans0n.github.io/compose-rules/rules/#preview-composables-should-not-be-public for more information.";

#[derive(Default)]
pub struct Rule;

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun, K::PrimaryConstructor, K::SecondaryConstructor]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // `isPublic` is the compiler's: a local function is never public, whatever its modifiers.
        if is_composable(f, n) && is_preview(f, n) && is_public(f, n) {
            report_at_name(f, n, out, COMPOSABLES_PREVIEW_SHOULD_NOT_BE_PUBLIC.to_string());
        }
    }
}

/// psiUtil's `KtModifierListOwner.isPublic`: not local, and no visibility keyword or `public`.
fn is_public(f: &KtFile, decl: u32) -> bool {
    !is_local_declaration(f, decl) && matches!(visibility(f, decl), None | Some(Soft::Public))
}

/// `KtPsiUtil.isLocal(declaration)` for a function or constructor: whether
/// `getEnclosingElementForLocalDeclaration` finds an enclosing block, parameter, value argument,
/// initializer, or a top-level or member declaration around it. As `compose_common`'s
/// `is_local_declaration`, but for an enum entry's arguments: in PSI they sit in the entry's
/// `KtInitializerList > KtSuperTypeCallEntry`, whose class (the entry) encloses what is
/// declared in them; here the `ValueArgumentList` is the entry's direct child.
fn is_local_declaration(f: &KtFile, decl: u32) -> bool {
    let tree = f.tree;
    let parent_kind = |n: u32| tree.parent_of(n).map(|p| tree.k(p));
    // `isNonLocalCallable`: a property or function that is not itself local.
    let non_local_callable = match tree.k(decl) {
        K::Property | K::Fun => !is_local(f, decl),
        K::PrimaryConstructor | K::SecondaryConstructor => true,
        _ => false,
    };
    let member_of_object_expression = |n: u32| {
        let Some(body) = tree.parent_of(n).filter(|&b| tree.k(b) == K::ClassBody) else { return false };
        let Some(obj) = tree.parent_of(body).filter(|&o| tree.k(o) == K::ObjectDeclaration) else { return false };
        parent_kind(obj) == Some(K::ObjectLiteral)
    };
    let mut cur = tree.parent_of(decl);
    while let Some(c) = cur {
        let parent = tree.parent_of(c);
        let pk = parent.map(|p| tree.k(p));
        if tree.k(c) == K::File || pk == Some(K::Script) {
            return false;
        }
        match tree.k(c) {
            K::ClassInitializer => return true,
            K::Property | K::Fun | K::PrimaryConstructor | K::SecondaryConstructor | K::FunctionLiteral => {
                if pk == Some(K::File) || (pk == Some(K::ClassBody) && !member_of_object_expression(c)) {
                    return true;
                }
                if pk == Some(K::Block) && parent.and_then(|b| tree.parent_of(b)).map(|s| tree.k(s)) == Some(K::Script) {
                    return true;
                }
            }
            K::ValueParameter => return true,
            K::ValueArgument | K::LambdaArgument if !non_local_callable => return true,
            K::Block if !non_local_callable || pk != Some(K::FunctionLiteral) => return true,
            // PSI's `KtSuperTypeCallEntry` of an enum entry: the entry is a class that is not an
            // object literal's.
            K::ValueArgumentList if pk == Some(K::EnumEntry) => return true,
            K::DelegatedSuperTypeEntry | K::SuperTypeCallEntry => {
                if let Some(grand) = parent.and_then(|p| tree.parent_of(p)) {
                    if matches!(tree.k(grand), K::Class | K::ObjectDeclaration | K::EnumEntry) && parent_kind(grand) != Some(K::ObjectLiteral) {
                        return true;
                    }
                }
            }
            _ => {}
        }
        cur = parent;
    }
    false
}
