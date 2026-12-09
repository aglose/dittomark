//! lint's `MissingResourcesPropertiesDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingResourcesPropertiesDetector.kt`.
//! Issues:
//! - MissingResourcesProperties: Missing resources.properties file (gradle)
//!
//! `generateLocaleConfig = true` in a build script (any `checkDslPropertyAssignment` whose
//! property is `generateLocaleConfig` and whose value's text is `true`, whatever block it is in;
//! see `wrong_gradle_method::dsl`) of a module that is not a library, when none of the module's
//! resource folders holds a `resources.properties`. Reported at the property (for
//! `androidResources.generateLocaleConfig = true`, the whole target).
//!
//! The resource folders are the analysed variant's: greenlight looks in `src/main/res` and
//! `src/debug/res` (the debug variant `./gradlew lint` analyses, without product flavors or
//! `res.srcDirs` changes, which greenlight does not read). Not a library: the module's kind from the
//! plugins its `build.gradle.kts` applies; a module whose kind comes from a convention plugin is
//! left out.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MISSING_RESOURCES_PROPERTIES: RuleMeta = RuleMeta {
    id: "MissingResourcesProperties",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_RESOURCES_PROPERTIES];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// `generateLocaleConfig = true` in a module without `resources.properties`, at the property.
const MISSING: u16 = 1;

/// The source sets whose `res` folders lint's debug variant has, without product flavors.
const SOURCE_SETS: &[&str] = &["main", "debug"];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::Binary, K::Call]
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !dsl::is_lint_build_script(f.path) || dsl::assigned_name(f, n) != Some(b"generateLocaleConfig") {
            return;
        }
        let Some(a) = dsl::assignment(f, n) else { return };
        if a.property != b"generateLocaleConfig" || a.value != b"true" {
            return;
        }
        // `context.project.resourceFolders.none { File(it, "resources.properties").exists() }`
        let dir = f.path.rfind('/').map(|i| &f.path[..i]).unwrap_or("");
        let mut base = std::path::PathBuf::from(f.root);
        if !dir.is_empty() {
            base.push(dir);
        }
        if SOURCE_SETS.iter().any(|set| base.join("src").join(set).join("res/resources.properties").is_file()) {
            return;
        }
        out.fact(MISSING, a.property_node, f.span(a.property_node).0, b"", b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(MISSING) {
            if dsl::is_application(p, fact.file) {
                out.report(&MISSING_RESOURCES_PROPERTIES, fact, "Missing resources.properties file");
            }
        }
    }
}

use super::wrong_gradle_method::dsl;
