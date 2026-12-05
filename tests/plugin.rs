//! A plugin built as a shared library (examples/example_plugin.rs, which `cargo test` builds) is
//! loaded at run time and its rule runs like any other: findings, options, `@Suppress`.

use dittomark::config::Config;
use dittomark::engine::Engine;
use std::path::{Path, PathBuf};

/// A directory's shared library named for the example: `libexample_plugin.so`, `.dylib`, or the
/// same with Cargo's hash after the name.
fn plugin_in(dir: &Path) -> Option<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
            name.starts_with("libexample_plugin") && (name.ends_with(".so") || name.ends_with(".dylib"))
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

#[test]
fn a_plugin_runs_in_the_same_pass() {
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
