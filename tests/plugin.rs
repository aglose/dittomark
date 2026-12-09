//! A plugin built as a shared library (examples/example_plugin.rs, which `cargo test` builds) is
//! loaded at run time and its rule runs like any other: findings, options, `@Suppress`.
//!
//! And the plugin interface's compatibility rules (`src/plugin.rs`, docs/CUSTOM-RULES.md section
//! 3), on plugins built the ways `export_plugin!` never builds one (examples/abi/): for another
//! interface version, and with an older, a newer and an empty extension.

use greenlight::config::Config;
use greenlight::engine::Engine;
use greenlight::rules::{LintCheck, Origin};
use std::path::{Path, PathBuf};
use std::process::Command;

const BIN: &str = env!("CARGO_BIN_EXE_greenlight");

/// A directory's shared library built from the example `name`: `lib<name>.so`, `.dylib`,
/// `<name>.dll` (Windows has no `lib` prefix), or the same with Cargo's hash after the name.
fn library_in(dir: &Path, name: &str) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let file = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            let stem = match file.rsplit_once('.') {
                Some((stem, "so" | "dylib")) => stem.strip_prefix("lib"),
                Some((stem, "dll")) => Some(stem),
                _ => None,
            };
            stem.is_some_and(|s| s == name || s.strip_prefix(name).is_some_and(|hash| hash.starts_with('-')))
        })
        .collect();
    // The name without a hash sorts first.
    found.sort();
    found.into_iter().next()
}

/// Where Cargo may have put the examples, going by where it put this test:
/// - `target/<profile>/deps/plugin-…`: the examples are in `target/<profile>/examples/`;
/// - `target/<profile>/build/<package>/<hash>/out/plugin-…` (Cargo's newer layout): there, or in
///   another unit's `out/` beside this one's.
fn plugin_dirs() -> Vec<PathBuf> {
    let Ok(exe) = std::env::current_exe() else { return Vec::new() };
    let mut dirs: Vec<PathBuf> = exe.ancestors().skip(1).take(5).map(|d| d.join("examples")).collect();
    if let Some(package) = exe.ancestors().nth(3) {
        for unit in std::fs::read_dir(package).into_iter().flatten().flatten() {
            dirs.push(unit.path().join("out"));
            dirs.push(unit.path().join("out").join("examples"));
        }
    }
    dirs
}

/// The shared library of the example `name`, which `cargo test` builds. `None` (the test is
/// skipped) when it is not there, unless CI or GREENLIGHT_REQUIRE_CLASSPATH is set: there a plugin
/// that is not there is a failure rather than a skip.
fn example_library(name: &str, test: &str) -> Option<PathBuf> {
    let found = plugin_dirs().iter().find_map(|d| library_in(d, name));
    if found.is_none() {
        let required = ["CI", "GREENLIGHT_REQUIRE_CLASSPATH"].iter().any(|v| std::env::var(v).is_ok_and(|v| !matches!(v.trim(), "" | "0" | "false")));
        let looked: Vec<String> = plugin_dirs().iter().filter(|d| d.is_dir()).map(|d| d.display().to_string()).collect();
        assert!(!required, "the example {name} was not found, and CI or GREENLIGHT_REQUIRE_CLASSPATH is set; looked in {looked:?}");
        eprintln!("{test}: skipped (example {name} not built; run `cargo build --examples`)");
    }
    found
}

static PLUGIN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn a_plugin_runs_in_the_same_pass() {
    let _guard = PLUGIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(plugin) = example_library("example_plugin", "a_plugin_runs_in_the_same_pass") else { return };
    let dir = std::env::temp_dir().join(format!("greenlight-plugin-test-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/Jobs.kt"),
        "fun start() {\n    GlobalScope.launch { }\n    GlobalScope.async { 1 }\n}\n@Suppress(\"NoGlobalScopeLaunch\")\nfun ok() = GlobalScope.launch { }\n",
    )
    .unwrap();
    let run = |yaml: &str| {
        let mut cfg = Config::new(dir.clone());
        cfg.plugins = vec![plugin.clone()];
        cfg.only = vec!["NoGlobalScopeLaunch".into()];
        cfg.detekt_text = yaml.to_string();
        let engine = Engine::new(cfg);
        engine.run().findings.iter().map(|f| (f.line, f.col)).collect::<Vec<_>>()
    };
    assert_eq!(run(""), vec![(2, 5), (3, 5)]);
    assert_eq!(run("example-plugin:\n  NoGlobalScopeLaunch:\n    allowAsync: true\n"), vec![(2, 5)]);
}

/// The rules of `examples/ported/` (`greenlight::api`), in the plugin: their type queries are
/// answered by the greenlight that loads it, and the XML detector reads the resource files it is
/// handed. They report what the same rules built into a `greenlight` report (`tests/ported_rules.rs`),
/// lint's issues as lint's.
#[test]
fn api_rules_run_in_a_plugin_with_types_and_xml() {
    let _guard = PLUGIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(plugin) = example_library("example_plugin", "api_rules_run_in_a_plugin_with_types_and_xml") else { return };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ported");
    let mut cfg = Config::new(root);
    cfg.plugins = vec![plugin];
    cfg.only = ["DesignSystemComposable", "DesignSystemDialog", "NoInitBlockWithInject", "SemanticColorToken"].iter().map(|s| s.to_string()).collect();
    let run = Engine::new(cfg).run();
    let mut found: Vec<String> = run
        .findings
        .iter()
        .map(|f| format!("{}:{}:{} {} {:?}", run.files[f.file as usize].rel, f.line, f.col, run.metas[f.rule as usize].id, run.metas[f.rule as usize].origin))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            "app/src/main/java/com/example/Injected.kt:15:5 NoInitBlockWithInject Custom",
            "app/src/main/java/com/example/Injected.kt:6:5 NoInitBlockWithInject Custom",
            "app/src/main/java/com/example/Screens.kt:11:5 DesignSystemComposable Lint",
            "app/src/main/java/com/example/Screens.kt:12:5 DesignSystemComposable Lint",
            "app/src/main/java/com/example/Screens.kt:14:5 DesignSystemDialog Lint",
            "app/src/main/res/layout/screen.xml:12:28 SemanticColorToken Lint",
            "app/src/main/res/layout/screen.xml:24:19 SemanticColorToken Lint",
            "app/src/main/res/layout/screen.xml:7:25 SemanticColorToken Lint",
            "app/src/main/res/values/styles.xml:4:9 SemanticColorToken Lint",
        ]
    );
}

#[test]
fn plugin_ktlint_rule_honors_editorconfig_suppress_and_scripts() {
    let _guard = PLUGIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(plugin) = example_library("example_plugin", "plugin_ktlint_rule_honors_editorconfig_suppress_and_scripts") else { return };
    let dir = std::env::temp_dir().join(format!("greenlight-plugin-ktlint-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/disabled")).unwrap();
    std::fs::write(dir.join(".editorconfig"), "root = true\n\n[*.{kt,kts}]\nktlint_example_forbid_word = FIXME\n").unwrap();
    std::fs::write(dir.join("src/disabled/.editorconfig"), "[*.kt]\nktlint_example_no-todo = disabled\n").unwrap();
    std::fs::write(
        dir.join("src/Main.kt"),
        "// TODO: allowed\n// FIXME: flag me\nval keepSeparate = 1\n@Suppress(\"ktlint:example:no-todo\")\nfun ok() {\n    // FIXME: suppressed\n}\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/disabled/Off.kt"), "// FIXME: disabled by .editorconfig\n").unwrap();
    std::fs::write(dir.join("build.kts"), "// FIXME: script flagged\n").unwrap();

    let mut cfg = Config::new(dir.clone());
    cfg.plugins = vec![plugin];
    let run = Engine::new(cfg).run();
    let _ = std::fs::remove_dir_all(&dir);

    let mut found: Vec<String> = run
        .findings
        .iter()
        .filter(|f| run.metas[f.rule as usize].id == "example:no-todo")
        .map(|f| format!("{}:{}:{} {}", run.files[f.file as usize].rel, f.line, f.col, f.msg))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            "build.kts:1:4 Forbidden `FIXME` comment.",
            "src/Main.kt:2:4 Forbidden `FIXME` comment.",
        ]
    );
}

#[test]
fn plugin_project_detector_aggregates_facts_across_files_and_honors_suppress() {
    let _guard = PLUGIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(plugin) = example_library("example_plugin", "plugin_project_detector_aggregates_facts_across_files_and_honors_suppress") else { return };
    let dir = std::env::temp_dir().join(format!("greenlight-plugin-project-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/A.kt"), "class Shared\n@Suppress(\"ExampleDuplicateClass\")\nclass SuppressedDup\n").unwrap();
    std::fs::write(dir.join("src/B.kt"), "class Shared\nclass SuppressedDup\n").unwrap();
    std::fs::write(dir.join("src/C.kt"), "class UniqueOnly\n").unwrap();

    let mut cfg = Config::new(dir.clone());
    cfg.plugins = vec![plugin];
    cfg.lint_enabled = true;
    cfg.only = vec!["ExampleDuplicateClass".into()];
    let run = Engine::new(cfg).run();
    let _ = std::fs::remove_dir_all(&dir);

    let mut found: Vec<String> = run
        .findings
        .iter()
        .map(|f| format!("{}:{}:{} {} {}", run.files[f.file as usize].rel, f.line, f.col, run.metas[f.rule as usize].id, f.msg))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            "src/A.kt:1:7 ExampleDuplicateClass Duplicate class `Shared`.",
            "src/B.kt:1:7 ExampleDuplicateClass Duplicate class `Shared`.",
            "src/B.kt:2:7 ExampleDuplicateClass Duplicate class `SuppressedDup`.",
        ]
    );
}

#[test]
fn cli_import_ktlint_merges_sarif_and_checkstyle_into_check() {
    let dir = std::env::temp_dir().join(format!("greenlight-import-ktlint-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let dir = greenlight::paths::canonical(&dir).unwrap();
    std::fs::write(dir.join("src/A.kt"), "package p\nval a = 1;\n").unwrap();
    std::fs::write(dir.join("src/B.kt"), "package p\nval b = 2\n").unwrap();
    let xml_path = dir.join("ktlint.xml");
    let sarif_path = dir.join("ktlint.sarif");
    let out_json = dir.join("out.json");
    std::fs::write(
        &xml_path,
        "<checkstyle version=\"8.0\"><file name=\"src/A.kt\"><error line=\"2\" column=\"10\" severity=\"error\" message=\"Unnecessary semicolon\" source=\"standard:no-semi\" /></file></checkstyle>",
    )
    .unwrap();
    let dir_s = dir.to_string_lossy().replace('\\', "/");
    let uri = if dir_s.starts_with('/') { format!("file://{dir_s}/src/B.kt") } else { format!("file:///{dir_s}/src/B.kt") };
    std::fs::write(
        &sarif_path,
        format!(
            "{{\"version\":\"2.1.0\",\"runs\":[{{\"results\":[{{\"ruleId\":\"custom:no-foo\",\"level\":\"warning\",\"message\":{{\"text\":\"Custom ktlint message\"}},\"locations\":[{{\"physicalLocation\":{{\"artifactLocation\":{{\"uri\":\"{uri}\"}},\"region\":{{\"startLine\":2,\"startColumn\":5}}}}}}]}}]}}]}}"
        ),
    )
    .unwrap();

    let code = greenlight::cli::run(vec![
        "greenlight".into(),
        "check".into(),
        dir.to_string_lossy().into_owned(),
        "--only".into(),
        "EmptyClassFile".into(),
        "--import-ktlint".into(),
        xml_path.to_string_lossy().into_owned(),
        "--import-ktlint".into(),
        sarif_path.to_string_lossy().into_owned(),
        "--format".into(),
        "json".into(),
        "--output".into(),
        out_json.to_string_lossy().into_owned(),
        "--quiet".into(),
    ]);
    let json = std::fs::read_to_string(&out_json).unwrap();
    let _ = std::fs::remove_dir_all(&dir);

    assert_eq!(code, 1, "imported ktlint error should fail check: {json}");
    assert!(json.contains("\"rule\":\"standard:no-semi\""), "missing xml rule in {json}");
    assert!(json.contains("\"file\":\"src/A.kt\",\"line\":2,\"col\":10"), "missing A.kt loc in {json}");
    assert!(json.contains("\"rule\":\"custom:no-foo\""), "missing sarif rule in {json}");
    assert!(json.contains("\"file\":\"src/B.kt\",\"line\":2,\"col\":5"), "missing B.kt loc in {json}");
    assert!(json.contains("Custom ktlint message"), "missing sarif msg in {json}");
}

/// A project of one Kotlin file, for the probes of examples/abi/, whose rule reports the start of
/// every file it is handed.
fn probe_project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("greenlight-abi-{name}-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(dir.join("src/Probe.kt"), "fun probe() = Unit\n").unwrap();
    dir
}

/// What `AbiProbe` reported in `dir` with the plugin at `plugin` loaded: (line, column, origin).
fn probe(dir: &Path, plugin: &Path) -> Vec<(u32, u32, Origin)> {
    let mut cfg = Config::new(dir.to_path_buf());
    cfg.plugins = vec![plugin.to_path_buf()];
    cfg.only = vec!["AbiProbe".into()];
    let run = Engine::new(cfg).run();
    run.findings.iter().map(|f| (f.line, f.col, run.metas[f.rule as usize].origin)).collect()
}

/// A plugin built for another interface version is refused, with an error that names both
/// versions, and nothing of it is called but the function that says its version (everything else
/// of it aborts the process).
#[test]
fn a_plugin_of_another_interface_version_is_refused_cleanly() {
    let Some(plugin) = example_library("abi_plugin_mismatch", "a_plugin_of_another_interface_version_is_refused_cleanly") else { return };
    let other = greenlight::plugin::ABI + 1;
    let this = greenlight::plugin::ABI;
    let why = format!("a plugin for greenlight plugin interface version {other}, and this greenlight speaks version {this}: rebuild the plugin against a greenlight crate that speaks version {this}");
    let err = greenlight::plugin::load(&plugin).err().expect("refused");
    assert_eq!(err, format!("{}: {why}", plugin.display()));

    // The command line says so and stops, as for any bad configuration: an exit code (not a
    // crash), nothing checked.
    let dir = probe_project("mismatch");
    let out = Command::new(BIN).arg("check").arg(&dir).arg("--plugin").arg(&plugin).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "stderr: {stderr}");
    assert!(stderr.contains(&why), "stderr: {stderr}");
    assert!(!stderr.contains("abi-probe: the host called"), "stderr: {stderr}");

    // A library user's engine skips it (its `Config` was checked by `cli` first).
    assert_eq!(probe(&dir, &plugin), []);
}

/// A plugin built against an older extension, which ends after `origins`: the field it has is
/// read (a lint issue), the ones it does not take their defaults (`check` runs).
#[test]
fn an_older_extension_is_read_as_far_as_it_goes() {
    let Some(plugin) = example_library("abi_plugin_ext_older", "an_older_extension_is_read_as_far_as_it_goes") else { return };
    let p = greenlight::plugin::load(&plugin).unwrap();
    assert_eq!(p.issues().iter().map(|m| (m.id, m.origin)).collect::<Vec<_>>(), [("AbiProbe", Origin::Lint)]);
    assert!(p.wants_kt_file() && !p.wants_sem_file() && p.xml_kinds().is_empty());
    assert_eq!(probe(&probe_project("older"), &plugin), [(1, 1, Origin::Lint)]);
}

/// A plugin built against a newer extension, with fields after the ones this greenlight knows and
/// a kind of XML file it does not know: the fields it knows are read, the rest ignored (every hook
/// it must not call aborts).
#[test]
fn a_newer_extension_is_read_as_far_as_the_host_knows() {
    let Some(plugin) = example_library("abi_plugin_ext_newer", "a_newer_extension_is_read_as_far_as_the_host_knows") else { return };
    let p = greenlight::plugin::load(&plugin).unwrap();
    assert_eq!(p.issues().iter().map(|m| (m.id, m.origin)).collect::<Vec<_>>(), [("AbiProbe", Origin::Lint)]);
    assert!(p.wants_kt_file() && !p.wants_sem_file() && p.xml_kinds().is_empty());
    let dir = probe_project("newer");
    std::fs::create_dir_all(dir.join("src/main/res/layout")).unwrap();
    std::fs::write(dir.join("src/main/res/layout/main.xml"), "<LinearLayout/>\n").unwrap();
    assert_eq!(probe(&dir, &plugin), [(1, 1, Origin::Lint)]);
}

/// A plugin whose extension has size 0 runs as a plugin without one, whatever the rest of the
/// struct says: a custom rule, `check` called, no typed or XML hooks.
#[test]
fn an_empty_extension_is_no_extension() {
    let Some(plugin) = example_library("abi_plugin_ext_empty", "an_empty_extension_is_no_extension") else { return };
    let p = greenlight::plugin::load(&plugin).unwrap();
    assert_eq!(p.issues().iter().map(|m| (m.id, m.origin)).collect::<Vec<_>>(), [("AbiProbe", Origin::Custom)]);
    assert!(p.wants_kt_file() && !p.wants_sem_file() && p.xml_kinds().is_empty());
    assert_eq!(probe(&probe_project("empty"), &plugin), [(1, 1, Origin::Custom)]);
}
