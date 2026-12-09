//! Androidx startup-runtime lint (StartupRuntimeIssueRegistry): the checks that ship inside the library's AAR (its `lint.jar`).
//!
//! Source: androidx `startup/startup-runtime-lint` (`InitializerConstructorDetector`,
//! `EnsureInitializerMetadataDetector`), checked against startup-runtime 1.2.0's `lint.jar`
//! (`lint-args` beside each fixture's `expected.xml`).
//! Issues: EnsureInitializerNoArgConstr, EnsureInitializerMetadata.
//!
//! Both detectors visit the classes that implement `androidx.startup.Initializer`
//! (`applicableSuperClasses`). greenlight takes those that list it among their direct supertypes (by
//! the file's imports, alias included, or fully qualified); a class that implements it through
//! another class (the project's or a library's) is not seen, so not reported. The library's own
//! presence is implied: such a class names it.
//!
//! - EnsureInitializerNoArgConstr: a class (abstract too, not an interface or object) without a
//!   no-argument constructor on the JVM, at the class (`getLocation(javaPsi)`: its PSI start, the
//!   comments the Kotlin parser binds to it included). Kotlin gives one when there is no
//!   constructor, when every parameter of the primary constructor has a default value, or for a
//!   secondary constructor without parameters (or with defaults for all and `@JvmOverloads`);
//!   measured with lint 9.6, a secondary constructor whose parameters all have defaults does not.
//! - EnsureInitializerMetadata: per module (lint's `afterCheckRootProject` in each module's
//!   analysis), every such class or object (interfaces aside) that no `<meta-data>` of the
//!   module's manifests names with the value `androidx.startup` or `@string/androidx_startup`
//!   and no class literal in an initializer's `dependencies()` refers to. greenlight counts a class
//!   literal by its simple name in every class's own parameterless `dependencies()` (a superset of
//!   lint's, so it never reports what lint does not; a clash of simple names hides a finding).
//!
//! lint's `EnsureInitializerMetadataDetector.visitClass` throws when an Initializer class does
//! not declare `dependencies()` itself (`methods.first { … }`: an interface, an abstract class
//! that leaves it out); lint then abandons the file. greenlight reports neither issue in such a file,
//! nor EnsureInitializerMetadata in its module.
//!
//! Java sources are not parsed.

use super::androidx_webkit::qualified_name;
use super::chrome_os_source::type_is_one_of;
use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static ENSURE_INITIALIZER_METADATA: RuleMeta = RuleMeta {
    id: "EnsureInitializerMetadata",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ENSURE_INITIALIZER_NO_ARG_CONSTR: RuleMeta = RuleMeta {
    id: "EnsureInitializerNoArgConstr",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&ENSURE_INITIALIZER_METADATA, &ENSURE_INITIALIZER_NO_ARG_CONSTR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const INITIALIZER: &[&str] = &["androidx.startup.Initializer"];

const METADATA_MSG: &str = "Every Initializer needs to be accompanied by a corresponding <meta-data> entry in the AndroidManifest.xml file.";
const NO_ARG_MSG: &str = "Missing Initializer no-arg constructor";

/// Facts. A `<meta-data>` naming an initializer: `a` its `android:name`.
const META: u16 = 1;
/// A class literal in a `dependencies()`: `a` its simple name.
const LITERAL: u16 = 2;
/// An initializer class or object: `a` its qualified name, `b` its simple name.
const COMPONENT: u16 = 3;
/// An initializer class on which lint's detector throws.
const CRASH: u16 = 4;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["meta-data"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        let value = f.attr_uri(e, ANDROID_URI, b"value").map(|a| f.value(a));
        if !value.is_some_and(|v| v.as_ref() == b"androidx.startup" || v.as_ref() == b"@string/androidx_startup") {
            return;
        }
        // `getAttributeNS` gives "" for a missing attribute.
        let name = f.attr_uri(e, ANDROID_URI, b"name").map(|a| f.value(a));
        out.fact(META, e, f.elem(e).start, name.as_deref().unwrap_or(b""), b"", b"", 0);
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // Class literals in a class's own `dependencies()` without parameters.
        if f.name(n) != Some(b"dependencies".as_slice()) || value_params(f, n).next().is_some() || receiver_type(f, n).is_some() {
            return;
        }
        let Some(body) = f.tree.parent_of(n) else { return };
        if f.tree.k(body) != K::ClassBody {
            return;
        }
        for d in f.tree.descendants(n) {
            if f.tree.k(d) != K::ClassLiteral {
                continue;
            }
            let Some(target) = f.tree.first_child(d) else { continue };
            let text = f.text(target);
            let simple = text.rsplit(|&b| b == b'.').next().unwrap_or(text);
            out.fact(LITERAL, d, f.span(d).0, simple, b"", b"", 0);
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        // Initializers of this file, and whether lint's detector throws on one of them.
        let mut found: Vec<u32> = Vec::new();
        let mut crash = false;
        for n in 0..f.tree.len() {
            if !matches!(f.tree.k(n), K::Class | K::ObjectDeclaration) || !implements_initializer(f, n) {
                continue;
            }
            let declares_dependencies = f.tree.child(n, K::ClassBody).is_some_and(|b| {
                f.tree.children(b).any(|m| {
                    f.tree.k(m) == K::Fun && f.name(m) == Some(b"dependencies".as_slice()) && value_params(f, m).next().is_none() && receiver_type(f, m).is_none()
                })
            });
            if !declares_dependencies {
                crash = true;
                out.fact(CRASH, n, f.span(n).0, b"", b"", b"", 0);
            }
            found.push(n);
        }
        if crash {
            return;
        }
        for n in found {
            let k = f.tree.k(n);
            if k == K::Class && is_interface(f, n) {
                continue;
            }
            let Some(name) = f.name(n) else { continue };
            let fq = qualified_name(f, n);
            if fq.is_empty() {
                continue;
            }
            let start = psi_start(f, n);
            out.fact(COMPONENT, n, start, &fq, name, b"", 0);
            if k == K::Class && !is_enum(f, n) && !f.has_modifier(n, Soft::Expect) {
                if let Some(false) = has_no_arg_constructor(f, n) {
                    out.report(&ENSURE_INITIALIZER_NO_ARG_CONSTR, n, start, NO_ARG_MSG);
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let components = p.own(COMPONENT);
        if components.is_empty() {
            return;
        }
        let mut crashed: Vec<u32> = p.own(CRASH).iter().map(|fact| p.module(fact.file)).collect();
        crashed.sort_unstable();
        crashed.dedup();
        let metas = p.own(META);
        let literals = p.own(LITERAL);
        for c in components {
            let m = p.module(c.file);
            if crashed.binary_search(&m).is_ok() {
                continue;
            }
            let fq = p.s(c.a);
            let simple = p.s(c.b);
            let in_manifest = metas.iter().any(|x| p.module(x.file) == m && p.s(x.a) == fq);
            let reached = literals.iter().any(|x| p.module(x.file) == m && p.s(x.a) == simple);
            if !in_manifest && !reached {
                out.report(&ENSURE_INITIALIZER_METADATA, c, METADATA_MSG);
            }
        }
    }
}

/// Whether a class or object names `androidx.startup.Initializer` among its supertypes.
fn implements_initializer(f: &KtFile, n: u32) -> bool {
    let Some(list) = f.tree.child(n, K::SuperTypeList) else { return false };
    f.tree.children(list).any(|e| f.tree.child(e, K::TypeReference).is_some_and(|t| type_is_one_of(f, t, INITIALIZER)))
}

/// Whether the class has a constructor without parameters on the JVM; `None` where greenlight does
/// not know (a private primary constructor whose parameters all have defaults).
fn has_no_arg_constructor(f: &KtFile, class: u32) -> Option<bool> {
    let primary = f.tree.child(class, K::PrimaryConstructor);
    let body = f.tree.child(class, K::ClassBody);
    let secondaries: Vec<u32> = body.map(|b| f.tree.children(b).filter(|&m| f.tree.k(m) == K::SecondaryConstructor).collect()).unwrap_or_default();
    if primary.is_none() && secondaries.is_empty() {
        return Some(true);
    }
    if let Some(ctor) = primary {
        let mut params = value_params(f, ctor).peekable();
        if params.peek().is_none() {
            return Some(true);
        }
        if params.all(|prm| f.own_token(prm, T::Eq).is_some()) {
            if f.has_modifier(ctor, Soft::Private) {
                return None;
            }
            return Some(true);
        }
    }
    for s in secondaries {
        let mut params = value_params(f, s).peekable();
        if params.peek().is_none() {
            return Some(true);
        }
        if f.has_annotation(s, &[b"JvmOverloads"]) && params.all(|prm| f.own_token(prm, T::Eq).is_some()) {
            return Some(true);
        }
    }
    Some(false)
}
