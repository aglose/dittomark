//! Androidx annotation-experimental lint: the checks that ship inside the library's AAR
//! (`ExperimentalIssueRegistry`, annotation-experimental 1.5.1).
//!
//! Source: androidx `annotation/annotation-experimental-lint` (`AnnotationRetentionDetector`,
//! `ExperimentalDetector`).
//! Issues: ExperimentalAnnotationRetention, WrongRequiresOptIn; not ported: UnsafeOptInUsageError,
//! UnsafeOptInUsageWarning.
//!
//! `AnnotationRetentionDetector` visits every annotation. On one that names an opt-in marker
//! meta-annotation (`kotlin.RequiresOptIn`, `androidx.annotation.RequiresOptIn`,
//! `androidx.annotation.experimental.Experimental`; `kotlin.Experimental` is gone from the Kotlin
//! 2 standard library, so nothing resolves to it) it checks the annotated declaration's
//! `kotlin.annotation.Retention`: Kotlin source must say `BINARY` (the default is `RUNTIME`). On
//! `androidx.annotation.RequiresOptIn` in Kotlin it also reports WrongRequiresOptIn. Both at the
//! annotated declaration's name. Java sources are not parsed by dittomark; this is the Kotlin half.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static RETENTION: RuleMeta = RuleMeta {
    id: "ExperimentalAnnotationRetention",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static WRONG_REQUIRES_OPT_IN: RuleMeta = RuleMeta {
    id: "WrongRequiresOptIn",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RETENTION, &WRONG_REQUIRES_OPT_IN];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    (
        "UnsafeOptInUsageError",
        "Kotlin code is only checked against markers meta-annotated with androidx.annotation.RequiresOptIn (kotlin.RequiresOptIn ones are left to the compiler); such markers sit on library declarations (all 96 in HomeSafe are media3's) or in Java, and a Kotlin one is itself WrongRequiresOptIn; and what counts as a use (calls by resolved receiver and overload, declarations by their inferred type, overrides, supertypes) needs resolved types",
    ),
    ("UnsafeOptInUsageWarning", "as UnsafeOptInUsageError: library markers and resolved uses"),
];

const KOTLIN_REQUIRES_OPT_IN: &str = "kotlin.RequiresOptIn";
const JAVA_REQUIRES_OPT_IN: &str = "androidx.annotation.RequiresOptIn";
const JAVA_EXPERIMENTAL: &str = "androidx.annotation.experimental.Experimental";
const RETENTION_FQ: &str = "kotlin.annotation.Retention";
const ANNOTATION_RETENTION: &str = "kotlin.annotation.AnnotationRetention";

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::AnnotationEntry]
    }

    /// `AnnotationChecker.visitAnnotation`: each annotation by itself, so a declaration with two
    /// marker meta-annotations is reported twice, as lint does. Here the usual names; an
    /// annotation used under an import alias is found by `kt_file`.
    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if matches!(last_name(f, n), Some(b"RequiresOptIn" | b"Experimental")) {
            visit_annotation(f, n, out);
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    /// `import kotlin.RequiresOptIn as Marker`: lint goes by what the annotation resolves to, so
    /// `@Marker` counts. Only a file with such an import (next to none) is walked here.
    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            let Some(alias) = i.alias else { continue };
            let alias = unquote(alias);
            if i.star || matches!(alias, b"RequiresOptIn" | b"Experimental") || ![KOTLIN_REQUIRES_OPT_IN, JAVA_REQUIRES_OPT_IN, JAVA_EXPERIMENTAL].iter().any(|fq| fq.as_bytes() == i.path) {
                continue;
            }
            for n in 0..f.tree.len() {
                // `@Marker` itself, not `@a.Marker`.
                if f.tree.k(n) == K::AnnotationEntry && last_name(f, n) == Some(alias) && f.text(f.tree.child(n, K::TypeReference).unwrap_or(n)) == alias {
                    visit_annotation(f, n, out);
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let facts = p.own(FINDING);
        if facts.is_empty() {
            return;
        }
        for fact in facts {
            let pkg = p.s(fact.b);
            let shadowed = p.s(fact.c).split(|&b| b == b',').filter(|n| !n.is_empty()).any(|name| {
                p.declares(name) && p.core(core::CLASS).iter().any(|c| is_member_of(p.s(c.a), pkg, name))
            });
            if shadowed {
                continue;
            }
            if fact.n == WRONG {
                out.report(&WRONG_REQUIRES_OPT_IN, fact, "Experimental annotation should use kotlin.RequiresOptIn");
            } else {
                let actual = p.str(fact.a);
                out.report(&RETENTION, fact, format!("Experimental annotation has {} retention, should use `BINARY`", format_retention(actual)));
            }
        }
    }
}

/// The annotation's checks. The names resolved without an explicit import (`RequiresOptIn`,
/// `Retention`, `AnnotationRetention`) are the standard library's unless the file's own package
/// declares a class of that name in another file, which only the project tells: each finding
/// waits in a fact, with those names, for `finish`.
fn visit_annotation(f: &KtFile, n: u32, out: &mut Sink) {
    let mut names: Vec<u8> = Vec::new();
    let Some(which) = marker_kind(f, n, &mut names) else { return };
    let Some((decl, name_at)) = annotated(f, n) else { return };
    let pkg = package_name(f);
    if which == JAVA_REQUIRES_OPT_IN {
        out.fact(FINDING, decl, name_at, b"", pkg, &names, WRONG);
    }
    // `validateAnnotationRetention`, Kotlin branch.
    let Some(actual) = retention(f, decl, &mut names) else { return };
    if actual != "BINARY" {
        out.fact(FINDING, decl, name_at, actual.as_bytes(), pkg, &names, RETAINED);
    }
}

/// The last name of an annotation entry's type (`RequiresOptIn` in `@kotlin.RequiresOptIn`),
/// without backticks.
fn last_name<'a>(f: &KtFile<'a>, entry: u32) -> Option<&'a [u8]> {
    let ut = f.tree.child(f.tree.child(entry, K::TypeReference)?, K::UserType)?;
    Some(unquote(f.text(f.tree.child(ut, K::NameRef)?)))
}

/// A finding, waiting for `finish`: `a` the retention found (for ExperimentalAnnotationRetention),
/// `b` the file's package, `c` the names resolved without an explicit import, comma-separated;
/// `n` which issue.
const FINDING: u16 = 1;
const WRONG: u64 = 0;
const RETAINED: u64 = 1;

/// Whether `fq` is the top-level `pkg.name` (`name` in the default package).
fn is_member_of(fq: &[u8], pkg: &[u8], name: &[u8]) -> bool {
    if pkg.is_empty() {
        return fq == name;
    }
    fq.len() == pkg.len() + 1 + name.len() && fq.starts_with(pkg) && fq[pkg.len()] == b'.' && fq.ends_with(name)
}

/// Note `name` (a simple name resolved without an explicit import) for `finish`.
fn note(f: &KtFile, name: &[u8], names: &mut Vec<u8>) {
    if imported(f, name).is_none() {
        if !names.is_empty() {
            names.push(b',');
        }
        names.extend_from_slice(name);
    }
}

/// `formatRetention` with Kotlin's default, `RUNTIME`.
fn format_retention(r: &str) -> String {
    if r == "RUNTIME" {
        "default (`RUNTIME`)".to_string()
    } else {
        format!("`{r}`")
    }
}

/// Which of the marker meta-annotations an annotation entry names, if any: `UAnnotation.qualifiedName`,
/// by the file's imports (an alias included) or written out in full.
fn marker_kind(f: &KtFile, entry: u32, names: &mut Vec<u8>) -> Option<&'static str> {
    let ty = f.tree.child(entry, K::TypeReference)?;
    let ut = f.tree.child(ty, K::UserType)?;
    if f.tree.child(ut, K::UserType).is_some() {
        let mut buf = Vec::new();
        qualified_text(f, ut, &mut buf);
        return [KOTLIN_REQUIRES_OPT_IN, JAVA_REQUIRES_OPT_IN, JAVA_EXPERIMENTAL].into_iter().find(|fq| fq.as_bytes() == buf.as_slice());
    }
    let name = unquote(f.text(f.tree.child(ut, K::NameRef)?));
    let kind = [KOTLIN_REQUIRES_OPT_IN, JAVA_REQUIRES_OPT_IN, JAVA_EXPERIMENTAL].into_iter().find(|fq| refers_to_type(f, name, fq))?;
    note(f, name, names);
    Some(kind)
}

/// The annotated declaration of an annotation entry and where lint's `getNameLocation` puts it:
/// the declaration's name. Only declarations whose name location is their name are taken; the
/// marker meta-annotations apply to annotation classes only, and the compiler rejects them
/// elsewhere (constructors, accessors, local functions, lambdas, type aliases: lint's locations
/// for those vary and are not modelled).
fn annotated(f: &KtFile, entry: u32) -> Option<(u32, u32)> {
    let mut list = f.tree.parent_of(entry)?;
    if f.tree.k(list) == K::Annotation {
        list = f.tree.parent_of(list)?;
    }
    if f.tree.k(list) != K::ModifierList {
        return None;
    }
    let decl = f.tree.parent_of(list)?;
    let ok = match f.tree.k(decl) {
        K::Class | K::Property | K::EnumEntry => true,
        K::ObjectDeclaration => !is_companion(f, decl),
        K::Fun => f.tree.parent_of(decl).map_or(false, |p| matches!(f.tree.k(p), K::File | K::ClassBody)),
        K::ValueParameter => {
            // A function's parameter (not a constructor's, not a lambda's).
            let owner = f.tree.parent_of(decl).and_then(|l| f.tree.parent_of(l));
            owner.map_or(false, |o| f.tree.k(o) == K::Fun && f.tree.parent_of(o).map_or(false, |p| matches!(f.tree.k(p), K::File | K::ClassBody)))
        }
        _ => false,
    };
    if !ok {
        return None;
    }
    let name = f.name_node(decl)?;
    Some((decl, f.span(name).0))
}

/// The retention the declaration's first `kotlin.annotation.Retention` names (`getAllAnnotations`:
/// `@[…]` and use-site targets included), `RUNTIME` without one; `None` where only resolving
/// the argument would tell.
fn retention(f: &KtFile, decl: u32, names: &mut Vec<u8>) -> Option<&'static str> {
    let Some(entry) = f.annotations(decl).find(|&a| names_retention(f, a, names)) else { return Some("RUNTIME") };
    let Some(args) = f.tree.child(entry, K::ValueArgumentList) else { return Some("RUNTIME") };
    // `findAttributeValue("value")`: the argument named `value`, else the first positional one;
    // none, the parameter's default (`RUNTIME`).
    let mut arg = None;
    for a in f.tree.children(args) {
        if f.tree.k(a) != K::ValueArgument {
            continue;
        }
        match f.tree.child(a, K::ValueArgumentName) {
            Some(n) if f.text(n) == b"value" => {
                arg = Some(a);
                break;
            }
            Some(_) => {}
            None => {
                if arg.is_none() {
                    arg = Some(a);
                }
            }
        }
    }
    let Some(e) = arg.and_then(|a| arg_expression(f, a)) else { return Some("RUNTIME") };
    match f.tree.k(e) {
        // `AnnotationRetention.X`, `kotlin.annotation.AnnotationRetention.X`: the enum has three
        // entries; any other name resolves to nothing, and lint falls back to the default.
        K::DotQualified => {
            let (recv, sel) = qualified_parts(f, e)?;
            if f.tree.k(sel) != K::NameRef {
                return None;
            }
            let is_enum = match f.tree.k(recv) {
                K::NameRef => {
                    let name = unquote(f.text(recv));
                    note(f, name, names);
                    refers_to_type(f, name, ANNOTATION_RETENTION)
                }
                K::DotQualified => {
                    let mut buf = Vec::new();
                    qualified_text(f, recv, &mut buf) && buf == ANNOTATION_RETENTION.as_bytes()
                }
                _ => false,
            };
            if !is_enum {
                return None;
            }
            Some(entry_name(unquote(f.text(sel))).unwrap_or("RUNTIME"))
        }
        // `BINARY` imported from the enum (by name or `*`). Anything else the name may resolve to
        // (a field of that name, or nothing) only the compiler knows.
        K::NameRef => {
            let name = unquote(f.text(e));
            let entry = entry_name(name)?;
            let fq = format!("{ANNOTATION_RETENTION}.{entry}");
            refers_to(f, name, &fq).then_some(entry)
        }
        _ => None,
    }
}

fn entry_name(name: &[u8]) -> Option<&'static str> {
    match name {
        b"SOURCE" => Some("SOURCE"),
        b"BINARY" => Some("BINARY"),
        b"RUNTIME" => Some("RUNTIME"),
        _ => None,
    }
}

/// Whether an annotation entry is `kotlin.annotation.Retention` (by name, alias or in full).
fn names_retention(f: &KtFile, entry: u32, names: &mut Vec<u8>) -> bool {
    let Some(ut) = f.tree.child(entry, K::TypeReference).and_then(|t| f.tree.child(t, K::UserType)) else { return false };
    if f.tree.child(ut, K::UserType).is_some() {
        let mut buf = Vec::new();
        return qualified_text(f, ut, &mut buf) && buf == RETENTION_FQ.as_bytes();
    }
    let Some(n) = f.tree.child(ut, K::NameRef) else { return false };
    let name = unquote(f.text(n));
    if !refers_to_type(f, name, RETENTION_FQ) {
        return false;
    }
    note(f, name, names);
    true
}

/// The dotted name a nested `UserType` or `DotQualified` of plain names spells, without
/// backticks or white space; false if it is anything else.
fn qualified_text(f: &KtFile, n: u32, buf: &mut Vec<u8>) -> bool {
    match f.tree.k(n) {
        K::NameRef => {
            buf.extend_from_slice(unquote(f.text(n)));
            true
        }
        K::UserType | K::DotQualified => {
            let mut first = true;
            for c in f.tree.children(n) {
                if !matches!(f.tree.k(c), K::NameRef | K::UserType | K::DotQualified) {
                    return false;
                }
                if !first {
                    buf.push(b'.');
                }
                first = false;
                if !qualified_text(f, c, buf) {
                    return false;
                }
            }
            !first
        }
        _ => false,
    }
}

fn unquote(t: &[u8]) -> &[u8] {
    if t.len() >= 2 && t[0] == b'`' {
        &t[1..t.len() - 1]
    } else {
        t
    }
}
