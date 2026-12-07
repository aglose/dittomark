//! A plugin built as a shared library (examples/example_plugin.rs, which `cargo test` builds) is
//! loaded at run time and its rule runs like any other: findings, options, `@Suppress`.

use dittomark::config::Config;
use dittomark::engine::Engine;
use std::path::{Path, PathBuf};

/// A directory's shared library named for the example: `libexample_plugin.so`, `.dylib`,
/// `example_plugin.dll` (Windows has no `lib` prefix), or the same with Cargo's hash after the name.
fn plugin_in(dir: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            (name.starts_with("libexample_plugin") && (name.ends_with(".so") || name.ends_with(".dylib"))) || (name.starts_with("example_plugin") && name.ends_with(".dll"))
        })
        .collect();
    // The name without a hash sorts first.
    found.sort();
    found.into_iter().next()
}

/// Where Cargo may have put the example, going by where it put this test:
/// - `target/<profile>/deps/plugin-…`: the example is in `target/<profile>/examples/`;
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

fn plugin_path() -> Option<PathBuf> {
    plugin_dirs().iter().find_map(|d| plugin_in(d))
}

static PLUGIN_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn a_plugin_runs_in_the_same_pass() {
    let _guard = PLUGIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(plugin) = plugin_path() else {
        // `cargo test` builds the example. Where the libraries are required (CI), a plugin that
        // is not there is a failure rather than a skip.
        let required = ["CI", "DITTOMARK_REQUIRE_CLASSPATH"].iter().any(|v| std::env::var(v).is_ok_and(|v| !matches!(v.trim(), "" | "0" | "false")));
        let looked: Vec<String> = plugin_dirs().iter().filter(|d| d.is_dir()).map(|d| d.display().to_string()).collect();
        assert!(!required, "the example plugin was not found, and CI or DITTOMARK_REQUIRE_CLASSPATH is set; looked in {looked:?}");
        eprintln!("a_plugin_runs_in_the_same_pass: skipped (example plugin not built; run `cargo build --release --examples`)");
        return;
    };
    let dir = std::env::temp_dir().join(format!("dittomark-plugin-test-{}", std::process::id()));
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

/// The rules of `examples/ported/` (`dittomark::api`), in the plugin: their type queries are
/// answered by the dittomark that loads it, and the XML detector reads the resource files it is
/// handed. They report what the same rules built into a `dittomark` report (`tests/ported_rules.rs`),
/// lint's issues as lint's.
#[test]
fn api_rules_run_in_a_plugin_with_types_and_xml() {
    let _guard = PLUGIN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(plugin) = plugin_path() else {
        let required = ["CI", "DITTOMARK_REQUIRE_CLASSPATH"].iter().any(|v| std::env::var(v).is_ok_and(|v| !matches!(v.trim(), "" | "0" | "false")));
        assert!(!required, "the example plugin was not found, and CI or DITTOMARK_REQUIRE_CLASSPATH is set");
        eprintln!("api_rules_run_in_a_plugin_with_types_and_xml: skipped (example plugin not built; run `cargo build --release --examples`)");
        return;
    };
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
