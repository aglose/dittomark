//! detekt `RedundantExplicitType` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/RedundantExplicitType.kt
//! Default options: {}

use crate::rules::android::{BUILTIN_CLASSIFIERS, DEFAULT_IMPORTS};
use crate::rules::prelude::*;
use crate::sem::stub::DeclKind;
use crate::sem::ty::{parse_type, TExpr, Ty};
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "RedundantExplicitType",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn is_fq_typealias(cx: &Sem, fq: &str) -> bool {
    if let Some(id) = cx.w.classifier(fq) {
        return cx.w.decl(id).kind == DeclKind::TypeAlias;
    }
    cx.w.has_cp && cx.w.cp.typealias(fq).is_some()
}

/// True if `type_ref` resolves to a `typealias` (has an abbreviation in Kotlin Analysis API),
/// or conservatively true if a star import / ambiguity makes it impossible to tell.
fn is_typealias_or_unknown(cx: &mut Sem, type_ref: u32) -> bool {
    let f = cx.f;
    let TExpr::User { segs, args, .. } = parse_type(f.text_str(type_ref)) else { return true };
    if !args.is_empty() || segs.is_empty() {
        return true;
    }
    let ctx = cx.node_ctx(type_ref);
    let first = segs[0].as_str();
    if segs.len() == 1 && ctx.tparams.iter().any(|t| &**t == first) {
        return false;
    }
    if segs.len() > 1 {
        let fq = segs.join(".");
        return is_fq_typealias(cx, &fq);
    }
    // Local typealiases in the same file before `type_ref`.
    for n in 0..type_ref {
        if f.tree.k(n) == K::TypeAlias && f.name(n).map(crate::sem::name_str) == Some(first) {
            return true;
        }
    }
    // Enclosing classes' nested classifiers.
    for c in &ctx.classes {
        let nested_fq = format!("{c}.{first}");
        if is_fq_typealias(cx, &nested_fq) {
            return true;
        }
    }
    // Explicit import (note: `import A as B` is an import alias, NOT a typealias -> abbreviation == null).
    if let Some(imp) = cx.fs.imports.iter().find(|i| !i.star && &*i.name == first) {
        return is_fq_typealias(cx, &imp.path);
    }
    let same_pkg = if cx.fs.package.is_empty() { first.to_string() } else { format!("{}.{first}", cx.fs.package) };
    if is_fq_typealias(cx, &same_pkg) {
        return true;
    }
    if let Some(&(_, pkg)) = BUILTIN_CLASSIFIERS.iter().find(|(n, _)| *n == first) {
        let fq = format!("{pkg}.{first}");
        return cx.fs.imports.iter().any(|i| i.aliased && &*i.path == fq);
    }
    for imp in cx.fs.imports.iter().filter(|i| i.star) {
        let fq = format!("{}.{first}", imp.path);
        if is_fq_typealias(cx, &fq) {
            return true;
        }
        if !cx.w.has_package(&imp.path) && cx.class(&imp.path).is_none() {
            return true;
        }
    }
    for d in DEFAULT_IMPORTS {
        let fq = format!("{d}.{first}");
        if is_fq_typealias(cx, &fq) {
            return true;
        }
    }
    false
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        if !is_local(f, n) {
            return;
        }
        let Some(type_ref) = declared_type(f, n) else { return };
        let Some(init) = initializer(f, n) else { return };
        if is_typealias_or_unknown(cx, type_ref) {
            return;
        }
        let redundant = match f.tree.k(init) {
            K::BoolConst | K::CharConst | K::IntConst | K::FloatConst => {
                let want_fq = match f.tree.k(init) {
                    K::BoolConst => "kotlin.Boolean",
                    K::CharConst => "kotlin.Char",
                    K::IntConst => {
                        if f.text(init).ends_with(b"L") {
                            "kotlin.Long"
                        } else {
                            "kotlin.Int"
                        }
                    }
                    K::FloatConst => {
                        if matches!(f.text(init).last(), Some(b'f' | b'F')) {
                            "kotlin.Float"
                        } else {
                            "kotlin.Double"
                        }
                    }
                    _ => unreachable!(),
                };
                matches!(cx.type_of_ref(type_ref), Ty::Class { ref fq, ref args, .. } if args.is_empty() && &**fq == want_fq)
            }
            K::StringTemplate => {
                matches!(cx.type_of_ref(type_ref), Ty::Class { ref fq, ref args, .. } if args.is_empty() && &**fq == "kotlin.String")
            }
            K::NameRef => f.text(type_ref) == crate::sem::name_str(f.text(init)).as_bytes(),
            K::Call => f.tree.first_child(init).is_some_and(|callee| f.text(type_ref) == f.text(callee)),
            _ => false,
        };
        if redundant {
            out.name(f, n, "Type does not need to be stated explicitly and can be removed.");
        }
    }
}
