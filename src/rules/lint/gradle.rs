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
//! as text, other parts as `${source}`; a `+` chain counts only when lint types it `String` (dittomark
//! knows that when it starts with a string template or `x.toString()`), and `platform(…)`,
//! `testFixtures(…)`, `enforcedPlatform(…)` are looked into. Which message lint gives, if any,
//! depends on what the catalog already holds (`createMoveToTomlFix`): dittomark reports only
//! coordinates whose group or name is an expression (`${…}`), which no catalog entry matches,
//! and with no version variable named (`getVersionVariable`) and no `$` version (resolved through
//! the build model): those get "Use version catalog instead". A literal coordinate
//! (`"g:n:1.0"`) needs the catalog's contents and is not reported (dittomark's `Project` does not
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

pub static ISSUES: &[&RuleMeta] = &[
    &USE_TOML_INSTEAD,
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

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[
    ("AccidentalOctal", "not ported: a Kotlin script cannot write an octal literal; Groovy scripts are not parsed"),
    ("AndroidGradlePluginVersion", "needs the latest Android Gradle Plugin versions (network or lint's bundled data)"),
    ("BomWithoutPlatform", "needs to know which artifacts are BOMs (the Maven repositories)"),
    ("GradleCompatible", "needs the resolved dependency graph (versions of every artifact)"),
    ("CoreLibDesugaringV1", "needs the resolved desugar_jdk_libs version and the compile SDK"),
    ("GradleDependency", "needs the latest versions of the dependencies (network, Maven metadata)"),
    ("GradleDeprecatedConfiguration", "needs the Android Gradle Plugin version of the build"),
    ("OutdatedLibrary", "needs the Google Play SDK Index"),
    ("DevModeObsolete", "lint reports it only outside a Gradle run (in the IDE): `./gradlew lint` never does"),
    ("DuplicatePlatformClasses", "needs the resolved dependency graph"),
    ("EditedTargetSdkVersion", "needs lint's record of the previous targetSdkVersion"),
    ("ExpiredTargetSdkVersion", "needs the date and Google Play's current target API requirements"),
    ("ExpiringTargetSdkVersion", "needs the date and Google Play's current target API requirements"),
    ("GradleGetter", "Groovy scripts only (not parsed by dittomark)"),
    ("GradlePluginVersion", "needs the Android Gradle Plugin version of the build"),
    ("GradleIdeError", "needs the IDE's Gradle sync model"),
    ("KaptUsageInsteadOfKsp", "needs to know which annotation processors support KSP (lint's bundled data) per resolved dependency"),
    ("KtxExtensionAvailable", "needs the resolved dependency graph and the KTX artifacts' versions"),
    ("LifecycleAnnotationProcessorWithJava8", "needs the module's Java language level from the build model"),
    ("SimilarGradleDependency", "needs the resolved versions of every dependency"),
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
        // A version with `$` is resolved through the build model: not known to dittomark.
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
        if !p.has_version_catalog {
            return;
        }
        // Not the root's script or a JVM module's, which lint does not analyse. The engine drops
        // those when some module names an Android plugin; with convention plugins only, none does.
        let android_scripts: Vec<u32> = p.own(ANDROID_SCRIPT).iter().map(|f| f.file).collect();
        for fact in p.own(DEPENDENCY) {
            let plugin = || p.module_info.get(p.module(fact.file) as usize).is_some_and(|m| m.plugins.iter().any(|id| id.starts_with("com.android.")));
            if android_scripts.contains(&fact.file) || plugin() {
                out.report(&USE_TOML_INSTEAD, fact, "Use version catalog instead");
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
/// lint gets, `Some(None)` none (lint tries other forms), `None` dittomark cannot tell.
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
    // `a + b + …` of type `String`: dittomark knows the type when the leftmost operand is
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
/// other part as `${source}` when it is no constant. `false` where dittomark cannot tell whether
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
