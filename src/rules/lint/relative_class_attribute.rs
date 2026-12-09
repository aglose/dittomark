//! lint's `RelativeClassAttributeDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/RelativeClassAttributeDetector.kt`.
//! Issues:
//! - RelativeClassResolution: Relative class names resolve to applicationId, not namespace (xml-local)
//!
//! What this check says depends on three things lint asks the build model: the module's
//! namespace, its application id, and whether it is a library. For a project with no build script,
//! which is what lint's command line reads, the manifest's `package` is both namespace and
//! application id, and `project.properties` says whether it is a library, as for lint. In a Gradle
//! build greenlight reads the namespace and application id off the module's `build.gradle.kts` where
//! they are string literals, and the module's kind from its plugins (`ModuleInfo`); where that
//! leaves the answer open (see `finish`) it reports nothing. Groovy build scripts are not read.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static RELATIVE_CLASS_RESOLUTION: RuleMeta = RuleMeta {
    id: "RelativeClassResolution",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&RELATIVE_CLASS_RESOLUTION];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A relative class name in a resource file: `a` the value.
const RELATIVE: u16 = 1;
/// A manifest's `package` attribute: `a` the package.
const MANIFEST_PACKAGE: u16 = 2;
/// A build script assigns `applicationId`: `a` the value if it is a plain string literal, `n` 1
/// if it is. Or assigns `applicationIdSuffix` (`n` 2).
const APPLICATION_ID: u16 = 3;
/// A build script's `namespace = "…"`: `a` the namespace. Recorded by `note_namespace`, for
/// every check that needs to know a module's namespace.
pub(super) const NAMESPACE: u16 = 0x4e53;

/// The name and the value of an assignment `name = value` (or `a.b.name = value`).
fn assignment<'a>(f: &KtFile<'a>, n: u32) -> Option<(&'a [u8], u32)> {
    if f.op_kind(n) != T::Eq {
        return None;
    }
    let left = f.tree.first_child(n)?;
    let right = f.tree.last_child(n)?;
    let name = match f.tree.k(left) {
        K::NameRef => left,
        K::DotQualified => f.tree.last_child(left).filter(|&s| f.tree.k(s) == K::NameRef)?,
        _ => return None,
    };
    Some((f.text(name), right))
}

/// Whether a Gradle script is a module's build script (and not `settings.gradle.kts` or a script
/// plugin).
fn is_build_script(f: &KtFile) -> bool {
    f.path == "build.gradle.kts" || f.path.ends_with("/build.gradle.kts")
}

/// For a check's `gradle_node` on a `K::Binary`: note the `namespace = "…"` of a module's
/// `build.gradle.kts`, to be read with `module_namespace`.
///
/// This is how greenlight learns what lint gets from the build model as `project.package`. Only a
/// plain string literal is understood; the module of any other build has no known namespace.
pub(super) fn note_namespace(f: &KtFile, n: u32, out: &mut Sink) {
    let Some((name, value)) = assignment(f, n) else { return };
    if name != b"namespace" || !is_build_script(f) {
        return;
    }
    if let Some(ns) = plain_string(f, value) {
        out.fact(NAMESPACE, n, f.span(n).0, ns, b"", b"", 0);
    }
}

/// The namespace the build script of a module declares (the first, if it assigns several), from
/// the running check's `note_namespace` facts.
pub(super) fn module_namespace<'p>(p: &'p Project, module: u32) -> Option<&'p [u8]> {
    p.own(NAMESPACE).iter().find(|fact| p.module(fact.file) == module).map(|fact| p.s(fact.a))
}

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        ALL_XML
    }

    fn attributes(&self) -> &'static [&'static str] {
        // By local name, whatever the namespace: `tools:layoutManager` is reported too.
        &["layout_behavior", "layoutManager", "package"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.kind == XmlKind::Manifest {
            // The package of the project, for a project that has no build script to say it.
            // `root.getAttribute("package")`, used when not empty.
            if f.attr_name(a) == b"package" && f.parent(e).is_none() && !f.value(a).is_empty() {
                out.fact(MANIFEST_PACKAGE, e, a.name_start, &f.value(a), b"", b"", 0);
            }
            return;
        }
        // The DOM's value, references decoded.
        let value = f.value(a);
        if value.first() == Some(&b'.') && f.local(a) != b"package" {
            out.fact(RELATIVE, e, a.name_start, &value, b"", b"", 0);
        }
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        note_namespace(f, n, out);
        let Some((name, value)) = assignment(f, n) else { return };
        if !is_build_script(f) {
            return;
        }
        match name {
            b"applicationId" => match plain_string(f, value) {
                Some(id) => out.fact(APPLICATION_ID, n, f.span(n).0, id, b"", b"", 1),
                None => out.fact(APPLICATION_ID, n, f.span(n).0, b"", b"", b"", 0),
            },
            b"applicationIdSuffix" => out.fact(APPLICATION_ID, n, f.span(n).0, b"", b"", b"", 2),
            _ => {}
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(RELATIVE) {
            let module = p.module(fact.file);
            // lint's `project.package` (the namespace), and whether a relative name breaks
            // (`isLibrary || applicationId != namespace`), which lint asks the build model.
            // Without a namespace lint reports nothing.
            let (namespace, will_crash) = match p.module_info(fact.file) {
                // lint's command-line layout: the root manifest's `package`, which is also the
                // application id; a library if `project.properties` says so.
                None => match p.own(MANIFEST_PACKAGE).iter().find(|f| p.path(f.file) == "AndroidManifest.xml") {
                    Some(f) => (p.s(f.a), p.android_library),
                    None => continue,
                },
                // A Gradle module: the build script's `namespace` (a module without one that
                // greenlight can read is left out). A library always breaks. An app's id is its
                // namespace unless the script assigns one: decided when every assignment is the
                // same string literal and no `applicationIdSuffix` (which may hold for the variant
                // lint analyses or not) is anywhere in the script. A module whose kind greenlight cannot
                // tell (a convention plugin) is left out.
                Some(info) => {
                    let Some(ns) = module_namespace(p, module) else { continue };
                    match info.kind {
                        ModuleKind::Library => (ns, true),
                        ModuleKind::Application => {
                            let ids: Vec<&Fact> = p.own(APPLICATION_ID).iter().filter(|f| p.module(f.file) == module).collect();
                            if ids.iter().any(|f| f.n != 1) {
                                continue;
                            }
                            // Ids that differ (a flavor's own, say) depend on the variant lint
                            // analyses: not decided.
                            if ids.iter().any(|f| p.s(f.a) != p.s(ids[0].a)) {
                                continue;
                            }
                            (ns, ids.iter().any(|f| p.s(f.a) != ns))
                        }
                        ModuleKind::Unknown => continue,
                    }
                }
            };
            let value = p.str(fact.a);
            let namespace = String::from_utf8_lossy(namespace);
            if will_crash {
                let message = format!("Relative class name (`{value}`) will resolve using applicationId at runtime and crash. Use the fully qualified name instead: `{namespace}{value}`");
                out.report(&RELATIVE_CLASS_RESOLUTION, fact, message);
            } else {
                // A refactoring safeguard for apps whose id and namespace match today: a warning.
                let message = format!(
                    "Relative class name (`{value}`) is fragile. If the `applicationId` changes via build flavors or refactoring, this will crash at runtime. Use the fully qualified name instead: `{namespace}{value}`"
                );
                out.report_with(&RELATIVE_CLASS_RESOLUTION, fact, Some(Severity::Warning), message);
            }
        }
    }
}
