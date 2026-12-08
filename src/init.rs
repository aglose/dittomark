//! `dittomark init`: a starter `dittomark.toml` for a repository that already runs detekt, lint or
//! ktlint, from what the repository already has.
//!
//! It looks for (and only reads; nothing else is written):
//!
//! - detekt's YAML configuration: the files a build script passes to detekt
//!   (`config.setFrom(files("…"))`, `config = files("…")`) first, then by location
//!   (`config/detekt/detekt.yml`, `detekt.yml`, any `*.yml` in `config/detekt/`, `tools/detekt/`,
//!   `detekt/`, …, or beside a detekt baseline); the detekt release the build uses (its version
//!   catalog, or the plugin's `version`), for `[detekt] config-version`; `buildUponDefaultConfig`,
//!   written `false` (detekt's default) when a configuration is found and no script sets it; and
//!   whether a module script applies detekt's Gradle plugin, which checks source sets only (so
//!   `[detekt] include = ["**/src/**"]`); and whether anything runs detekt with type resolution
//!   (a compilation's or a variant's task, `detektMain`, `detektDebug`, `detektMainJvm`, that CI's
//!   configuration, a git hook, a script or a task runner runs, or one of the build's tasks
//!   depends on; or a Detekt task the build gives a classpath), without which `[detekt]
//!   type-resolution = "off"`, as `./gradlew detekt` never runs the rules detekt marks as needing
//!   it;
//! - `lint.xml` files: one in the directory of a module whose script is `build.gradle.kts` (or the
//!   root's, when every module's is) is read without being named, as lint reads it, and so is one a
//!   `build.gradle.kts` names with `lintConfig`; any other (`tools/lint/lint.xml`, or any lint.xml
//!   of a Groovy build, whose scripts dittomark does not read for lint) is written as
//!   `[lint] config`;
//! - whether ktlint runs: a ktlint, kotlinter or spotless-with-ktlint plugin applied to every
//!   module (or `ktlint_*` properties in `.editorconfig`) turns ktlint's rules on; one applied to
//!   some modules only is listed, with the key left commented;
//! - `minSdk`, from the modules' build scripts (a number, or `libs.versions.x.get().toInt()`),
//!   their `AndroidManifest.xml`s, else a version catalog's `minSdk` entry; written only when
//!   they all agree (a global one would apply to every module whose own dittomark cannot read);
//! - detekt, lint and ktlint baselines, told apart by content, for which it prints the
//!   `dittomark baseline --import …` command that takes them over; and dittomark's own (the one a
//!   replaced `dittomark.toml` named, or a file with its header).
//!
//! Every key it writes is one `Config::load` reads, and the file is loaded once written.

use crate::config::Config;
use std::path::Path;

/// What `init` found in a repository. Paths are relative to the root, with `/`.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    /// A Gradle build (`settings.gradle(.kts)` or `build.gradle(.kts)` at the root).
    pub gradle: bool,
    /// The Gradle wrapper `dittomark model` runs (`gradlew`; `gradlew.bat` on Windows).
    pub gradlew: bool,
    /// detekt configuration files, the one to use first.
    pub detekt_configs: Vec<String>,
    /// The configuration files a build script passes to detekt (in its order), and that script.
    pub detekt_named: Option<(Vec<String>, String)>,
    /// The detekt release the build uses, and where that is said.
    pub detekt_version: Option<(String, String)>,
    /// The first module script that applies detekt's Gradle plugin.
    pub detekt_plugin: Option<String>,
    /// What runs detekt with type resolution (`runs :app:detektMain`, `gives every Detekt task a
    /// classpath`), and the file that says so.
    pub detekt_typed: Option<(String, String)>,
    /// `buildUponDefaultConfig` as a build script sets it, and which script.
    pub build_upon_default: Option<(bool, String)>,
    pub lint_xmls: Vec<LintXml>,
    pub editorconfig: bool,
    /// Whether, and where, the build runs ktlint.
    pub ktlint: Ktlint,
    /// Each `minSdk` stated, and where.
    pub min_sdks: Vec<(u32, String)>,
    /// Existing baselines: the tool (`detekt`, `lint`, `ktlint`) and the file.
    pub baselines: Vec<(&'static str, String)>,
    /// dittomark's own baseline, found by its header (or named by the `dittomark.toml` replaced).
    pub dittomark_baseline: Option<String>,
}

/// A `lint.xml` found.
#[derive(Debug, Default, PartialEq)]
pub struct LintXml {
    pub path: String,
    /// Why dittomark reads it without a key, if it does.
    pub read: Option<String>,
    /// Why it is not read: the Groovy scripts that would have it read, when there are some.
    pub groovy: Option<String>,
}

/// Whether the build runs ktlint.
#[derive(Debug, Default, PartialEq)]
pub enum Ktlint {
    /// Nothing says it does.
    #[default]
    No,
    /// On every file: why.
    All(String),
    /// In these module directories only (`.` for the root), and why.
    Some(Vec<String>, String),
    /// The build has a ktlint plugin, but no module script applies it where `init` can see (a
    /// convention plugin may): where it is.
    Unseen(String),
}

/// Directories never looked into.
const SKIP: &[&str] = &["build", "node_modules", "Pods", "DerivedData", "out", "target"];

/// Directories detekt configurations are kept in, besides the root.
const DETEKT_DIRS: &[&str] = &["config/detekt", "tools/detekt", "detekt", "config", "gradle/detekt", "quality/detekt", "code-quality/detekt", "buildscripts/detekt", "build-logic/detekt"];

const DETEKT_IDS: &[&str] = &["io.gitlab.arturbosch.detekt", "dev.detekt"];
const KTLINT_IDS: &[&str] = &["org.jlleitschuh.gradle.ktlint", "org.jmailen.kotlinter"];
const SPOTLESS_IDS: &[&str] = &["com.diffplug.spotless"];

/// Look at the repository at `root`.
pub fn detect(root: &Path) -> Found {
    let mut files = Vec::new();
    walk(root, "", 0, &mut files);
    files.sort();
    let has = |rel: &str| files.iter().any(|f| f == rel);
    let mut found = Found {
        gradle: ["settings.gradle.kts", "settings.gradle", "build.gradle.kts", "build.gradle"].iter().any(|f| has(f)),
        gradlew: has(if cfg!(windows) { "gradlew.bat" } else { "gradlew" }),
        editorconfig: has(".editorconfig"),
        ..Found::default()
    };

    // Build scripts: the modules' (which dittomark reads for lint's options) and build logic's.
    let logic_dirs: Vec<&str> = files
        .iter()
        .filter_map(|f| f.strip_suffix("/settings.gradle.kts").or_else(|| f.strip_suffix("/settings.gradle")))
        .chain(["buildSrc", "build-logic"])
        .collect();
    let in_logic = |f: &str| logic_dirs.iter().any(|d| f.starts_with(&format!("{d}/")));
    let scripts: Vec<(&String, String)> = files
        .iter()
        .filter(|f| f.ends_with(".gradle.kts") || f.ends_with(".gradle"))
        .filter_map(|f| Some((f, strip_line_comments(&std::fs::read_to_string(root.join(f)).ok()?))))
        .collect();
    let is_module_script = |f: &str| (f == "build.gradle.kts" || f == "build.gradle" || f.ends_with("/build.gradle.kts") || f.ends_with("/build.gradle")) && !in_logic(f);
    let module_scripts = || scripts.iter().filter(|(f, _)| is_module_script(f));
    // Each module directory (`` for the root), and whether its script is a Kotlin one, which is
    // the kind dittomark reads for lint's options.
    let mut modules: Vec<(&str, bool)> = Vec::new();
    for (f, _) in module_scripts() {
        let kts = f.ends_with(".kts");
        let dir = script_dir(f);
        match modules.iter_mut().find(|(d, _)| *d == dir) {
            Some(m) => m.1 |= kts,
            None => modules.push((dir, kts)),
        }
    }
    let catalogs = crate::catalog::Catalog::read_all(root);
    let accessors = |ids: &[&str]| -> Vec<String> {
        catalogs.iter().flat_map(|c| c.plugins.iter().filter(|p| ids.contains(&p.id.as_str())).map(move |p| format!("{}.plugins.{}", c.name, p.alias.replace(['-', '_'], ".")))).collect()
    };

    // Baselines.
    for f in files.iter().filter(|f| f.ends_with(".xml") && f.rsplit('/').next().is_some_and(|n| n.contains("baseline"))) {
        if let Some(tool) = baseline_kind(&root.join(f)) {
            found.baselines.push((tool, f.clone()));
        }
    }
    found.dittomark_baseline = files.iter().find(|f| f.ends_with(".txt") && is_dittomark_baseline(&root.join(f))).cloned();

    // detekt: the files the build passes it, then those where they are usually kept.
    found.detekt_named = scripts.iter().find_map(|(f, text)| {
        let named = named_detekt_configs(text, script_dir(f), root);
        (!named.is_empty()).then(|| (named, f.to_string()))
    });
    let mut detekt: Vec<String> = found.detekt_named.iter().flat_map(|(n, _)| n.clone()).collect();
    for name in ["config/detekt/detekt.yml", "config/detekt/detekt.yaml", "detekt.yml", "detekt.yaml", "config/detekt.yml", "detekt-config.yml", "tools/detekt/detekt.yml", "detekt/detekt.yml"] {
        if has(name) && !detekt.iter().any(|d| d == name) {
            detekt.push(name.to_string());
        }
    }
    let baseline_dirs: Vec<&str> = found.baselines.iter().filter(|(t, _)| *t == "detekt").map(|(_, f)| f.rsplit_once('/').map_or("", |(d, _)| d)).collect();
    for f in &files {
        let (dir, name) = f.rsplit_once('/').unwrap_or(("", f));
        let yaml = name.ends_with(".yml") || name.ends_with(".yaml");
        let detekt_dir = DETEKT_DIRS.contains(&dir) && (dir != "config" || name.contains("detekt"));
        let beside_baseline = baseline_dirs.contains(&dir) && name.contains("detekt");
        if yaml && (detekt_dir || beside_baseline || (dir.is_empty() && name.contains("detekt"))) && !detekt.contains(f) && !f.contains('"') {
            detekt.push(f.clone());
        }
    }
    found.detekt_configs = detekt;
    found.detekt_version = detekt_version(&catalogs, &scripts);
    found.build_upon_default = scripts.iter().find_map(|(f, text)| build_upon_default(text).map(|b| (b, f.to_string())));
    let detekt_accessors = accessors(DETEKT_IDS);
    found.detekt_plugin = module_scripts().find(|(_, text)| applies(text, DETEKT_IDS, &detekt_accessors).is_some()).map(|(f, _)| f.to_string());
    let mut logic: Vec<&str> = logic_dirs.clone();
    for (f, text) in scripts.iter().filter(|(f, _)| f.ends_with("settings.gradle.kts") || f.ends_with("settings.gradle")) {
        for (i, _) in text.match_indices("includeBuild") {
            if let Some(d) = quoted(&text[i..]).first() {
                let d = d.trim_start_matches("./").trim_end_matches('/');
                let base = script_dir(f);
                if !d.is_empty() && !d.contains("..") && base.is_empty() {
                    logic.push(d);
                }
            }
        }
    }
    found.detekt_typed = typed_detekt_task(root, &files, &scripts, &logic);

    // lint.xml: read for the modules dittomark reads lint's options of, the build.gradle.kts ones.
    let groovy: Vec<String> = modules.iter().filter(|(_, kts)| !kts).map(|(d, _)| if d.is_empty() { "build.gradle".to_string() } else { format!("{d}/build.gradle") }).collect();
    let kts_module = |dir: &str| modules.iter().any(|(d, kts)| *d == dir && *kts);
    for f in files.iter().filter(|f| *f == "lint.xml" || f.ends_with("/lint.xml")) {
        let dir = f.strip_suffix("lint.xml").unwrap_or("").trim_end_matches('/');
        let named_by = |kts: bool| module_scripts().find(|(s, text)| s.ends_with(".kts") == kts && text.contains("lintConfig") && names_file(text, f)).map(|(s, _)| s.to_string());
        let mut xml = LintXml { path: f.clone(), ..LintXml::default() };
        let root_read = dir.is_empty() && found.gradle && !modules.is_empty();
        if root_read && groovy.is_empty() {
            xml.read = Some("at the root, is read for every module".to_string());
        } else if !dir.is_empty() && kts_module(dir) && !in_logic(f) {
            xml.read = Some("in a module's directory, is read for that module".to_string());
        } else if let Some(script) = named_by(true) {
            xml.read = Some(format!("named as lintConfig by {script}, is read from there"));
        } else if let Some(script) = named_by(false) {
            xml.groovy = Some(format!("{script} names it as lintConfig, and dittomark does not read build.gradle (Groovy) scripts for lint's options"));
        } else if root_read {
            let scripts: Vec<&str> = groovy.iter().map(String::as_str).collect();
            xml.groovy = Some(format!("the modules whose scripts are Groovy ({}) do not read it, as dittomark does not read build.gradle for lint's options", list(&scripts)));
        } else if modules.iter().any(|(d, kts)| !kts && *d == dir) {
            xml.groovy = Some(format!("its module's script is {dir}/build.gradle (Groovy), which dittomark does not read for lint's options"));
        }
        found.lint_xmls.push(xml);
    }

    // ktlint: where a plugin that runs it is applied.
    let ktlint_accessors = accessors(KTLINT_IDS);
    let spotless_accessors = accessors(SPOTLESS_IDS);
    let mut everywhere: Option<String> = None;
    let mut some: Vec<String> = Vec::new();
    for (f, text) in module_scripts() {
        let ktlint = applies(text, KTLINT_IDS, &ktlint_accessors);
        let spotless = applies(text, SPOTLESS_IDS, &spotless_accessors).filter(|_| text.contains("ktlint("));
        let dir = script_dir(f);
        // At the root, `apply(plugin = …)` (in allprojects/subprojects) and spotless's targets
        // reach every module.
        if dir.is_empty() && (ktlint == Some(true) || spotless.is_some()) {
            everywhere.get_or_insert_with(|| format!("{f} applies it to every module"));
        } else if ktlint.is_some() || spotless.is_some() {
            some.push(if dir.is_empty() { ".".to_string() } else { dir.to_string() });
        }
    }
    let ktlint_properties = files.iter().filter(|f| *f == ".editorconfig" || f.ends_with("/.editorconfig")).find(|f| {
        std::fs::read_to_string(root.join(f)).is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("ktlint_")))
    });
    let unseen = catalogs
        .iter()
        .find(|c| c.plugins.iter().any(|p| KTLINT_IDS.contains(&p.id.as_str())) || c.libraries.iter().any(|l| l.group == "com.pinterest.ktlint" || l.name.contains("ktlint") || l.name.contains("kotlinter")))
        .map(|c| c.path.clone())
        .or_else(|| scripts.iter().find(|(f, text)| in_logic(f) && (text.contains("ktlint") || text.contains("kotlinter"))).map(|(f, _)| f.to_string()));
    let all_modules = modules.iter().all(|(d, _)| some.iter().any(|s| s == if d.is_empty() { "." } else { d }));
    found.ktlint = if let Some(why) = everywhere {
        Ktlint::All(why)
    } else if !some.is_empty() && all_modules {
        Ktlint::All("every module's build script applies it".to_string())
    } else if !some.is_empty() {
        Ktlint::Some(some, "their build scripts apply a ktlint, kotlinter or spotless ktlint plugin".to_string())
    } else if let Some(f) = ktlint_properties {
        Ktlint::All(format!("{f} sets ktlint_* properties"))
    } else if let Some((_, f)) = found.baselines.iter().find(|(t, _)| *t == "ktlint") {
        Ktlint::All(format!("there is a ktlint baseline, {f}"))
    } else if let Some(at) = unseen {
        Ktlint::Unseen(at)
    } else {
        Ktlint::No
    };

    // minSdk.
    let mut sdks: Vec<(u32, String)> = Vec::new();
    for (f, text) in module_scripts() {
        for v in min_sdks_in_script(text, &catalogs) {
            sdks.push((v, f.to_string()));
        }
    }
    for f in files.iter().filter(|f| f.ends_with("AndroidManifest.xml")) {
        if let Some(v) = std::fs::read_to_string(root.join(f)).ok().and_then(|t| manifest_min_sdk(&t)) {
            sdks.push((v, f.clone()));
        }
    }
    if sdks.is_empty() {
        for c in &catalogs {
            if let Some(e) = c.versions.iter().find(|e| e.alias.replace(['-', '_', '.'], "").to_ascii_lowercase().ends_with("minsdk")) {
                if let Some(v) = e.version.named().and_then(|v| v.parse().ok()) {
                    sdks.push((v, format!("{} ({})", c.path, e.alias)));
                }
            }
        }
    }
    found.min_sdks = sdks;
    found
}

/// Hidden directories CI's configuration, git hooks and their scripts are kept in (`walk` skips
/// hidden directories).
const CI_DIRS: &[&str] = &[".github", ".gitlab", ".circleci", ".buildkite", ".gitea", ".forgejo", ".woodpecker", ".teamcity", ".bitrise", ".azure-pipelines", ".azuredevops", ".ci", ".husky", ".githooks", ".git-hooks", ".hooks"];
/// CI configuration and task-runner files, by name, wherever they are.
const CI_FILES: &[&str] = &[
    ".gitlab-ci.yml", ".travis.yml", ".drone.yml", ".woodpecker.yml", ".woodpecker.yaml", "bitbucket-pipelines.yml", "bitrise.yml", "azure-pipelines.yml", "appveyor.yml", ".appveyor.yml",
    "codemagic.yaml", "codemagic.yml", "cloudbuild.yaml", "cloudbuild.yml", "Jenkinsfile", "Fastfile", "Makefile", "makefile", "GNUmakefile", "justfile", "Justfile", ".justfile", "Taskfile.yml",
    "Taskfile.yaml", "taskfile.yml", "taskfile.yaml", "lefthook.yml", "lefthook.yaml", ".lefthook.yml", ".lefthook.yaml", ".pre-commit-config.yaml",
];
/// The beginnings of detekt's Gradle tasks (and configurations) that do not run detekt: baselines,
/// reports, its configuration.
const DETEKT_OTHER: &[&str] = &["Baseline", "Create", "Generate", "Report", "Plugins", "Formatting", "Config"];
/// detekt 1.23's Kotlin Multiplatform targets that are not JVM ones: their tasks
/// (`detekt<Target><Compilation>`: `detektMetadataMain`, `detektJsMain`, `detektIosArm64Main`) get
/// no classpath, and so run without type resolution. (detekt 2.0 gives those targets only the
/// `…SourceSet` tasks.)
const NON_JVM_TARGETS: &[&str] = &["Metadata", "Js", "Wasm", "Ios", "Macos", "Linux", "Mingw", "Tvos", "Watchos", "AndroidNative", "Native"];

/// What runs a detekt task with type resolution, and the file that says so: CI's configuration,
/// git hooks, scripts and task runners first (a task they run), then the build's scripts and its
/// build logic's sources (a task one depends on, or a Detekt task given a classpath). detekt's
/// Gradle plugin runs with type resolution in each compilation's or Android variant's task
/// (`detektMain`, `detektDebug`, `detektMainJvm`), and plain `detekt` (and detekt 2.0's
/// `detekt<SourceSet>SourceSet`) without, which never runs the rules detekt marks as needing it.
fn typed_detekt_task(root: &Path, files: &[String], scripts: &[(&String, String)], logic_dirs: &[&str]) -> Option<(String, String)> {
    // The build: its scripts, and its build logic's sources (convention plugins, precompiled
    // script plugins), which `walk` does not list.
    let mut build: Vec<(String, String)> = scripts.iter().map(|(f, text)| (f.to_string(), text.clone())).collect();
    let mut logic = Vec::new();
    for d in logic_dirs {
        walk_all(&root.join(d), d, 0, &mut logic);
    }
    logic.sort();
    logic.dedup();
    for f in logic {
        if (f.ends_with(".kt") || f.ends_with(".kts") || f.ends_with(".gradle")) && !build.iter().any(|(b, _)| *b == f) {
            if let Some(text) = read_lossy(&root.join(&f)) {
                build.push((f, strip_line_comments(&text)));
            }
        }
    }
    let custom = custom_detekt_tasks(&build);
    // `withType<Detekt> { classpath… }`, or plain `detekt` given one: every run of detekt is typed.
    if let Some((name, _, f)) = custom.iter().find(|(name, typed, _)| *typed && (name.is_empty() || name == "detekt")) {
        let what = if name.is_empty() { "gives every Detekt task a classpath".to_string() } else { "gives detekt a classpath".to_string() };
        return Some((what, f.clone()));
    }
    let variants: Vec<String> = build.iter().flat_map(|(_, text)| declared_variants(text)).collect();
    let typed = |name: &str| is_typed_detekt_task(name, &custom, &variants);

    // What CI, hooks, scripts and task runners run.
    let mut ci: Vec<String> = Vec::new();
    for d in CI_DIRS {
        walk_all(&root.join(d), d, 0, &mut ci);
    }
    ci.sort();
    for f in files {
        let name = f.rsplit('/').next().unwrap_or(f);
        let script = name.ends_with(".sh") || name.ends_with(".bash") || (!name.contains('.') && read_lossy(&root.join(f)).is_some_and(|t| t.starts_with("#!")));
        if CI_FILES.contains(&name) || script {
            ci.push(f.clone());
        }
    }
    for f in ci.iter().filter(|f| !f.chars().any(char::is_control)) {
        let Some(text) = read_lossy(&root.join(f)) else { continue };
        let name = f.rsplit('/').next().unwrap_or(f);
        let yaml = name.ends_with(".yml") || name.ends_with(".yaml");
        let groovy = name == "Jenkinsfile" || name.ends_with(".groovy") || name.ends_with(".kts") || name.ends_with(".kt");
        let text = if groovy { strip_slash_comments(&text) } else { strip_hash_comments(&text) };
        for line in text.lines().filter(|l| !yaml || !is_yaml_label(l)) {
            if let Some(task) = detekt_tasks_in(line).into_iter().find(|(_, name)| typed(name)) {
                return Some((format!("runs {}", task.0), f.clone()));
            }
        }
    }

    // What the build's own tasks depend on (`check`'s `dependsOn("detektMain")`).
    for (f, text) in &build {
        for span in dependency_spans(text) {
            if let Some(task) = detekt_tasks_in(span).into_iter().find(|(_, name)| typed(name)) {
                return Some((format!("makes a task depend on {}", task.0), f.clone()));
            }
        }
    }
    None
}

/// Whether the detekt task `name` (`detektMain`) runs with type resolution: one the build registers
/// itself if it gives it a classpath; else one of the plugin's, by its name.
fn is_typed_detekt_task(name: &str, custom: &[(String, bool, String)], variants: &[String]) -> bool {
    if let Some((_, typed, _)) = custom.iter().find(|(n, _, _)| n == name) {
        return *typed;
    }
    let Some(rest) = name.strip_prefix("detekt") else { return false };
    if rest.is_empty() || DETEKT_OTHER.iter().any(|p| rest.starts_with(p)) || rest.ends_with("SourceSet") {
        return false;
    }
    if NON_JVM_TARGETS.iter().any(|t| rest.strip_prefix(t).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit()))) {
        return false;
    }
    // A compilation's (`Main`, `Test`, `HostTest`, `TestFixtures`) or a variant's: Android's
    // build types and flavors, the stock ones and those the build declares.
    let mut words = Vec::new();
    let mut word_start = 0;
    for (i, c) in rest.char_indices().skip(1) {
        if c.is_ascii_uppercase() {
            words.push(&rest[word_start..i]);
            word_start = i;
        }
    }
    words.push(&rest[word_start..]);
    words.iter().any(|w| ["Main", "Test", "Debug", "Release", "Fixtures"].contains(w))
        || variants.iter().any(|v| {
            let mut cap = v.clone();
            cap[..1].make_ascii_uppercase();
            rest.contains(&cap)
        })
}

/// The detekt tasks a line names (`detektMain`, `:core:detektMain`): each as written (with its
/// project path) and its name.
fn detekt_tasks_in(line: &str) -> Vec<(String, String)> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = line[from..].find("detekt") {
        let start = from + i;
        let after = start + "detekt".len();
        from = after;
        if start > 0 && (b[start - 1].is_ascii_alphanumeric() || b[start - 1] == b'_' || b[start - 1] == b'.' || b[start - 1] == b'-') {
            continue;
        }
        let end = after + b[after..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        if b.get(end).is_some_and(|c| *c == b'.' || *c == b'-' || *c == b'/') {
            continue; // a file or a package (`detekt.yml`, `detekt-cli`, `detekt/`), not a task
        }
        let path = start - b[..start].iter().rev().take_while(|c| c.is_ascii_alphanumeric() || **c == b':' || **c == b'-' || **c == b'_').count();
        let path = if b[path..start].starts_with(b":") { path } else { start };
        out.push((line[path..end].to_string(), line[start..end].to_string()));
    }
    out
}

/// A YAML line that labels rather than runs: `name:`, `description:` and the like.
fn is_yaml_label(line: &str) -> bool {
    let key = line.trim_start().trim_start_matches("- ").trim_start();
    ["name:", "description:", "title:", "summary:", "displayName:", "label:", "desc:", "id:", "if:"].iter().any(|k| key.starts_with(k))
}

/// The arguments of the build's `dependsOn(…)` and `finalizedBy(…)` (and of Groovy's
/// `dependsOn …`, to the end of the line).
fn dependency_spans(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for key in ["dependsOn", "finalizedBy"] {
        let mut from = 0;
        while let Some(i) = text[from..].find(key) {
            let at = from + i + key.len();
            from = at;
            let rest = &text[at..];
            let open = rest.len() - rest.trim_start_matches([' ', '\t']).len();
            if rest[open..].starts_with('(') {
                out.push(balanced(&rest[open..], b'(', b')'));
            } else if open > 0 {
                out.push(rest.lines().next().unwrap_or(""));
            }
        }
    }
    out
}

/// `text` from its opening bracket to the one that closes it (or to the end).
fn balanced(text: &str, open: u8, close: u8) -> &str {
    let mut depth = 0usize;
    for (i, c) in text.bytes().enumerate() {
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return &text[..=i];
            }
        }
    }
    text
}

/// Detekt tasks the build registers or configures itself: the name (`""` for `withType`, every
/// one), whether its block gives it a classpath (detekt 1.x's `classpath`, 2.0's `libraries`), so
/// that it runs with type resolution, and the file.
fn custom_detekt_tasks(build: &[(String, String)]) -> Vec<(String, bool, String)> {
    let mut out = Vec::new();
    for (f, text) in build {
        let b = text.as_bytes();
        let mut from = 0;
        while let Some(i) = text[from..].find("Detekt") {
            let at = from + i;
            from = at + "Detekt".len();
            let word = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_');
            if word(at.checked_sub(1).map(|j| &b[j])) || word(b.get(from)) {
                continue;
            }
            let line_start = text[..at].rfind('\n').map_or(0, |j| j + 1);
            let line_end = text[at..].find('\n').map_or(text.len(), |j| at + j);
            let (before, line) = (&text[line_start..at], &text[line_start..line_end]);
            let name = if before.contains("withType") {
                String::new()
            } else if ["register", "create", "named", "getByName"].iter().any(|k| before.contains(k)) {
                match quoted(line).first() {
                    Some(n) => n.to_string(),
                    None => continue,
                }
            } else if let Some(t) = before.trim_start().strip_prefix("task ") {
                t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("").to_string()
            } else {
                continue;
            };
            // Its block: from the first `{` on its line (or right after it).
            let after = &text[from..];
            let typed = match after.find('{') {
                Some(j) if !after[..j].contains("\n\n") && after[..j].matches('\n').count() <= 1 => {
                    let body = balanced(&after[j..], b'{', b'}');
                    body.contains("classpath") || body.contains("libraries")
                }
                _ => false,
            };
            out.push((name, typed, f.clone()));
        }
    }
    out
}

/// The Android build types and flavors a script declares (`create("staging")`, Groovy's
/// `staging { … }` in `buildTypes { … }`), whose variants' detekt tasks run with type resolution.
fn declared_variants(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for key in ["buildTypes", "productFlavors"] {
        let mut from = 0;
        while let Some(i) = text[from..].find(key) {
            let at = from + i + key.len();
            from = at;
            let rest = text[at..].trim_start();
            if !rest.starts_with('{') {
                continue;
            }
            let body = balanced(rest, b'{', b'}');
            let inner = &body[1..body.len().saturating_sub(1)];
            for call in ["create(", "register(", "maybeCreate(", "getByName("] {
                for (j, _) in inner.match_indices(call) {
                    if let Some(n) = quoted(&inner[j..]).first() {
                        out.push(n.to_string());
                    }
                }
            }
            // Groovy: `staging {` at the block's own level.
            let mut depth = 0usize;
            let ib = inner.as_bytes();
            for (j, c) in ib.iter().enumerate() {
                match c {
                    b'{' => {
                        if depth == 0 {
                            let head = inner[..j].trim_end();
                            let ident: String = head.chars().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<Vec<_>>().into_iter().rev().collect();
                            if !ident.is_empty() && !["all", "configureEach", "named", "matching", "getByName", "create", "register", "maybeCreate"].contains(&ident.as_str()) && ident.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
                                out.push(ident);
                            }
                        }
                        depth += 1;
                    }
                    b'}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
    }
    out.retain(|v| !v.is_empty() && v.is_ascii());
    out
}

/// Every file below `dir` (`rel` from the root), hidden directories included, but not build
/// output or dependencies.
fn walk_all(dir: &Path, rel: &str, depth: usize, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        let Ok(ty) = e.file_type() else { continue };
        let child = format!("{rel}/{name}");
        if ty.is_dir() {
            if depth < 8 && !SKIP.contains(&name.as_str()) && name != ".gradle" && name != ".git" {
                walk_all(&e.path(), &child, depth + 1, out);
            }
        } else if ty.is_file() {
            out.push(child);
        }
    }
}

/// A file's text, if it is not too big to be a script or configuration (bytes that are not UTF-8
/// replaced).
fn read_lossy(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > 1 << 20 {
        return None;
    }
    Some(String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned())
}

/// Whether a quote at `i` opens a string: at the start of a token, not an apostrophe (`detekt's`).
fn opens_quote(b: &[u8], i: usize) -> bool {
    i == 0 || b[i - 1].is_ascii_whitespace() || b"=:([{,$".contains(&b[i - 1])
}

/// A YAML, shell, make or Ruby file with its `#` comments blanked (one that starts a line or
/// follows a space, not inside quotes).
fn strip_hash_comments(text: &str) -> String {
    strip_comments(text, |b, i| b[i] == b'#' && (i == 0 || b[i - 1].is_ascii_whitespace()))
}

/// A Groovy (Jenkinsfile) or Kotlin file with its `//` comments blanked: not inside quotes, single
/// or double, nor a URL's (`https://`).
fn strip_slash_comments(text: &str) -> String {
    strip_comments(text, |b, i| b[i] == b'/' && b.get(i + 1) == Some(&b'/') && (i == 0 || b[i - 1].is_ascii_whitespace()))
}

fn strip_comments(text: &str, starts: impl Fn(&[u8], usize) -> bool) -> String {
    text.lines()
        .map(|l| {
            let (mut single, mut double) = (false, false);
            let b = l.as_bytes();
            for i in 0..b.len() {
                match b[i] {
                    b'\'' if !double && (single || opens_quote(b, i)) => single = !single,
                    b'"' if !single && (double || opens_quote(b, i)) => double = !double,
                    _ if !single && !double && starts(b, i) => return &l[..i],
                    _ => {}
                }
            }
            l
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The directory of a script, relative to the root (`` for the root's).
fn script_dir(f: &str) -> &str {
    f.rsplit_once('/').map_or("", |(d, _)| d)
}

/// The repository's files, relative to `root`: not in hidden or build directories, and not below
/// a source set's own directory (`app/src/main/java/…`), where nothing `init` looks for is.
fn walk(dir: &Path, rel: &str, depth: usize, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        let Ok(ty) = e.file_type() else { continue };
        let child = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if ty.is_dir() {
            // `app/src/main` is listed (its manifest), what is in its directories is not.
            if name.starts_with('.') || SKIP.contains(&name.as_str()) || depth >= 8 || rel.contains("/src/") || rel.starts_with("src/") {
                continue;
            }
            walk(&e.path(), &child, depth + 1, out);
        } else if ty.is_file() {
            out.push(child);
        }
    }
}

/// A script with its `//` line comments blanked (not inside strings).
fn strip_line_comments(text: &str) -> String {
    text.lines()
        .map(|l| {
            let mut quote = false;
            let b = l.as_bytes();
            for i in 0..b.len() {
                match b[i] {
                    b'"' => quote = !quote,
                    b'/' if !quote && b.get(i + 1) == Some(&b'/') => return &l[..i],
                    _ => {}
                }
            }
            l
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a script names the file `rel` (by its last two path components, or its whole path).
fn names_file(text: &str, rel: &str) -> bool {
    let tail: Vec<&str> = rel.rsplit('/').take(2).collect();
    let tail = if tail.len() == 2 { format!("{}/{}", tail[1], tail[0]) } else { rel.to_string() };
    text.contains(&tail)
}

/// Whether a script applies one of the plugins `ids`, by its id (`id("…")`, `id '…'`,
/// `apply(plugin = "…")`, `apply plugin: '…'`) or a catalog accessor of it (`alias(libs.plugins.x)`),
/// other than with `apply false`: `Some(true)` when it does so with `apply(plugin …)`, as
/// `allprojects` and `subprojects` blocks do.
fn applies(text: &str, ids: &[&str], accessors: &[String]) -> Option<bool> {
    let mut found = None;
    let mut look = |needle: &str, by_alias: bool| {
        let mut from = 0;
        while let Some(at) = text[from..].find(needle) {
            let start = from + at;
            let end = start + needle.len();
            from = end;
            let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
            let line_end = text[end..].find('\n').map_or(text.len(), |i| end + i);
            let (before, after) = (&text[line_start..start], &text[end..line_end]);
            if by_alias {
                // `alias(libs.plugins.x)` or Groovy's `alias libs.plugins.x`, not `libs.plugins.xy`.
                let next = after.chars().next();
                let by = before.trim_end();
                if !(by.ends_with("alias(") || by.ends_with("alias")) || next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_') {
                    continue;
                }
            }
            if after.contains("apply false") || after.contains("apply(false)") {
                continue;
            }
            let by_apply = !by_alias && before.contains("plugin") && !before.contains("plugins");
            found = Some(found.unwrap_or(false) || by_apply);
        }
    };
    for id in ids {
        for quote in ['"', '\''] {
            look(&format!("{quote}{id}{quote}"), false);
        }
    }
    for a in accessors {
        look(a, true);
    }
    found
}

/// The detekt configuration files a script passes to detekt (`config.setFrom(files("…"))`,
/// `config.from(…)`, `config = files("…")`, Groovy's `config files("…")`), that are there: relative
/// to the root, in the script's order. `$rootDir` and `rootProject.file(…)` are the root's; any
/// other relative path is the script's directory's (`dir`), as Gradle's `files` takes it.
fn named_detekt_configs(text: &str, dir: &str, root: &Path) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("config") {
        let start = from + at;
        let end = start + "config".len();
        from = end;
        let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if word(text[..start].chars().next_back()) || word(text[end..].chars().next()) {
            continue;
        }
        let rest = text[end..].trim_start_matches([' ', '\t']);
        let call = [".setFrom(", ".from(", ".set(", "files(", "file(", "rootProject.file"].iter().any(|p| rest.starts_with(p)) || rest.strip_prefix('=').is_some_and(|r| !r.starts_with('='));
        if !call {
            continue;
        }
        // The statement: to the end of its line, or of its parentheses when they run on.
        let mut depth = 0i32;
        let mut stmt_end = rest.len();
        for (i, c) in rest.char_indices() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                '\n' if depth <= 0 => {
                    stmt_end = i;
                    break;
                }
                _ => {}
            }
        }
        let stmt = &rest[..stmt_end];
        let rooted = stmt.contains("rootProject.file");
        for s in quoted(stmt) {
            if !(s.ends_with(".yml") || s.ends_with(".yaml")) {
                continue;
            }
            if let Some(rel) = resolve_script_path(s, dir, rooted).filter(|rel| root.join(rel).is_file()) {
                if !out.contains(&rel) {
                    out.push(rel);
                }
            }
        }
    }
    out
}

/// The strings in `"…"` or `'…'` in `text`.
fn quoted(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(open) = rest.find(['"', '\'']) {
        let q = rest[open..].chars().next().expect("found");
        let after = &rest[open + 1..];
        let Some(close) = after.find(q) else { break };
        out.push(&after[..close]);
        rest = &after[close + 1..];
    }
    out
}

/// A path a script gives (`"$rootDir/config/detekt.yml"`, `"../config/detekt.yml"`), relative to
/// the root, with `/`; `None` when it is not one `init` can follow (another variable, or outside).
fn resolve_script_path(s: &str, dir: &str, rooted: bool) -> Option<String> {
    let (base, rest) = if let Some(r) = ["$rootDir", "${rootDir}", "${rootProject.rootDir}", "${rootProject.projectDir}", "${project.rootDir}"].iter().find_map(|p| s.strip_prefix(p)) {
        ("", r)
    } else if let Some(r) = ["$projectDir", "${projectDir}", "${project.projectDir}"].iter().find_map(|p| s.strip_prefix(p)) {
        (dir, r)
    } else {
        (if rooted { "" } else { dir }, s)
    };
    // Another variable, or an absolute path (outside the root, as far as `init` can tell).
    if rest.contains('$') || s.starts_with(['/', '\\']) || s.contains(':') {
        return None;
    }
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for p in rest.split(['/', '\\']) {
        match p {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            p => parts.push(p),
        }
    }
    Some(parts.join("/"))
}

/// The words after `key` in `text`, at each place `key` stands as a whole word: what follows
/// (` = 24`, `(24)`, ` 24`, `.set(24)`) with the punctuation skipped.
fn values_of<'t>(text: &'t str, key: &str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(key) {
        let start = from + at;
        let end = start + key.len();
        from = end;
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if word(before) || word(after) {
            continue;
        }
        let rest = text[end..].trim_start_matches(|c: char| c == ' ' || c == '\t');
        let rest = rest.strip_prefix(".set").unwrap_or(rest);
        let rest = rest.trim_start_matches([' ', '\t', '=', '(']);
        let len = rest.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '(' | ')' | '"'))).unwrap_or(rest.len());
        out.push(rest[..len].trim_end_matches(')').trim_matches('"'));
    }
    out
}

/// The `minSdk` levels a build script states: numbers, or a version catalog's entry.
fn min_sdks_in_script(text: &str, catalogs: &[crate::catalog::Catalog]) -> Vec<u32> {
    let mut out = Vec::new();
    for key in ["minSdk", "minSdkVersion"] {
        for v in values_of(text, key) {
            if let Ok(n) = v.parse() {
                out.push(n);
            } else if let Some(n) = catalog_number(v, catalogs) {
                out.push(n);
            }
        }
    }
    out
}

/// `libs.versions.min.sdk.get().toInt()`: the number the catalog `libs` gives `min-sdk`.
fn catalog_number(expr: &str, catalogs: &[crate::catalog::Catalog]) -> Option<u32> {
    let (name, rest) = expr.split_once(".versions.")?;
    let alias = rest.split(".get(").next()?;
    let c = catalogs.iter().find(|c| c.name == name)?;
    c.version(alias)?.version.named()?.parse().ok()
}

/// `<uses-sdk android:minSdkVersion="21">` in a manifest.
fn manifest_min_sdk(text: &str) -> Option<u32> {
    let at = text.find("<uses-sdk")?;
    let tag = &text[at..at + text[at..].find('>')?];
    let v = tag.split("android:minSdkVersion").nth(1)?;
    v.trim_start().strip_prefix('=')?.trim_start().trim_matches(|c| c == '"' || c == '\'').split(['"', '\'']).next()?.trim().parse().ok()
}

/// `buildUponDefaultConfig = true` (or `.set(false)`, or Groovy's `buildUponDefaultConfig true`).
fn build_upon_default(text: &str) -> Option<bool> {
    values_of(text, "buildUponDefaultConfig").into_iter().find_map(|v| match v {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    })
}

/// The detekt release the build uses: the version catalog's detekt plugin (or `detekt` version),
/// else a plugin applied with `version "…"` in a script.
fn detekt_version(catalogs: &[crate::catalog::Catalog], scripts: &[(&String, String)]) -> Option<(String, String)> {
    for c in catalogs {
        let plugin = c.plugins.iter().find(|p| DETEKT_IDS.contains(&p.id.as_str())).and_then(|p| c.resolve(p.version.as_ref()?)?.named());
        let version = plugin.or_else(|| c.version("detekt").and_then(|e| e.version.named()));
        if let Some(v) = version {
            return Some((v.to_string(), c.path.clone()));
        }
    }
    for (f, text) in scripts {
        for id in DETEKT_IDS {
            for quote in ['"', '\''] {
                let applied = format!("{quote}{id}{quote}");
                let Some(at) = text.find(&applied) else { continue };
                let rest = text[at + applied.len()..].trim_start_matches(')').trim_start();
                if let Some(v) = rest.strip_prefix("version").map(|r| r.trim_start().trim_start_matches('(').trim_start()) {
                    if let Some(v) = v.strip_prefix(['"', '\'']).and_then(|v| v.split(['"', '\'']).next()) {
                        return Some((v.to_string(), f.to_string()));
                    }
                }
            }
        }
    }
    None
}

/// Whose baseline a file is, by its root element: detekt's `<SmellBaseline>`, lint's `<issues>`,
/// ktlint's `<baseline>`.
fn baseline_kind(path: &Path) -> Option<&'static str> {
    let head = head_of(path)?;
    [("<SmellBaseline", "detekt"), ("<issues", "lint"), ("<baseline", "ktlint")].into_iter().find(|(tag, _)| head.contains(tag)).map(|(_, tool)| tool)
}

/// Whether a file is a baseline `dittomark baseline` wrote (its first line).
fn is_dittomark_baseline(path: &Path) -> bool {
    head_of(path).is_some_and(|h| h.starts_with(crate::baseline::HEADER))
}

fn head_of(path: &Path) -> Option<String> {
    let mut head = vec![0u8; 1024];
    let n = std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut head)).ok()?;
    Some(String::from_utf8_lossy(&head[..n]).into_owned())
}

/// The `minSdk` to write: the one level every place states, if they agree.
pub fn min_sdk(found: &Found) -> Option<u32> {
    let first = found.min_sdks.first()?.0;
    found.min_sdks.iter().all(|(v, _)| *v == first).then_some(first)
}

/// The `baseline` key of a `dittomark.toml`'s text (before any table), as written.
fn baseline_key(toml: &str) -> Option<String> {
    for line in toml.lines().map(str::trim) {
        if line.starts_with('[') {
            break;
        }
        let Some((key, value)) = line.split_once('=') else { continue };
        if key.trim() == "baseline" {
            let v = value.trim();
            let v = v.split_once(" #").map_or(v, |(v, _)| v).trim();
            return Some(v.trim_matches('"').to_string()).filter(|v| !v.is_empty());
        }
    }
    None
}

/// The `dittomark.toml` text for what was found, with a comment on each choice.
pub fn render(found: &Found) -> String {
    let mut s = String::new();
    s.push_str(
        "# dittomark.toml, written by `dittomark init` from what this repository already has. Every key
# is described in dittomark's README; the command-line options of `dittomark check --help` override
# them for one run.

# Which files are checked, relative to this directory. By default every Kotlin, XML and Gradle file
# (build/ and hidden directories are skipped). To narrow it, name directories rather than file
# types, so that lint still sees resources, manifests and build scripts:
# include = [\"*/src/**\"]
# exclude = [\"**/generated/**\"]

# dittomark's own baseline: the findings it holds are not reported again. `dittomark baseline`
# writes it (see below for taking over detekt's, lint's and ktlint's).
",
    );
    match &found.dittomark_baseline {
        Some(f) => s.push_str(&format!("# Found {f}, a dittomark baseline.\nbaseline = \"{f}\"\n")),
        None => s.push_str("baseline = \"dittomark-baseline.txt\"\n"),
    }

    s.push_str("\n[detekt]\n");
    let toml_list = |files: &[String]| {
        if files.len() == 1 {
            format!("\"{}\"", files[0])
        } else {
            format!("[{}]", files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", "))
        }
    };
    let others: Vec<&String> = match &found.detekt_named {
        Some((named, script)) => {
            let what = if named.len() == 1 { "it" } else { "them, in order (later files win)" };
            s.push_str(&format!("# {script} passes {} to detekt: detekt's rules read their settings from {what}, unchanged.\nconfig = {}\n", list(&named.iter().map(String::as_str).collect::<Vec<_>>()), toml_list(named)));
            found.detekt_configs.iter().filter(|f| !named.contains(f)).collect()
        }
        None => match found.detekt_configs.split_first() {
            Some((first, rest)) => {
                s.push_str(&format!("# Found {first}: detekt's rules read their settings from it, unchanged.\nconfig = \"{first}\"\n"));
                rest.iter().collect()
            }
            None => {
                s.push_str("# No detekt configuration found: detekt's rules run with detekt's defaults. To use one:\n# config = \"config/detekt/detekt.yml\"\n");
                Vec::new()
            }
        },
    };
    if let Some(next) = others.first() {
        let first = found.detekt_configs.first().expect("others come after a first");
        s.push_str(&format!(
            "# Also found: {}. If your build passes several files to one detekt run, list them in order\n# (later files win): config = [\"{first}\", \"{next}\"]. If it runs detekt again over other files with\n# one of them, give that run a [[detekt.sets]] table (README: \"A separate detekt configuration\").\n",
            others.iter().map(|f| f.as_str()).collect::<Vec<_>>().join(", "),
        ));
    }
    match &found.build_upon_default {
        Some((b, f)) => s.push_str(&format!(
            "# {f} sets buildUponDefaultConfig = {b}:\n# {}.\nbuild-upon-default-config = {b}\n",
            if *b { "rules on by default stay on unless the configuration turns them off" } else { "only the rules the configuration turns on are on" }
        )),
        None if !found.detekt_configs.is_empty() => s.push_str(
            "# No build script sets buildUponDefaultConfig, so detekt runs with its default, false: only the\n# rules the configuration turns on are on. (dittomark's own default is true; if a convention plugin\n# sets buildUponDefaultConfig = true, write true here.)\nbuild-upon-default-config = false\n",
        ),
        None => s.push_str("# detekt's buildUponDefaultConfig, if your build sets it (dittomark's default is true: rules on by\n# default stay on unless the configuration turns them off):\n# build-upon-default-config = false\n"),
    }
    let supported: Vec<&str> = crate::rules::detekt_versions::DetektVersion::ALL.iter().map(|v| v.name()).collect();
    match &found.detekt_version {
        Some((v, f)) if supported.contains(&v.as_str()) => {
            s.push_str(&format!("# The build uses detekt {v} ({f}):\n# that release's rule sets and default-active rules.\nconfig-version = \"{v}\"\n"));
        }
        Some((v, f)) => s.push_str(&format!(
            "# The build uses detekt {v} ({f}). dittomark follows detekt {}; it also reads configurations\n# written for {}. `check` warns about each rule the configuration places in a rule set it is not in.\n",
            crate::rules::detekt_versions::DetektVersion::default().name(),
            supported.join(", ")
        )),
        None => {}
    }
    if let Some(f) = &found.detekt_plugin {
        s.push_str(&format!(
            "# {f} applies detekt's Gradle plugin, which checks the modules' source sets (src/), not their\n# build scripts:\ninclude = [\"**/src/**\"]\n"
        ));
    }
    match &found.detekt_typed {
        Some((what, f)) => s.push_str(&format!(
            "# {f} {what}, which runs detekt with type resolution: the rules that need it run\n# here too, with the library types of .dittomark/model (see [types]).\n"
        )),
        None if uses_detekt(found) => s.push_str(
            "# Nothing here runs detekt with type resolution (a compilation's or a variant's task, such as\n# detektMain, detektDebug or detektMainJvm, or a Detekt task given a classpath): `./gradlew detekt`\n# runs without it, which skips every rule detekt marks as needing it, and so does this. If your CI\n# runs one of those tasks, delete this line.\ntype-resolution = \"off\"\n",
        ),
        None => {}
    }

    s.push_str("\n[lint]\n");
    let mut wrote_config = false;
    for x in &found.lint_xmls {
        let f = &x.path;
        match &x.read {
            Some(why) => s.push_str(&format!("# Found {f}, which, {why}: no key needed.\n")),
            None if !wrote_config => {
                match &x.groovy {
                    Some(why) => s.push_str(&format!("# Found {f}, which dittomark would not read without a key:\n# {why}.\n# So it is named here: its severities and ignored paths apply to every module, as with lintConfig.\n")),
                    None => s.push_str(&format!("# Found {f}: its severities and ignored paths apply to every module, as with\n# lintConfig.\n")),
                }
                s.push_str(&format!("config = \"{f}\"\n"));
                wrote_config = true;
            }
            None => s.push_str(&format!("# Also found {f}; only one `config` is read for every module.\n")),
        }
    }
    if found.lint_xmls.is_empty() {
        s.push_str("# No lint.xml found. A lint.xml in the directory of a module with a build.gradle.kts is read\n# without a key; one elsewhere:\n# config = \"tools/lint/lint.xml\"\n");
    }
    match (min_sdk(found), found.min_sdks.is_empty()) {
        (Some(v), _) => {
            let at: Vec<&str> = found.min_sdks.iter().map(|(_, f)| f.as_str()).collect();
            s.push_str(&format!("# minSdk {v}, from {}: the API level lint's checks compare with.\nmin-sdk = {v}\n", list(&at)));
        }
        (None, false) => {
            s.push_str("# The modules state different minSdk levels:\n");
            for (n, f) in &found.min_sdks {
                s.push_str(&format!("#   {n}  {f}\n"));
            }
            let low = found.min_sdks.iter().map(|(v, _)| *v).min().expect("not empty");
            s.push_str(&format!(
                "# lint checks each module with its own, which dittomark reads from the module's build.gradle.kts\n# (or .dittomark/model). A min-sdk here would apply to every module whose own it cannot read, and\n# no one level is right for all of them (a higher one reports SDK_INT checks a lower module needs as\n# obsolete), so none is written: for those modules it is unknown. To set one anyway:\n# min-sdk = {low}\n"
            ));
        }
        (None, true) => s.push_str("# No minSdk found in the build scripts or manifests. lint's checks that depend on it need it:\n# min-sdk = 24\n"),
    }

    s.push_str("\n[ktlint]\n");
    let fix = "`dittomark fix` applies ktlint's fixers.";
    match &found.ktlint {
        Ktlint::All(why) => s.push_str(&format!("# The build runs ktlint ({why}): ktlint's rules run, each file as its .editorconfig says\n# (ktlint_* properties, ktlint_code_style). {fix}\nenabled = true\n")),
        Ktlint::Some(dirs, why) => {
            let dirs: Vec<&str> = dirs.iter().map(String::as_str).collect();
            s.push_str(&format!(
                "# Only some modules run ktlint ({why}): {}. dittomark runs ktlint's rules on\n# every file or on none, so they are off here, where the build's other files would report what its\n# ktlint never checks. To run them on every file:\n# enabled = true\n",
                dirs.join(", ")
            ));
        }
        Ktlint::Unseen(at) => s.push_str(&format!(
            "# {at} has a ktlint plugin, but no module's build script here applies it (a convention plugin\n# may). If the build runs ktlint on every module:\n# enabled = true\n"
        )),
        Ktlint::No if found.editorconfig => s.push_str(
            "# Found .editorconfig, but nothing in the build runs ktlint (no ktlint, kotlinter or spotless ktlint\n# plugin, no ktlint_* property, no ktlint baseline): ktlint's rules are off. To run them:\n# enabled = true\n",
        ),
        Ktlint::No => s.push_str("# Nothing in the build runs ktlint: its rules are off. To run them, with ktlint's defaults:\n# enabled = true\n"),
    }

    s.push_str(
        "
[types]
# The rules that need library types read .dittomark/model, which `dittomark model` asks Gradle for.
# Without it they run with library types unknown, which only means fewer findings. For a fast,
# syntax-only gate:
# enabled = false
# For a CI gate that wants them whole (exit 2 when the model is missing or out of date):
# require-model = true
",
    );
    s
}

/// Whether the repository runs detekt: its Gradle plugin, a configuration, a release named, or a
/// baseline.
fn uses_detekt(found: &Found) -> bool {
    found.detekt_plugin.is_some() || !found.detekt_configs.is_empty() || found.detekt_version.is_some() || found.baselines.iter().any(|(t, _)| *t == "detekt")
}

fn list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] if rest.len() < 3 => format!("{} and {last}", rest.join(", ")),
        _ => format!("{}, … ({} files)", items[..2].join(", "), items.len()),
    }
}

/// `dittomark init [ROOT] [--force]`: write `ROOT/dittomark.toml`, load it, and say what was found
/// and what to run next. `shown_root` is ROOT as the user gave it (for the commands printed),
/// `None` for the current directory.
pub fn command(root: &Path, shown_root: Option<&str>, force: bool, quiet: bool) -> Result<i32, String> {
    if !root.is_dir() {
        return Err(format!("{}: not a directory", root.display()));
    }
    let root = crate::paths::canonical(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let target = root.join("dittomark.toml");
    if target.exists() && !force {
        return Err(format!("{} already exists; not overwritten (pass --force to replace it)", target.display()));
    }
    let mut found = detect(&root);
    // The baseline the file being replaced named, while it is there.
    let kept_baseline = std::fs::read_to_string(&target).ok().as_deref().and_then(baseline_key).filter(|b| root.join(b).is_file());
    if let Some(b) = &kept_baseline {
        found.dittomark_baseline = Some(b.clone());
    }
    std::fs::write(&target, render(&found)).map_err(|e| format!("{}: {e}", target.display()))?;
    // What was written must load, or it is no start at all.
    let cfg = Config::load(root.clone(), &target).map_err(|e| format!("wrote {}, but it does not load: {e}", target.display()))?;
    if quiet {
        return Ok(0);
    }
    let mut out = format!("dittomark: wrote {}\n", target.display());
    let mut said = |what: String| out.push_str(&format!("  {what}\n"));
    match (&kept_baseline, &found.dittomark_baseline) {
        (Some(b), _) => said(format!("baseline: {b} (kept from the dittomark.toml replaced)")),
        (None, Some(b)) => said(format!("baseline: {b}")),
        _ => {}
    }
    if let Some(c) = found.detekt_configs.first() {
        said(format!("detekt configuration: {c}"));
    }
    if let Some((v, _)) = &found.detekt_version {
        said(format!("detekt version: {v}"));
    }
    match &found.detekt_typed {
        Some((what, f)) => said(format!("detekt type resolution: on ({f} {what})")),
        None if uses_detekt(&found) => said("detekt type resolution: off (nothing runs detektMain or the like; see the file)".to_string()),
        None => {}
    }
    for x in &found.lint_xmls {
        said(format!("lint.xml: {}{}", x.path, if x.read.is_some() { " (read without a key)" } else { "" }));
    }
    match min_sdk(&found) {
        Some(v) => said(format!("minSdk: {v}")),
        None if !found.min_sdks.is_empty() => said("minSdk: the modules differ; none written (see the file)".to_string()),
        None => {}
    }
    match &found.ktlint {
        Ktlint::All(_) => said("ktlint: on".to_string()),
        Ktlint::Some(dirs, _) => said(format!("ktlint: off (only {} run it; see the file)", dirs.join(", "))),
        Ktlint::Unseen(_) => said("ktlint: off (a ktlint plugin no module script applies; see the file)".to_string()),
        Ktlint::No => {}
    }
    for w in &cfg.warnings {
        out.push_str(&format!("dittomark: warning: {w}\n"));
    }
    let root_arg = shown_root.map(|r| format!(" {}", crate::model::gradle::quote(r))).unwrap_or_default();
    out.push_str("\nNext:\n");
    if !found.baselines.is_empty() {
        out.push_str("  # take over the existing baselines (");
        let kinds: Vec<String> = found.baselines.iter().map(|(tool, f)| format!("{tool}: {f}")).collect();
        out.push_str(&kinds.join(", "));
        out.push_str(")\n");
        let imports: String = found.baselines.iter().map(|(_, f)| format!(" --import {}", crate::model::gradle::quote(f))).collect();
        out.push_str(&format!("  dittomark baseline{root_arg}{imports}\n"));
    }
    if found.gradle && found.gradlew {
        out.push_str("  # once, and again when the build changes: the libraries, for the rules that need types\n");
        out.push_str(&format!("  dittomark model{root_arg}\n"));
    } else if found.gradle {
        let wrapper = if cfg!(windows) { "gradlew.bat" } else { "gradlew" };
        out.push_str(&format!("  # `dittomark model` (the libraries, for the rules that need types) runs the Gradle wrapper, and\n  # there is no {wrapper} here: add one (`gradle wrapper`), or name the libraries with --classpath\n"));
    }
    out.push_str("  # the whole project, then only what a branch changed\n");
    out.push_str(&format!("  dittomark check{root_arg}\n"));
    out.push_str(&format!("  dittomark check{root_arg} --changed-since origin/main\n"));
    print!("{out}");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_follow_their_keys_in_every_form() {
        assert_eq!(values_of("minSdk = 24\nminSdkVersion(21)\nminSdkVersion 19\nminSdk.set(26)", "minSdk"), ["24", "26"]);
        assert_eq!(values_of("minSdk = 24\nminSdkVersion(21)\nminSdkVersion 19\n", "minSdkVersion"), ["21", "19"]);
        assert_eq!(values_of("android.defaultConfig.minSdk = 23", "minSdk"), ["23"]);
        // The accessor's own `minSdk` gives nothing that reads as a number.
        assert_eq!(values_of("minSdk = libs.versions.minSdk.get().toInt()", "minSdk"), ["libs.versions.minSdk.get().toInt(", ".get().toInt("]);
        assert_eq!(values_of("minSdkPreview = \"S\"", "minSdk"), Vec::<&str>::new());
        assert_eq!(build_upon_default("detekt {\n    buildUponDefaultConfig = true\n}"), Some(true));
        assert_eq!(build_upon_default("detekt {\n    buildUponDefaultConfig.set(false)\n}"), Some(false));
        assert_eq!(build_upon_default("detekt {\n    buildUponDefaultConfig true\n}"), Some(true));
    }

    #[test]
    fn typed_detekt_tasks_are_a_compilations_or_a_variants() {
        let typed = |name: &str| is_typed_detekt_task(name, &[], &["staging".to_string(), "prod".to_string()]);
        // detekt 1.x and 2.0's JVM and Android tasks, 1.23's KMP JVM targets, 2.0's KMP
        // compilations (compilation, then target), variants of declared build types and flavors.
        for name in ["detektMain", "detektTest", "detektDebug", "detektRelease", "detektDebugUnitTest", "detektTestFixtures", "detektJvmMain", "detektAndroidDebug", "detektMainJvm", "detektTestJvm", "detektMainAndroid", "detektHostTestAndroid", "detektStaging", "detektProdBenchmark"] {
            assert!(typed(name), "{name}");
        }
        // Plain detekt, 2.0's source-set tasks, 1.23's non-JVM KMP targets, the plugin's other
        // tasks, and names that are not tasks of its.
        for name in ["detekt", "detektCommonMainSourceSet", "detektMetadataMain", "detektJsMain", "detektIosArm64Main", "detektWasmJsTest", "detektBaselineMain", "detektGenerateConfig", "detektReportMerge", "detektPlugins", "detektAll", "detektBenchmark", "detektCheck"] {
            assert!(!typed(name), "{name}");
        }
        // One the build registers: typed only with a classpath.
        let custom = custom_detekt_tasks(&[(
            "build.gradle.kts".to_string(),
            "tasks.register<Detekt>(\"detektAll\") {\n    classpath.setFrom(files())\n}\ntasks.register<Detekt>(\"detektMainFast\") { source(files()) }\n".to_string(),
        )]);
        assert!(is_typed_detekt_task("detektAll", &custom, &[]));
        assert!(!is_typed_detekt_task("detektMainFast", &custom, &[]));
        let every = custom_detekt_tasks(&[("b.gradle".to_string(), "tasks.withType(Detekt).configureEach {\n    it.classpath.from(x)\n}\n".to_string())]);
        assert_eq!(every, [(String::new(), true, "b.gradle".to_string())]);
        // Not a Detekt task's block: no classpath of detekt's.
        assert!(custom_detekt_tasks(&[("b.kts".to_string(), "import io.gitlab.arturbosch.detekt.Detekt\ntasks.register<PreviewServerPrepare>(\"x\") { classpath.from(y) }\n".to_string())]).is_empty());

        assert_eq!(detekt_tasks_in("./gradlew detekt :core:detektMain --continue"), [("detekt".to_string(), "detekt".to_string()), (":core:detektMain".to_string(), "detektMain".to_string())]);
        // Files, packages and identifiers are not tasks.
        assert!(detekt_tasks_in("config/detekt.yml detekt-cli io.gitlab.arturbosch.detekt mydetektMain").is_empty());
        assert_eq!(declared_variants("android {\n  buildTypes {\n    create(\"staging\") { }\n    getByName(\"release\") { }\n  }\n  productFlavors { register(\"prod\") }\n}"), ["staging", "release", "prod"]);
        assert_eq!(declared_variants("android {\n  buildTypes {\n    staging {\n      minifyEnabled true\n    }\n    all { }\n  }\n}"), ["staging"]);
        assert_eq!(dependency_spans("check { dependsOn(\"detektMain\", tasks.named(\"lint\")) }\ncheck.dependsOn 'detektTest'\n"), ["(\"detektMain\", tasks.named(\"lint\"))", " 'detektTest'"]);
        assert!(is_yaml_label("  - name: detektMain is too slow") && !is_yaml_label("    run: ./gradlew detektMain"));
        assert_eq!(strip_hash_comments("run: ./gradlew detekt # not detektMain\n# detektTest\nname: \"a # b\" x#y\n- name: Run detekt's checks # detektMain"), "run: ./gradlew detekt \n\nname: \"a # b\" x#y\n- name: Run detekt's checks ");
        assert_eq!(strip_slash_comments("sh 'curl https://x.org/a; ./gradlew detektMain' // detektTest\n// all"), "sh 'curl https://x.org/a; ./gradlew detektMain' \n");
    }

    #[test]
    fn line_comments_are_not_read() {
        assert_eq!(strip_line_comments("minSdk = 21 // was 19\n// minSdk = 19\nurl = \"http://x\""), "minSdk = 21 \n\nurl = \"http://x\"");
    }

    #[test]
    fn a_manifest_states_min_sdk_in_uses_sdk() {
        assert_eq!(manifest_min_sdk("<manifest><uses-sdk android:minSdkVersion=\"21\" android:targetSdkVersion=\"34\"/></manifest>"), Some(21));
        assert_eq!(manifest_min_sdk("<manifest><uses-sdk android:targetSdkVersion=\"34\"/></manifest>"), None);
        assert_eq!(manifest_min_sdk("<manifest/>"), None);
    }

    #[test]
    fn plugins_are_applied_by_id_alias_or_apply_but_not_apply_false() {
        let ids = &["org.jlleitschuh.gradle.ktlint"];
        let acc = vec!["libs.plugins.ktlint".to_string()];
        assert_eq!(applies("plugins {\n    id(\"org.jlleitschuh.gradle.ktlint\")\n}", ids, &acc), Some(false));
        assert_eq!(applies("plugins {\n    id 'org.jlleitschuh.gradle.ktlint' version '12.1.0'\n}", ids, &acc), Some(false));
        assert_eq!(applies("plugins {\n    alias(libs.plugins.ktlint)\n}", ids, &acc), Some(false));
        assert_eq!(applies("plugins {\n    alias libs.plugins.ktlint\n}", ids, &acc), Some(false));
        assert_eq!(applies("subprojects {\n    apply(plugin = \"org.jlleitschuh.gradle.ktlint\")\n}", ids, &acc), Some(true));
        assert_eq!(applies("subprojects {\n    apply plugin: 'org.jlleitschuh.gradle.ktlint'\n}", ids, &acc), Some(true));
        assert_eq!(applies("plugins {\n    alias(libs.plugins.ktlint) apply false\n    id(\"org.jlleitschuh.gradle.ktlint\") apply false\n}", ids, &acc), None);
        assert_eq!(applies("plugins {\n    alias(libs.plugins.ktlint.gradle)\n}", ids, &acc), None);
        assert_eq!(applies("dependencies { classpath(\"org.jlleitschuh.gradle:ktlint-gradle:12.1.0\") }", ids, &acc), None);
    }

    #[test]
    fn detekt_configs_named_by_a_script() {
        let root = std::env::temp_dir().join(format!("dittomark-init-named-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for f in ["quality/detekt-config.yml", "config/detekt/base.yml", "config/detekt/compose.yml", "app/detekt.yml"] {
            std::fs::create_dir_all(root.join(f).parent().unwrap()).unwrap();
            std::fs::write(root.join(f), "style:\n").unwrap();
        }
        let named = |text: &str, dir: &str| named_detekt_configs(text, dir, &root);
        assert_eq!(named("detekt {\n    config.setFrom(files(\"$rootDir/quality/detekt-config.yml\"))\n}", ""), ["quality/detekt-config.yml"]);
        assert_eq!(named("detekt {\n    config.setFrom(\n        files(\"${rootDir}/config/detekt/base.yml\", \"$rootDir/config/detekt/compose.yml\")\n    )\n}", "app"), ["config/detekt/base.yml", "config/detekt/compose.yml"]);
        assert_eq!(named("detekt {\n    config = files('../quality/detekt-config.yml')\n}", "app"), ["quality/detekt-config.yml"]);
        assert_eq!(named("detekt {\n    config = rootProject.files(\"config/detekt/base.yml\")\n}", "app"), ["config/detekt/base.yml"]);
        assert_eq!(named("detekt { config.from(\"detekt.yml\") }", "app"), ["app/detekt.yml"]);
        // Groovy's `config files(…)`.
        assert_eq!(named("detekt {\n    config files(\"$projectDir/detekt.yml\")\n}", "app"), ["app/detekt.yml"]);
        // Not there, another variable, another `config`, or a comparison.
        assert!(named("detekt { config.setFrom(files(\"missing.yml\")) }", "").is_empty());
        assert!(named("detekt { config.setFrom(files(\"$buildDir/detekt.yml\")) }", "").is_empty());
        assert!(named("lint { lintConfig = file(\"config/detekt/base.yml\") }", "").is_empty());
        assert!(named("if (config == \"config/detekt/base.yml\") {}", "").is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_dittomark_toml_names_its_baseline() {
        assert_eq!(baseline_key("# x\nbaseline = \"config/dittomark/baseline.txt\"\n\n[detekt]\n"), Some("config/dittomark/baseline.txt".to_string()));
        assert_eq!(baseline_key("baseline = \"b.txt\" # the old one\n"), Some("b.txt".to_string()));
        assert_eq!(baseline_key("[lint]\nbaseline = \"lint-baseline.xml\"\n"), None);
        assert_eq!(baseline_key("# baseline = \"x\"\n"), None);
    }
}
