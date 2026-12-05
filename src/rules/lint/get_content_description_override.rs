//! lint's `GetContentDescriptionOverrideDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GetContentDescriptionOverrideDetector.java`.
//! Issues:
//! - GetContentDescriptionOverride: Overriding getContentDescription() on a View (kotlin-semantic)

use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty;

pub const IMPLEMENTED: bool = true;

pub static GET_CONTENT_DESCRIPTION_OVERRIDE: RuleMeta = RuleMeta {
    id: "GetContentDescriptionOverride",
    origin: Origin::Lint,
    set: "Accessibility",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&GET_CONTENT_DESCRIPTION_OVERRIDE];

pub static UNPORTED: &[(&str, &str)] = &[];

const MSG: &str = "Overriding `getContentDescription()` on a View is not recommended";

#[derive(Default)]
pub struct Check;

fn enclosing_class_fq(cx: &Typed, fun: u32) -> Option<String> {
    let tree = cx.f.tree;
    let mut cur = tree.parent_of(fun);
    while let Some(p) = cur {
        match tree.k(p) {
            K::Class | K::ObjectDeclaration => {
                for fs in &cx.sem.w.files {
                    if fs.file == cx.sem.fs.file {
                        for d in &fs.decls {
                            if d.node == p {
                                return Some(d.fq.to_string());
                            }
                        }
                    }
                }
                return None;
            }
            K::Fun | K::ObjectLiteral => return None,
            _ => cur = tree.parent_of(p),
        }
    }
    None
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn sem_node(&self, cx: &mut Typed, fun: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(name_node) = tree.child(fun, K::Name) else { return };
        if f.text_str(name_node).trim_matches('`') != "getContentDescription" {
            return;
        }
        // Must have zero parameters.
        if let Some(params) = tree.child(fun, K::ValueParameterList) {
            if tree.children(params).any(|c| tree.k(c) == K::ValueParameter) {
                return;
            }
        }
        let Some(cls_fq) = enclosing_class_fq(cx, fun) else { return };
        if cx.sem.lin(&cls_fq).items.iter().any(|t| ty::fq_of(t) == Some("android.view.View")) {
            out.report(&GET_CONTENT_DESCRIPTION_OVERRIDE, name_node, f.span(name_node).0, MSG);
        }
    }
}
