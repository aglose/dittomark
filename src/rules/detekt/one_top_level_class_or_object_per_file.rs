//! detekt `OneTopLevelClassOrObjectPerFile` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/OneTopLevelClassOrObjectPerFile.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "OneTopLevelClassOrObjectPerFile",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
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

    fn file(&self, f: &KtFile, out: &mut Sink) {
        // `file.declarations.filterIsInstance<KtClassOrObject>()`. A script's declarations are
        // inside its `KtScript`, so a `.kts` file has none.
        if f.path.ends_with(".kts") {
            return;
        }
        let tree = f.tree;
        let mut count = 0usize;
        let mut second = None;
        for c in tree.children(0) {
            if matches!(tree.k(c), K::Class | K::ObjectDeclaration) {
                count += 1;
                if count == 2 {
                    second = Some(c);
                }
            }
        }
        if let Some(second) = second {
            let msg = format!("The file contains {count} top-level type declarations. Each file may contain only one top-level type declaration.");
            // `Entity.atName`: the name, or for a declaration without one, where the compiler's
            // tree says it starts.
            match f.name_node(second) {
                Some(_) => out.name(f, second, msg),
                None => out.at(second, psi_start(f, second), msg),
            }
        }
    }
}
