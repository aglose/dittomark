//! lint's `GradleDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/GradleDetector.kt`.
//! Issues:
//! - AccidentalOctal: Accidental Octal (gradle)
//! - AndroidGradlePluginVersion: Obsolete Android Gradle Plugin Version (gradle)
//! - AnnotationProcessorOnCompilePath: Annotation Processor on Compile Classpath (gradle)
//! - BomWithoutPlatform: Using a BOM without platform call (gradle)
//! - UseOfBundledGooglePlayServices: Use of bundled version of Google Play services (gradle)
//! - ChromeOsAbiSupport: Missing ABI Support for ChromeOS (gradle)
//! - GradleCompatible: Incompatible Gradle Versions (gradle)
//! - CoreLibDesugaringV1: Android 15 requires desugar_jdk_libs 2.+ (gradle)
//! - DataBindingWithoutKapt: Data Binding without Annotation Processing (gradle)
//! - GradleDependency: Obsolete Gradle Dependency (gradle)
//! - GradleDeprecated: Deprecated Gradle Construct (gradle)
//! - GradleDeprecatedConfiguration: Deprecated Gradle Configuration (gradle)
//! - OutdatedLibrary: Outdated Library (gradle)
//! - DevModeObsolete: Dev Mode Obsolete (gradle)
//! - DuplicatePlatformClasses: Duplicate Platform Classes (gradle)
//! - EditedTargetSdkVersion: Manually Edited TargetSdkVersion (gradle)
//! - ExpiredTargetSdkVersion: TargetSdkVersion No Longer Supported (gradle)
//! - ExpiringTargetSdkVersion: TargetSdkVersion Soon Expiring (gradle)
//! - GradleGetter: Gradle Implicit Getter Call (gradle)
//! - GradlePluginVersion: Incompatible Android Gradle Plugin (gradle)
//! - HighAppVersionCode: VersionCode too high (gradle)
//! - GradleIdeError: Gradle IDE Support Issues (gradle)
//! - InstantAppDeprecation: Instant App Deprecation (gradle)
//! - JavaPluginLanguageLevel: No Explicit Java Language Level Given (gradle)
//! - JcenterRepositoryObsolete: JCenter Maven repository is read-only (gradle)
//! - KaptUsageInsteadOfKsp: Kapt usage should be replaced with KSP (gradle)
//! - KtxExtensionAvailable: KTX Extension Available (gradle)
//! - LifecycleAnnotationProcessorWithJava8: Lifecycle Annotation Processor with Java 8 Compile Option (gradle)
//! - MinSdkTooLow: API Version Too Low (gradle, off by default)
//! - SimilarGradleDependency: Multiple Versions Gradle Dependency (gradle)
//! - NotInterpolated: Incorrect Interpolation (gradle)
//! - GradlePath: Gradle Path Issues (gradle)
//! - PlaySdkIndexDeprecated: Library is marked as deprecated in SDK Index (gradle)
//! - PlaySdkIndexGenericIssues: Library has issues in SDK Index (gradle)
//! - PlaySdkIndexNonCompliant: Library has policy issues in SDK Index (gradle)
//! - PlaySdkIndexVulnerability: Library has vulnerability issues in SDK Index (gradle)
//! - GradleDynamicVersion: Gradle Dynamic Version (gradle)
//! - NewerVersionAvailable: Newer Library Versions Available (gradle)
//! - R8GradualApi: R8 Gradual API can be used only with experimental flag (gradle)
//! - RiskyLibrary: Libraries with Privacy or Security Risks (gradle)
//! - StringShouldBeInt: String should be int (gradle)
//! - UseTomlInstead: Use TOML Version Catalog Instead (gradle)
//! - OldTargetApi: Target SDK attribute is not targeting latest version (gradle)
//!
//! Ported: the checks of `dsl.rs` (one walk of each module's `build.gradle.kts`, see there), and
//! `UseTomlInstead` for the build scripts of Android modules (`build.gradle.kts` that applies an
//! Android plugin or has `android { }`; Groovy scripts are not parsed, and lint does not visit
//! other `*.gradle.kts` scripts), as lint's
//! `UastGradleVisitor` feeds `checkDslPropertyAssignment`: a call with one unnamed, non-lambda
//! argument that is a statement of a `dependencies { }` block (or `implementation(…)` one block
//! deeper, `constraints { }`), outside `settings.gradle.kts`, in a project with a version catalog.
//! The dependency string is rendered as `GradleContext.getStringLiteralValue` does: literal parts
//! as text, other parts as `${source}`; a `+` chain counts only when lint types it `String` (greenlight
//! knows that when it starts with a string template or `x.toString()`), and `platform(…)`,
//! `testFixtures(…)`, `enforcedPlatform(…)` are looked into. Which message lint gives, if any,
//! depends on what the catalog already holds (`createMoveToTomlFix`): greenlight reports only
//! coordinates whose group or name is an expression (`${…}`), which no catalog entry matches,
//! and with no version variable named (`getVersionVariable`) and no `$` version (resolved through
//! the build model): those get "Use version catalog instead". A literal coordinate
//! (`"g:n:1.0"`) needs the catalog's contents and is not reported (greenlight's `Project` does not
//! expose the catalog's libraries). A `// noinspection UseTomlInstead` comment right before the
//! statement (or one around it) suppresses it, as lint's `isSuppressedWithComment` does.

use crate::rules::prelude::*;

#[path = "gradle_dsl.rs"]
mod dsl;

pub const IMPLEMENTED: bool = true;

pub static USE_TOML_INSTEAD: RuleMeta = RuleMeta {
    id: "UseTomlInstead",
    origin: Origin::Lint,
    set: "Productivity",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static KAPT_USAGE_INSTEAD_OF_KSP: RuleMeta = RuleMeta {
    id: "KaptUsageInsteadOfKsp",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static DUPLICATE_PLATFORM_CLASSES: RuleMeta = RuleMeta {
    id: "DuplicatePlatformClasses",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static GRADLE_COMPATIBLE: RuleMeta = RuleMeta {
    id: "GradleCompatible",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[
    &USE_TOML_INSTEAD,
    &KAPT_USAGE_INSTEAD_OF_KSP,
    &DUPLICATE_PLATFORM_CLASSES,
    &GRADLE_COMPATIBLE,
    &dsl::ANNOTATION_PROCESSOR_ON_COMPILE_PATH,
    &dsl::BUNDLED_GMS,
    &dsl::CHROMEOS_ABI_SUPPORT,
    &dsl::DATA_BINDING_WITHOUT_KAPT,
    &dsl::DEPRECATED,
    &dsl::HIGH_APP_VERSION_CODE,
    &dsl::INSTANT_APP_DEPRECATION,
    &dsl::JAVA_PLUGIN_LANGUAGE_LEVEL,
    &dsl::JCENTER_REPOSITORY_OBSOLETE,
    &dsl::MIN_SDK_TOO_LOW,
    &dsl::PATH,
    &dsl::PLUS,
    &dsl::STRING_INTEGER,
    &dsl::TARGET_NEWER,
];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("AccidentalOctal", "not ported: a Kotlin script cannot write an octal literal; Groovy scripts are not parsed"),
    ("AndroidGradlePluginVersion", "needs the latest Android Gradle Plugin versions (network or lint's bundled data)"),
    ("BomWithoutPlatform", "needs to know which artifacts are BOMs (the Maven repositories)"),
    ("CoreLibDesugaringV1", "absent from Android lint 8.9.0 (tools.lint-checks.jar); needs resolved desugar_jdk_libs version and compileSdk"),
    ("GradleDependency", "needs the latest versions of the dependencies (network, Maven metadata)"),
    ("GradleDeprecatedConfiguration", "needs the Android Gradle Plugin version of the build"),
    ("OutdatedLibrary", "needs the Google Play SDK Index"),
    ("DevModeObsolete", "lint reports it only outside a Gradle run (in the IDE): `./gradlew lint` never does"),
    ("EditedTargetSdkVersion", "needs lint's record of the previous targetSdkVersion"),
    ("ExpiredTargetSdkVersion", "needs the date and Google Play's current target API requirements"),
    ("ExpiringTargetSdkVersion", "needs the date and Google Play's current target API requirements"),
    ("GradleGetter", "Groovy scripts only (not parsed by greenlight)"),
    ("GradlePluginVersion", "needs the Android Gradle Plugin version of the build"),
    ("GradleIdeError", "needs the IDE's Gradle sync model"),
    (
        "KtxExtensionAvailable",
        "requires GoogleMavenRepository.findVersion(group, artifact-ktx, exactVersion) (online Google Maven index or AGP offline snapshot); several listed libraries omit -ktx for newer/older versions",
    ),
    ("LifecycleAnnotationProcessorWithJava8", "needs the module's Java language level from the build model"),
    (
        "SimilarGradleDependency",
        "reports on duplicate entries in TOML version catalogs (gradle/*.versions.toml), which are not in Project::files (no FileKind::Toml)",
    ),
    ("NotInterpolated", "Groovy scripts only (single-quoted strings)"),
    ("PlaySdkIndexDeprecated", "needs the Google Play SDK Index"),
    ("PlaySdkIndexGenericIssues", "needs the Google Play SDK Index"),
    ("PlaySdkIndexNonCompliant", "needs the Google Play SDK Index"),
    ("PlaySdkIndexVulnerability", "needs the Google Play SDK Index"),
    ("NewerVersionAvailable", "needs the latest versions of the dependencies (network)"),
    ("R8GradualApi", "needs the Android Gradle Plugin version and gradle.properties"),
    ("RiskyLibrary", "needs the Google Play SDK Index"),
];

/// A dependency lint would move to the version catalog, at its value.
const DEPENDENCY: u16 = 1;
/// A `targetSdk` in a build script that is not the latest (`OldTargetApi`), unless the module is a
/// Wear one.
const SCRIPT_TARGET: u16 = 2;
/// The same, at a manifest's `android:targetSdkVersion`.
const MANIFEST_TARGET: u16 = 3;
/// A manifest declares `uses-feature android.hardware.type.watch`.
const WATCH: u16 = 4;
/// A build script that itself applies an Android plugin or configures `android { }`.
const ANDROID_SCRIPT: u16 = 5;
/// A declared dependency statement in `dependencies { }`: `a` = configuration (`kapt`, `implementation`, …),
/// `b` = `group:artifact` (when literal/template) or empty, `c` = catalog accessor (`libs.foo.bar`) or empty.
const DECLARED_DEP: u16 = 6;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn gradle_kinds(&self) -> &'static [K] {
        &[K::File, K::Call]
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn elements(&self) -> &'static [&'static str] {
        &["uses-feature"]
    }

    fn attributes(&self) -> &'static [&'static str] {
        &["targetSdkVersion"]
    }

    fn element(&self, f: &XmlFile, e: u32, out: &mut Sink) {
        if f.android(e, b"name").is_some_and(|a| &*f.value(a) == b"android.hardware.type.watch") {
            out.fact(WATCH, e, f.elem(e).start, b"", b"", b"", 0);
        }
    }

    // `visitAttribute`: Integer.parseInt of the value.
    fn attribute(&self, f: &XmlFile, e: u32, a: &Attr, out: &mut Sink) {
        if f.is_android(a) && std::str::from_utf8(&f.value(a)).ok().and_then(|v| v.parse::<i32>().ok()).is_some_and(dsl::not_latest_target) {
            out.fact(MANIFEST_TARGET, e, a.name_start, b"", b"", b"", 0);
        }
    }

    fn gradle_node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        // Lint visits a module's build script only: not `settings.gradle.kts`, nor another
        // `*.gradle.kts` (one applied with `apply(from = …)`, or none at all).
        let name = f.path.rsplit('/').next().unwrap_or(f.path);
        if name != "build.gradle.kts" {
            return;
        }
        let tree = f.tree;
        if tree.k(n) == K::File {
            if dsl::script(f, out) {
                out.fact(ANDROID_SCRIPT, n, 0, b"", b"", b"", 0);
            }
            return;
        }
        let Some(property) = callee_name(f, n) else { return };
        // `UastGradleVisitor.handleMethodCall`: one unnamed argument that is not a lambda, the
        // call a statement of a named block (`isMethodCallInClosure`).
        if tree.child(n, K::LambdaArgument).is_some() {
            return;
        }
        let mut args = value_args(f, n);
        let (Some(arg), None) = (args.next(), args.next()) else { return };
        if is_named_arg(f, arg) {
            return;
        }
        let Some(value) = arg_expression(f, arg) else { return };
        if tree.k(value) == K::Lambda {
            return;
        }
        // An unqualified call: its parents are the named blocks around it.
        if tree.parent_of(n).is_some_and(|p| matches!(tree.k(p), K::DotQualified | K::SafeQualified)) {
            return;
        }
        let Some(block) = statement_of_block(f, n) else { return };
        let Some(parent_call) = block_call(f, block) else { return };
        let parent = callee_name(f, parent_call);
        let parent_parent = parent_call_parent(f, parent_call);
        let in_dependencies = matches!(parent, Some(b"dependencies") | Some(b"declarativeDependencies"))
            || parent_parent.as_deref() == Some(&b"dependencies"[..]) && property == b"implementation";
        if !in_dependencies {
            return;
        }
        // `files(…)` paths are another check.
        if f.text(value).starts_with(b"files") {
            return;
        }
        // Record declared dependency coordinates or catalog accessors for KaptUsageInsteadOfKsp,
        // DuplicatePlatformClasses, and GradleCompatible (wearable `compile` vs `compileOnly`).
        record_declared_dep(f, n, property, value, out);
        // The dependency string as lint renders it, and the node it reports at.
        let (dep, at) = match dependency_string(f, value) {
            Some(Some(d)) => (d, value),
            Some(None) => {
                // `platform(…)`, `testFixtures(…)`, `enforcedPlatform(…)` around one argument.
                let v = deparenthesize(f, value);
                if tree.k(v) != K::Call || !matches!(callee_name(f, v), Some(b"platform") | Some(b"testFixtures") | Some(b"enforcedPlatform")) {
                    return;
                }
                let mut a = value_args(f, v);
                let (Some(inner), None) = (a.next(), a.next()) else { return };
                let Some(inner) = arg_expression(f, inner) else { return };
                match dependency_string(f, inner) {
                    Some(Some(d)) => (d, inner),
                    _ => return,
                }
            }
            None => return,
        };
        let src = f.text(value);
        // `Dependency.parse`: `group:name[:version]`, after an `@extension` is cut off.
        let coord = match dep.iter().rposition(|&b| b == b'@') {
            Some(i) => &dep[..i],
            None => &dep[..],
        };
        let parts: Vec<&[u8]> = coord.split(|&b| b == b':').collect();
        let (group, name, version) = match parts.as_slice() {
            [g, n] => (*g, *n, None),
            [g, n, v] => (*g, *n, Some(*v)),
            _ => return,
        };
        if group.iter().all(|b| b.is_ascii_whitespace()) || dep.contains(&b'+') {
            return;
        }
        // A version with `$` is resolved through the build model: not known to greenlight.
        if let Some(v) = version {
            if v.contains(&b'$') || v.is_empty() {
                return;
            }
        }
        let resolved = version.is_none_or(|v| !contains(src, v));
        if dep.contains(&b'$') && !resolved {
            return;
        }
        // Which message, if any, depends on what the version catalog already has. A coordinate
        // whose group or name is an expression (`${…}`) is in no catalog, and with no version
        // variable named in it lint offers to add it: "Use version catalog instead".
        if !(contains(group, b"${") || contains(name, b"${")) || version_variable(src) {
            return;
        }
        out.fact(DEPENDENCY, n, f.span(at).0, b"", b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn wants_model(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        // lint asks the module's merged manifest whether it is a Wear app: its own manifests and
        // those of the modules it depends on.
        let watch: Vec<u32> = p.own(WATCH).iter().filter(|f| !p.in_test_sources(f.file)).map(|f| p.module(f.file)).collect();
        let is_wear = |module: u32| {
            if watch.is_empty() {
                return false;
            }
            let mut seen = vec![module];
            let mut next = 0;
            while next < seen.len() {
                let m = seen[next];
                next += 1;
                if watch.contains(&m) {
                    return true;
                }
                for &d in p.module_info.get(m as usize).map_or(&[][..], |i| &i.dependencies) {
                    if !seen.contains(&d) {
                        seen.push(d);
                    }
                }
            }
            false
        };
        for fact in p.own(SCRIPT_TARGET).iter().chain(p.own(MANIFEST_TARGET).iter().filter(|f| !p.in_test_sources(f.file))) {
            if !is_wear(p.module(fact.file)) {
                out.report(&dsl::TARGET_NEWER, fact, dsl::NOT_LATEST_MESSAGE);
            }
        }
        // Not the root's script or a JVM module's, which lint does not analyse. The engine drops
        // those when some module names an Android plugin; with convention plugins only, none does.
        let android_scripts: Vec<u32> = p.own(ANDROID_SCRIPT).iter().map(|f| f.file).collect();
        let is_android_script = |file: u32| {
            android_scripts.contains(&file)
                || p.module_info
                    .get(p.module(file) as usize)
                    .is_some_and(|m| m.plugins.iter().any(|id| id.starts_with("com.android.")))
                || p.model.as_deref().is_some_and(|model| {
                    p.modules
                        .get(p.module(file) as usize)
                        .and_then(|dir| model.find_module(dir))
                        .is_some_and(|mm| mm.kind.is_some())
                })
        };
        if p.has_version_catalog {
            for fact in p.own(DEPENDENCY) {
                if is_android_script(fact.file) {
                    out.report(&USE_TOML_INSTEAD, fact, "Use version catalog instead");
                }
            }
        }
        check_kapt_usage(p, out, &is_android_script);
        check_model_dependencies(p, out, &is_android_script);
    }
}

/// `GradleDetector.annotationProcessorsWithKspReplacements` (lint 8.9.0).
const KSP_REPLACEMENTS: &[&str] = &[
    "com.github.bumptech.glide:compiler",
    "androidx.room:room-compiler",
    "com.squareup.moshi:moshi-kotlin-codegen",
    "com.github.liujingxing.rxhttp:rxhttp-compiler",
    "se.ansman.kotshi:compiler",
    "com.linecorp.lich:savedstate-compiler",
    "io.github.amrdeveloper:easyadapter-compiler",
    "com.airbnb:deeplinkdispatch-processor",
    "com.airbnb.android:epoxy-processor",
    "com.airbnb.android:paris-processor",
];

/// `BlockedDependencies.isForbiddenDependency` (lint 8.9.0).
const FORBIDDEN_PLATFORM_DEPS: &[&str] = &[
    "org.apache.httpcomponents:httpclient",
    "xpp3:xpp3",
    "commons-logging:commons-logging",
    "xerces:xmlParserAPIs",
    "org.json:json",
    "org.khronos:opengl-api",
    "com.google.android:android",
];

const KAPT_KSP_MSG: &str =
    "This library supports using KSP instead of kapt, which greatly improves performance. Learn more: https://developer.android.com/studio/build/migrate-to-ksp";

const DUPLICATE_SOLUTIONS: &str =
    "Solutions include finding newer versions or alternative libraries that don't have the same problem (for example, for `httpclient` use `HttpUrlConnection` or `okhttp` instead), or repackaging the library using something like `jarjar`.";

/// Record a `DECLARED_DEP` fact for a dependency call in `dependencies { }`.
fn record_declared_dep(f: &KtFile, call: u32, config: &[u8], value: u32, out: &mut Sink) {
    let v = deparenthesize(f, value);
    if let Some(ga) = extract_group_artifact_from_expr(f, v) {
        out.fact(DECLARED_DEP, call, f.span(call).0, config, &ga, b"", 0);
        return;
    }
    if is_catalog_accessor(f, v) {
        out.fact(DECLARED_DEP, call, f.span(call).0, config, b"", f.text(v), 0);
    }
}

/// Extract `group:artifact` from a string literal or string template whose group and artifact are
/// literal text (the version after the last `:` may be a literal or a template variable).
fn extract_group_artifact_from_expr(f: &KtFile, e: u32) -> Option<Vec<u8>> {
    let tree = f.tree;
    if tree.k(e) != K::StringTemplate || f.text(e).starts_with(b"\"\"\"") || f.text(e).len() <= 2 {
        return None;
    }
    let mut rendered = Vec::new();
    for entry in tree.children(e) {
        match tree.k(entry) {
            K::LiteralStringEntry => rendered.extend_from_slice(f.text(entry)),
            K::EscapeStringEntry => match f.text(entry) {
                b"\\$" => rendered.push(b'$'),
                b"\\\"" => rendered.push(b'"'),
                b"\\\\" => rendered.push(b'\\'),
                b"\\'" => rendered.push(b'\''),
                _ => return None,
            },
            K::ShortTemplateEntry | K::LongTemplateEntry => {
                if f.text(entry).contains(&b':') {
                    return None;
                }
                rendered.extend_from_slice(b"${}");
            }
            _ => return None,
        }
    }
    let coord = match rendered.iter().rposition(|&b| b == b'@') {
        Some(i) => &rendered[..i],
        None => &rendered[..],
    };
    let parts: Vec<&[u8]> = coord.split(|&b| b == b':').collect();
    if parts.len() < 2 {
        return None;
    }
    let (group, artifact) = (parts[0], parts[1]);
    if group.is_empty() || artifact.is_empty() || group.contains(&b'$') || artifact.contains(&b'$') {
        return None;
    }
    let mut ga = Vec::with_capacity(group.len() + 1 + artifact.len());
    ga.extend_from_slice(group);
    ga.push(b':');
    ga.extend_from_slice(artifact);
    Some(ga)
}

/// Whether `e` is a plain dotted identifier chain like `libs.androidx.room.compiler`.
fn is_catalog_accessor(f: &KtFile, mut e: u32) -> bool {
    let tree = f.tree;
    if tree.k(e) != K::DotQualified {
        return false;
    }
    while tree.k(e) == K::DotQualified {
        let Some((lhs, rhs)) = qualified_parts(f, e) else { return false };
        if tree.k(rhs) != K::NameRef {
            return false;
        }
        e = lhs;
    }
    tree.k(e) == K::NameRef
}

/// Resolve a `DECLARED_DEP` fact to `group:artifact` (from literal string or version catalog).
fn resolve_declared_ga<'a>(p: &'a Project, fact: &'a Fact) -> Option<std::borrow::Cow<'a, str>> {
    let direct = p.str(fact.b);
    if !direct.is_empty() {
        return Some(std::borrow::Cow::Borrowed(direct));
    }
    let accessor = p.str(fact.c);
    let (cat_name, alias) = accessor.split_once('.')?;
    let cat = p.version_catalogs().iter().find(|c| c.name == cat_name)?;
    let lib = cat.library(alias)?;
    Some(std::borrow::Cow::Owned(format!("{}:{}", lib.group, lib.name)))
}

/// `GradleDetector.checkKaptUsage`: flags `kapt(...)` dependencies in `KSP_REPLACEMENTS`.
fn check_kapt_usage(p: &Project, out: &mut ProjectSink, is_android_script: &dyn Fn(u32) -> bool) {
    if !out.is_enabled(&KAPT_USAGE_INSTEAD_OF_KSP) {
        return;
    }
    for fact in p.own(DECLARED_DEP) {
        if p.s(fact.a) != b"kapt" || !is_android_script(fact.file) {
            continue;
        }
        let Some(ga) = resolve_declared_ga(p, fact) else { continue };
        if KSP_REPLACEMENTS.contains(&ga.as_ref()) {
            out.report(&KAPT_USAGE_INSTEAD_OF_KSP, fact, KAPT_KSP_MSG);
        }
    }
}

/// Model-backed Gradle dependency checks: `DuplicatePlatformClasses` and `GradleCompatible`.
fn check_model_dependencies(p: &Project, out: &mut ProjectSink, is_android_script: &dyn Fn(u32) -> bool) {
    let Some(model) = p.model.as_deref() else { return };

    // 1. DuplicatePlatformClasses: direct forbidden dependencies in `build.gradle.kts` confirmed
    //    on the module's non-test compile classpath when `minSdk < 23 || usesLegacyHttpLibrary`.
    if out.is_enabled(&DUPLICATE_PLATFORM_CLASSES) {
        for fact in p.own(DECLARED_DEP) {
            if !is_android_script(fact.file) {
                continue;
            }
            let cfg = p.str(fact.a);
            if cfg.to_ascii_lowercase().contains("test") {
                continue;
            }
            let Some(ga) = resolve_declared_ga(p, fact) else { continue };
            if !FORBIDDEN_PLATFORM_DEPS.contains(&ga.as_ref()) {
                continue;
            }
            let m = p.module(fact.file);
            let Some(mod_dir) = p.modules.get(m as usize) else { continue };
            let Some(mm) = model.find_module(mod_dir) else { continue };
            // `filterIncident`: mainProject.minSdk < 23 || usesLegacyHttpLibrary(mainProject).
            let uses_legacy_http = mm
                .boot
                .iter()
                .any(|bp| bp.file_name().is_some_and(|n| n == "org.apache.http.legacy.jar"));
            let min_sdk = mm
                .min_sdk
                .or_else(|| p.module_info.get(m as usize).and_then(|mi| mi.min_sdk))
                .or_else(|| p.min_sdk_known.then_some(p.min_sdk));
            if !uses_legacy_http && !min_sdk.is_some_and(|s| s < 23) {
                continue;
            }
            let prefix = format!("{ga}:");
            let on_compile = mm.classpaths.iter().any(|(c, ids)| {
                !c.to_ascii_lowercase().contains("test")
                    && ids.iter().any(|&idx| model.artifacts.get(idx).is_some_and(|a| a.coordinates.starts_with(&prefix)))
            });
            if !on_compile {
                continue;
            }
            let artifact = ga.split_once(':').map_or(ga.as_ref(), |(_, a)| a);
            let msg = format!("`{artifact}` defines classes that conflict with classes now provided by Android. {DUPLICATE_SOLUTIONS}");
            out.report(&DUPLICATE_PLATFORM_CLASSES, fact, msg);
        }
    }

    // 2. GradleCompatible: Play Services/Firebase version consistency and Wearable consistency.
    if !out.is_enabled(&GRADLE_COMPATIBLE) {
        return;
    }

    // 2a. Wearable `com.google.android.wearable:wearable` declared as non-compileOnly (`compile`/`implementation`/`api`).
    for fact in p.own(DECLARED_DEP) {
        if !is_android_script(fact.file) {
            continue;
        }
        let cfg = p.str(fact.a);
        if !matches!(cfg, "compile" | "implementation" | "api") {
            continue;
        }
        let Some(ga) = resolve_declared_ga(p, fact) else { continue };
        if ga.as_ref() != "com.google.android.wearable:wearable" {
            continue;
        }
        let m = p.module(fact.file);
        let Some(mod_dir) = p.modules.get(m as usize) else { continue };
        let Some(mm) = model.find_module(mod_dir) else { continue };
        let has_wearable = mm.classpaths.iter().any(|(c, ids)| {
            !c.to_ascii_lowercase().contains("test")
                && ids
                    .iter()
                    .any(|&idx| model.artifacts.get(idx).is_some_and(|a| a.coordinates.starts_with("com.google.android.wearable:wearable:")))
        });
        if has_wearable {
            out.report(&GRADLE_COMPATIBLE, fact, "This dependency should be marked as `compileOnly`, not `compile`");
        }
    }

    // 2b. Per-module resolved compile classpath checks (`checkConsistentPlayServices` + `checkConsistentWearableLibraries`).
    for (idx, mod_dir) in p.modules.iter().enumerate() {
        let m = idx as u32;
        let Some(mm) = model.find_module(mod_dir) else { continue };
        let Some(gradle_file) = super::media_browser_service_compat_version::find_module_build_file(p, m) else {
            continue;
        };
        if !is_android_script(gradle_file) {
            continue;
        }
        let mut gms_by_ver: std::collections::BTreeMap<&str, Vec<(&str, &str, &str)>> = std::collections::BTreeMap::new();
        let mut support_wearable: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        let mut google_wearable: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();

        for (cfg, ids) in &mm.classpaths {
            if cfg.to_ascii_lowercase().contains("test") {
                continue;
            }
            for &art_idx in ids {
                let Some(art) = model.artifacts.get(art_idx) else { continue };
                let mut parts = art.coordinates.splitn(3, ':');
                let (Some(g), Some(a), Some(v)) = (parts.next(), parts.next(), parts.next()) else { continue };
                if g == "com.google.android.gms" || g == "com.google.firebase" {
                    if !a.starts_with("multidex") && !a.starts_with("renderscript") && !a.starts_with("firebase-jobdispatcher") && a != "support-annotations" {
                        gms_by_ver.entry(v).or_default().push((g, a, v));
                    }
                }
                if a == "wearable" && g == "com.google.android.support" {
                    support_wearable.insert(v);
                }
                if a == "wearable" && g == "com.google.android.wearable" {
                    google_wearable.insert(v);
                }
            }
        }

        let build_src = std::fs::read_to_string(p.root.join(p.path(gradle_file))).ok();

        // Play Services / Firebase version consistency (major < 14).
        if gms_by_ver.len() > 1 {
            let mut versions: Vec<&str> = gms_by_ver.keys().copied().collect();
            versions.sort_by(|a, b| b.cmp(a));
            let second_major = versions[1]
                .split(['.', '-', '+'])
                .next()
                .and_then(|s| s.parse::<u32>().ok());
            if second_major.is_some_and(|maj| maj < 14) {
                let first = gms_by_ver[versions[0]]
                    .iter()
                    .min_by(|x, y| format!("{}:{}:{}", x.0, x.1, x.2).cmp(&format!("{}:{}:{}", y.0, y.1, y.2)))
                    .copied()
                    .unwrap();
                let second = gms_by_ver[versions[1]]
                    .iter()
                    .min_by(|x, y| format!("{}:{}:{}", x.0, x.1, x.2).cmp(&format!("{}:{}:{}", y.0, y.1, y.2)))
                    .copied()
                    .unwrap();
                let first_str = format!("{}:{}:{}", first.0, first.1, first.2);
                let second_str = format!("{}:{}:{}", second.0, second.1, second.2);
                let msg = format!(
                    "All gms/firebase libraries must use the exact same version specification (mixing versions can lead to runtime crashes). Found versions {}. Examples include `{first_str}` and `{second_str}`",
                    versions.join(", ")
                );
                let pos = build_src
                    .as_deref()
                    .and_then(|src| super::media_browser_service_compat_version::dependency_location(src, first.0, first.1, first.2));
                match pos {
                    Some((line, col)) => out.report_at(&GRADLE_COMPATIBLE, gradle_file, line, col, msg),
                    None => out.report_file(&GRADLE_COMPATIBLE, gradle_file, msg),
                }
            }
        }

        // Wearable support vs wearable provided library consistency.
        if !support_wearable.is_empty() {
            if google_wearable.is_empty() {
                let v = *support_wearable.iter().next().unwrap();
                let msg = format!(
                    "Project depends on com.google.android.support:wearable:{v}, so it must also depend (as a provided dependency) on com.google.android.wearable:wearable:{v}"
                );
                let pos = build_src
                    .as_deref()
                    .and_then(|src| super::media_browser_service_compat_version::dependency_location(src, "com.google.android.support", "wearable", v));
                match pos {
                    Some((line, col)) => out.report_at(&GRADLE_COMPATIBLE, gradle_file, line, col, msg),
                    None => out.report_file(&GRADLE_COMPATIBLE, gradle_file, msg),
                }
            } else if support_wearable != google_wearable {
                let s_list: Vec<&str> = support_wearable.iter().copied().collect();
                let w_list: Vec<&str> = google_wearable.iter().copied().collect();
                let fmt_list = |l: &[&str]| {
                    if l.len() == 1 {
                        l[0].to_string()
                    } else {
                        format!("[{}]", l.join(", "))
                    }
                };
                let msg = format!(
                    "The wearable libraries for com.google.android.support and com.google.android.wearable must use **exactly** the same versions; found {} and {}",
                    fmt_list(&s_list),
                    fmt_list(&w_list)
                );
                let pos = build_src
                    .as_deref()
                    .and_then(|src| super::media_browser_service_compat_version::dependency_location(src, "com.google.android.support", "wearable", s_list[0]));
                match pos {
                    Some((line, col)) => out.report_at(&GRADLE_COMPATIBLE, gradle_file, line, col, msg),
                    None => out.report_file(&GRADLE_COMPATIBLE, gradle_file, msg),
                }
            }
        }
    }
}

/// Whether lint's `getVersionVariable(value)` names a version variable (which it then looks up in
/// the catalog's `[versions]`).
fn version_variable(value: &[u8]) -> bool {
    if !value.contains(&b'$') {
        return false;
    }
    let strip = |v: &[u8], q: u8| -> Vec<u8> {
        if v.len() >= 2 && v[0] == q && v[v.len() - 1] == q {
            v[1..v.len() - 1].to_vec()
        } else {
            v.to_vec()
        }
    };
    let v = strip(&strip(value, b'\''), b'"');
    let last = match v.iter().rposition(|&b| b == b':') {
        Some(i) => &v[i + 1..],
        None => &v[..],
    };
    let name: &[u8] = if let Some(rest) = last.strip_prefix(b"${") {
        let Some(end) = last.iter().position(|&b| b == b'}') else { return false };
        if end < last.len() - 1 && last[end + 1] != b'@' {
            return false;
        }
        rest.strip_suffix(b"}").unwrap_or(rest)
    } else if let Some(rest) = last.strip_prefix(b"$") {
        rest
    } else {
        return false;
    };
    // Kotlin's `Char.isLetter` on each character.
    std::str::from_utf8(name).is_ok_and(|n| n.chars().all(|c| c.is_alphabetic()))
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    needle.is_empty() || hay.windows(needle.len()).any(|w| w == needle)
}

/// The block a call is a statement of, when it is directly one (`isMethodCallInClosure`).
fn statement_of_block(f: &KtFile, call: u32) -> Option<u32> {
    f.tree.parent_of(call).filter(|&b| f.tree.k(b) == K::Block)
}

/// The call whose lambda a block is the body of (`getSurroundingNamedBlock`).
fn block_call(f: &KtFile, block: u32) -> Option<u32> {
    let tree = f.tree;
    let fl = tree.parent_of(block).filter(|&x| tree.k(x) == K::FunctionLiteral)?;
    let lambda = tree.parent_of(fl).filter(|&x| tree.k(x) == K::Lambda)?;
    let mut a = tree.parent_of(lambda)?;
    while matches!(tree.k(a), K::LambdaArgument | K::ValueArgument | K::ValueArgumentList) {
        a = tree.parent_of(a)?;
    }
    (tree.k(a) == K::Call).then_some(a)
}

/// The second name of lint's parent list for a call in `parent_call`'s block: the receiver of
/// `parent_call` as written (`androidMain` of `androidMain.dependencies { }`), else the name of
/// the block around it.
fn parent_call_parent(f: &KtFile, parent_call: u32) -> Option<Vec<u8>> {
    let tree = f.tree;
    if let Some(q) = tree.parent_of(parent_call).filter(|&q| matches!(tree.k(q), K::DotQualified | K::SafeQualified) && tree.last_child(q) == Some(parent_call)) {
        let mut recv = tree.first_child(q)?;
        // `getPropertyHierarchy`: the last selector of the receiver.
        while matches!(tree.k(recv), K::DotQualified | K::SafeQualified) {
            recv = tree.last_child(recv)?;
        }
        return Some(f.text(recv).to_vec());
    }
    // `getSurroundingNamedBlock` skips binary expressions and calls between.
    let mut x = parent_call;
    while let Some(p) = tree.parent_of(x) {
        if matches!(tree.k(p), K::Binary | K::Call | K::ValueArgument | K::ValueArgumentList | K::LambdaArgument) {
            x = p;
        } else {
            break;
        }
    }
    let block = tree.parent_of(x).filter(|&b| tree.k(b) == K::Block)?;
    let outer = block_call(f, block)?;
    callee_name(f, outer).map(|n| n.to_vec())
}

/// `GradleContext.getStringLiteralValue` for a Kotlin script value: `Some(Some(s))` the string
/// lint gets, `Some(None)` none (lint tries other forms), `None` greenlight cannot tell.
fn dependency_string(f: &KtFile, value: u32) -> Option<Option<Vec<u8>>> {
    let tree = f.tree;
    let text = f.text(value);
    if text.len() <= 2 {
        return Some(None);
    }
    if text.starts_with(b"\"") {
        let mut out = Vec::new();
        return render(f, value, &mut out).then_some(Some(out));
    }
    // `a + b + …` of type `String`: greenlight knows the type when the leftmost operand is
    // `x.toString()`.
    let v = value;
    if tree.k(v) == K::Binary && f.op_kind(v) == T::Plus {
        let mut left = v;
        while tree.k(left) == K::Binary && f.op_kind(left) == T::Plus {
            left = tree.first_child(left)?;
        }
        let is_string = matches!(tree.k(left), K::DotQualified | K::SafeQualified)
            && qualified_parts(f, left).is_some_and(|(_, s)| tree.k(s) == K::Call && callee_name(f, s) == Some(b"toString") && value_args(f, s).next().is_none());
        if !is_string {
            return None;
        }
        let mut out = Vec::new();
        return render(f, v, &mut out).then_some(Some(out));
    }
    Some(None)
}

/// `getKotlinStringLiteralValue` / `appendIntoKotlinString`: literal parts as their text, any
/// other part as `${source}` when it is no constant. `false` where greenlight cannot tell whether
/// lint's constant evaluator would give it a value.
fn render(f: &KtFile, e: u32, out: &mut Vec<u8>) -> bool {
    let tree = f.tree;
    match tree.k(e) {
        K::Binary if f.op_kind(e) == T::Plus => tree.children(e).filter(|&c| tree.k(c) != K::OperationRef).all(|c| render(f, c, out)),
        K::Parenthesized => tree.first_child(e).is_some_and(|c| render(f, c, out)),
        K::StringTemplate => {
            if f.text(e).starts_with(b"\"\"\"") {
                return false;
            }
            for entry in tree.children(e) {
                match tree.k(entry) {
                    K::LiteralStringEntry => out.extend_from_slice(f.text(entry)),
                    K::EscapeStringEntry => {
                        let t = f.text(entry);
                        match t {
                            b"\\$" => out.push(b'$'),
                            b"\\\"" => out.push(b'"'),
                            b"\\\\" => out.push(b'\\'),
                            b"\\'" => out.push(b'\''),
                            _ => return false,
                        }
                    }
                    K::ShortTemplateEntry | K::LongTemplateEntry => {
                        let Some(x) = tree.first_child(entry) else { return false };
                        if !non_constant(f, x) {
                            return false;
                        }
                        out.extend_from_slice(b"${");
                        out.extend_from_slice(f.text(x));
                        out.push(b'}');
                    }
                    _ => return false,
                }
            }
            true
        }
        _ => {
            if !non_constant(f, e) {
                return false;
            }
            out.extend_from_slice(b"${");
            out.extend_from_slice(f.text(e));
            out.push(b'}');
            true
        }
    }
}

/// Whether lint's `ConstantEvaluator.evaluateString` surely gives no value: a call chain with no
/// literal in it, or a name the script declares with an initializer that is no literal.
fn non_constant(f: &KtFile, e: u32) -> bool {
    let tree = f.tree;
    let e = deparenthesize(f, e);
    let literal_inside = tree.descendants(e).chain(std::iter::once(e)).any(|d| {
        matches!(tree.k(d), K::StringTemplate | K::IntConst | K::FloatConst | K::BoolConst | K::CharConst | K::Null)
    });
    match tree.k(e) {
        K::Call => !literal_inside,
        K::DotQualified | K::SafeQualified => !literal_inside && tree.descendants(e).any(|d| tree.k(d) == K::Call),
        K::NameRef => {
            let Some(decl) = super::tile_service_activity::types::resolve_name(f, e, f.text(e)) else { return false };
            if tree.k(decl) != K::Property {
                return false;
            }
            initializer(f, decl).is_some_and(|i| {
                let i = deparenthesize(f, i);
                // A `when` without a subject whose conditions are no constants, or a call: lint's
                // constant evaluator does not evaluate them.
                match tree.k(i) {
                    K::When => tree.children(i).all(|c| tree.k(c) == K::WhenEntry),
                    K::Call | K::DotQualified | K::SafeQualified => non_constant(f, i),
                    _ => false,
                }
            })
        }
        _ => false,
    }
}
