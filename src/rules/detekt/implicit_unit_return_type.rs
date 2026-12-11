//! detekt `ImplicitUnitReturnType` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/ImplicitUnitReturnType.kt
//! Default options: {"allowExplicitReturnType": true}
//!
//! A rule of the second pass. detekt visits every named function that is not local and is
//! public API (the compiler's `isPublicApi`: its effective visibility is public or protected, or
//! it is `@PublishedApi`), skips it when it declares its return type (with
//! `allowExplicitReturnType`, the default) or its body is the text `Unit`, and reports its name
//! when it has an expression body whose type is `Unit`, nullable or not.
//!
//! Public API is read from the modifiers of the function and of every class around it: a
//! `private` or `internal` one, an object literal, an enum entry's body or a local class makes
//! it not public. An `override` without a visibility modifier has the visibility of what it
//! overrides; where the project declares an `internal` function of that name, the rule cannot
//! tell, and is silent. The body's type is the resolver's, and unknown is silence.

use crate::rules::prelude::*;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::Ty;
use crate::sem::Sem;
use std::collections::HashSet;
use std::sync::OnceLock;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ImplicitUnitReturnType",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule {
    allow_explicit_return_type: bool,
    /// The names of the project's `internal` member functions, worked out when first asked.
    internal_members: OnceLock<HashSet<Box<str>>>,
}

/// The visibility a declaration's modifiers give it: `Some(false)` for private or internal
/// (and not `@PublishedApi`), `Some(true)` for public or protected, `None` for none written.
fn written_public(f: &KtFile, decl: u32) -> Option<bool> {
    if f.has_modifier(decl, Soft::Private) {
        return Some(false);
    }
    if f.has_modifier(decl, Soft::Internal) {
        return Some(f.has_annotation(decl, &[b"PublishedApi", b"kotlin.PublishedApi"]));
    }
    if f.has_modifier(decl, Soft::Public) || f.has_modifier(decl, Soft::Protected) {
        return Some(true);
    }
    None
}

impl Rule {
    /// `isPublicApi(function.symbol)`, or `None` when it cannot be told.
    fn is_public_api(&self, cx: &Sem, fun: u32) -> Option<bool> {
        let f = cx.f;
        match written_public(f, fun) {
            Some(false) => return Some(false),
            Some(true) => {}
            None => {
                if is_override(f, fun) {
                    let name = f.name(fun).map(crate::sem::name_str).unwrap_or("");
                    if self.internal_members.get_or_init(|| internal_members(cx)).contains(name) {
                        return None;
                    }
                }
            }
        }
        let mut n = fun;
        while let Some(p) = f.tree.parent_of(n) {
            match f.tree.k(p) {
                K::File => return Some(true),
                K::ClassBody => {}
                K::Class | K::ObjectDeclaration | K::CompanionBlock => {
                    if written_public(f, p) == Some(false) {
                        return Some(false);
                    }
                }
                // An object literal, an enum entry's body, anything local.
                _ => return Some(false),
            }
            n = p;
        }
        Some(true)
    }
}

/// The names of the project's member functions that are `internal`.
fn internal_members(cx: &Sem) -> HashSet<Box<str>> {
    let mut out = HashSet::new();
    for fs in &cx.w.files {
        for d in &fs.decls {
            if d.kind == DeclKind::Fun && d.flags & flag::INTERNAL != 0 {
                out.insert(d.name.clone());
            }
        }
    }
    out
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_explicit_return_type = cfg.bool("allowExplicitReturnType", true);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        // `isLocal`: anything but a top-level or member function.
        if !f.tree.parent_of(n).is_some_and(|p| matches!(f.tree.k(p), K::File | K::ClassBody)) {
            return;
        }
        // An anonymous function is not a `KtNamedFunction` with a name.
        let Some(name) = f.name(n) else { return };
        if self.allow_explicit_return_type && return_type(f, n).is_some() {
            return;
        }
        if body_block(f, n).is_some() {
            return;
        }
        let Some(body) = body_expression(f, n) else { return };
        if f.text(body) == b"Unit" {
            return;
        }
        if self.is_public_api(cx, n) != Some(true) {
            return;
        }
        // `isUnitType` does not look at nullability: `x?.let { println(it) }` is `Unit` to it.
        let is_unit = matches!(cx.type_of(body), Ty::Class { ref fq, .. } if &**fq == "kotlin.Unit");
        if !is_unit {
            return;
        }
        let name = crate::sem::name_str(name);
        let mut msg = format!("'{name}' has the implicit return type `Unit`. Prefer using a block statement");
        if self.allow_explicit_return_type {
            msg.push_str(" or specify the return type explicitly");
        }
        msg.push('.');
        out.name(f, n, msg);
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;

    #[test]
    fn default_ignore_annotated_skips_test_functions() {
        // A typed rule: `Unit` is kotlin-stdlib's.
        let test = "default_ignore_annotated_skips_test_functions";
        if crate::test_support::classpath_file(test).is_none() {
            return;
        }
        let cp = crate::test_support::classpath_entries();
        let dir = std::env::temp_dir().join(format!("greenlight-implicit-unit-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let src = "package demo\nannotation class Test\nfun unitFn(): Unit {}\n@Test fun annotated() = unitFn()\nfun plain() = unitFn()\n";
        std::fs::write(dir.join("T.kt"), src).unwrap();

        let mut cfg = Config::new(dir.clone());
        cfg.lint_enabled = false;
        cfg.classpath = cp.clone();
        cfg.classpath_given = true;
        cfg.ktlint_enabled = false;
        cfg.detekt_all_rules = true;
        cfg.only = vec!["ImplicitUnitReturnType".into()];
        let run = Engine::new(cfg).run();
        let lines: Vec<u32> = run.findings.iter().map(|f| f.line).collect();
        assert_eq!(lines, vec![5], "expected only plain() on line 5, got {:?}", run.findings);

        // Explicit empty ignoreAnnotated disables the default ['Test'] exclusion.
        let mut cfg2 = Config::new(dir.clone());
        cfg2.lint_enabled = false;
        cfg2.classpath = cp.clone();
        cfg2.classpath_given = true;
        cfg2.ktlint_enabled = false;
        cfg2.detekt = crate::yaml::parse("potential-bugs:\n  ImplicitUnitReturnType:\n    active: true\n    ignoreAnnotated: []\n");
        cfg2.only = vec!["ImplicitUnitReturnType".into()];
        let run2 = Engine::new(cfg2).run();
        let lines2: Vec<u32> = run2.findings.iter().map(|f| f.line).collect();
        assert_eq!(lines2, vec![4, 5], "expected both annotated() and plain(), got {:?}", run2.findings);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
