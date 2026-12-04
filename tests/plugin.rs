//! A plugin built as a shared library (examples/example_plugin.rs, which `cargo test` builds) is
//! loaded at run time and its rule runs like any other: findings, options, `@Suppress`.

use dittomark::config::Config;
use dittomark::engine::Engine;
use std::path::PathBuf;

fn plugin_path() -> Option<PathBuf> {
    // target/<profile>/deps/plugin-… → target/<profile>/examples/
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?.parent()?.join("examples");
    ["libexample_plugin.dylib", "libexample_plugin.so"].iter().map(|n| dir.join(n)).find(|p| p.is_file())
}

#[test]
fn a_plugin_runs_in_the_same_pass() {
    let Some(plugin) = plugin_path() else {
        eprintln!("example plugin not built (cargo test builds examples; skipping)");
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
