//! lint's `VectorDrawableCompatDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/VectorDrawableCompatDetector.kt`.
//! Issues:
//! - VectorDrawableCompat: Using VectorDrawableCompat (xml-cross)
//!
//! With minSdk < 21, lint notes every drawable file that holds a `<vector>` or
//! `<animated-vector>` together with whether the module sets
//! `vectorDrawables.useSupportLibrary = true`, and then looks at `android:src` and
//! `app:srcCompat` in layouts: `android:src` naming such a drawable in a module that uses the
//! support library's vectors, and `app:srcCompat` naming one in a module that does not, are
//! reported.
//!
//! What greenlight takes from where:
//! - `useSupportLibrary` from the module's `build.gradle.kts`, where `defaultConfig` sets it. A
//!   module without a build script is not a Gradle project and lint says nothing about it
//!   (`buildVariant` is null); a module built by a Groovy script, or whose setting comes from a
//!   convention plugin, is not known to greenlight, and for the Groovy one nothing is said either.
//! - lint finds a drawable by the *name* of the reference alone, whatever its type or package
//!   (`@mipmap/icon`, `@android:drawable/icon` and `?attr/icon` all name the vector `icon`); so
//!   does greenlight.
//! - lint knows only the vectors it has already visited when it reaches the layout: it takes a
//!   module's `res` directories in source-set order (`main` first) and in each the drawable
//!   folders before the layout folders, which is `Project::lint_rank`'s order.
//! - Namespaces by URI (`android:src`, res-auto's `srcCompat`); values as the DOM decodes them.
//!
//! Not ported: vectors that live in another module the layout's module depends on (lint looks in
//! the partial results of other projects of the same lint run, which depends on how the build
//! drives lint), and `useSupportLibrary` set by a product flavor (only `defaultConfig` is read).
//!
//! The fixtures are Gradle modules, checked with lint driven by a hand-written lint model
//! (`lint --lint-model lint-model --variant debug`, run in the fixture's directory), since the
//! check does nothing outside Gradle.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static VECTOR_DRAWABLE_COMPAT: RuleMeta = RuleMeta {
    id: "VectorDrawableCompat",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&VECTOR_DRAWABLE_COMPAT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A drawable file with a vector in it: `a` is the resource's name.
const VECTOR: u16 = 1;
/// `android:src` (`n` = 0) or `app:srcCompat` (`n` = 1) in a layout: `a` is the name referred to.
const USE: u16 = 2;
/// A module's `build.gradle.kts`: `n` is 1 if it sets `vectorDrawables.useSupportLibrary = true`
/// in `defaultConfig`.
const BUILD_SCRIPT: u16 = 3;

pub struct Check {
    /// `beforeCheckRootProject`: with minSdk >= 21 the detector looks at nothing.
    skip: bool,
}

impl Default for Check {
    fn default() -> Check {
        let mut c = Check { skip: false };
        c.configure(&RuleConfig::empty());
        c
    }
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.skip = cfg.min_sdk_known && cfg.min_sdk >= 21;
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Drawable, XmlKind::Layout]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["vector", "animated-vector"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if self.skip || f.kind != XmlKind::Drawable {
            return;
        }
        // Any such element, at any depth, makes the file a vector; one note per file is enough.
        if (0..e).any(|earlier| matches!(f.name(earlier), b"vector" | b"animated-vector")) {
            return;
        }
        // `fileNameToResourceName(context.file.name)`.
        let file_name = f.path.rsplit('/').next().unwrap_or(f.path);
        out.fact(VECTOR, u32::MAX, 0, resource_name(file_name).as_bytes(), b"", b"", 0);
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["src", "srcCompat"]
    }

    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if self.skip || f.kind != XmlKind::Layout {
            return;
        }
        // `android:src` and `srcCompat` in the res-auto namespace, by namespace URI. Without a
        // prefix the DOM's local name is null, and lint's two branches never match it.
        let compat = match (f.dom_local_name(a), f.attr_ns_uri(e, a)) {
            (Some(b"src"), Some(ANDROID_URI)) => false,
            (Some(b"srcCompat"), Some(AUTO_URI)) => true,
            _ => return,
        };
        // `ResourceUrl.parse(attribute.value)`; only the name is used, whatever the type.
        let value = f.value(a);
        let Some(url) = parse_ref(&value) else { return };
        out.fact(USE, e, a.name_start, url.name, b"", b"", compat as u64);
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::File]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if self.skip || !is_build_script(f.path) {
            return;
        }
        out.fact(BUILD_SCRIPT, u32::MAX, 0, b"", b"", b"", uses_support_library_vectors(f, n) as u64);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let uses = p.own(USE);
        let vectors = p.own(VECTOR);
        if uses.is_empty() || vectors.is_empty() {
            return;
        }
        let scripts = p.own(BUILD_SCRIPT);
        for fact in uses {
            let module = p.module(fact.file);
            if module == u32::MAX {
                continue;
            }
            // Match RtlCompat/ConvertToWebp: silent where a Gradle module's minSdk is unknown,
            // and skip where minSdk >= 21.
            let Some(min_sdk) = p
                .module_info
                .get(module as usize)
                .and_then(|i| i.min_sdk)
                .or_else(|| p.min_sdk_known.then_some(p.min_sdk))
            else {
                continue;
            };
            if min_sdk >= 21 {
                continue;
            }
            let dir = p.modules[module as usize].as_str();
            let use_support_library = match p.module_info.get(module as usize).and_then(|i| i.vector_support_lib) {
                Some(v) => v,
                None => {
                    let Some(script) = scripts.iter().find(|s| script_dir(p.path(s.file)) == dir) else { continue };
                    script.n == 1
                }
            };
            let compat = fact.n == 1;
            // Only these two combinations are wrong; skip the search for the others.
            if use_support_library == compat {
                continue;
            }
            // lint knows the vectors it visited before the layout: resource directories go in
            // source-set order, and in each the drawable folders before the layout folders.
            let name = p.s(fact.a);
            let rank = p.lint_rank(fact.file);
            if !vectors.iter().any(|v| p.s(v.a) == name && p.module(v.file) == module && p.lint_rank(v.file) < rank) {
                continue;
            }
            if use_support_library {
                out.report(&VECTOR_DRAWABLE_COMPAT, fact, "When using VectorDrawableCompat, you need to use `app:srcCompat`");
            } else {
                // `modulePath + File.separator + "build.gradle"`: the Gradle path of the module,
                // not its directory, and `build.gradle` whatever the script is called.
                let gradle_path = dir.replace('/', ":");
                out.report(
                    &VECTOR_DRAWABLE_COMPAT,
                    fact,
                    format!("To use VectorDrawableCompat, you need to set `android.defaultConfig.vectorDrawables.useSupportLibrary = true` in `:{gradle_path}/build.gradle`"),
                );
            }
        }
    }
}

use super::vector_path::{is_build_script, script_dir, uses_support_library_vectors};
