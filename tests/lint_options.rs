//! lint's Gradle options (`lint { }`, or `[lint]` keys): which findings are reported, with which
//! severity, and whether the run fails.
//!
//! `tests/fixtures/lint/gradle_options/<case>/` is a small Android Gradle project (AGP 9.6.0-alpha02,
//! lint 32.6.0-alpha02) with the options under test, `expected.xml` (the XML report of a real
//! `./gradlew :app:lintDebug` of it, paths made relative to the project) and `expected-exit` (that
//! run's exit status). A case with a `greenlight.toml` states the options there instead of in its build
//! script (`[lint] gradle = false` keeps the build script out of it); its report is the real one of the
//! same options set in the build.

use greenlight::config::Config;
use greenlight::engine::Engine;
use greenlight::oracle;
use greenlight::rules::{Origin, Severity};
use std::collections::BTreeMap;
use std::path::Path;

fn sev(s: &str) -> Severity {
    match s.to_ascii_lowercase().as_str() {
        "fatal" | "error" => Severity::Error,
        "warning" => Severity::Warning,
        _ => Severity::Info,
    }
}

fn cases(base: &Path) -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(base).map(|r| r.flatten().map(|e| e.path()).filter(|p| p.join("expected.xml").is_file()).collect()).unwrap_or_default();
    v.sort();
    v
}

#[test]
fn lint_options_match_lint() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lint/gradle_options");
    let (mut ran, mut failures) = (0, Vec::new());
    for case in cases(&base) {
        let name = case.file_name().unwrap().to_string_lossy().to_string();
        ran += 1;
        let toml = case.join("greenlight.toml");
        let mut cfg = if toml.is_file() { Config::load(case.clone(), &toml).unwrap() } else { Config::new(case.clone()) };
        cfg.detekt_enabled = false;
        for x in ["expected.xml", "expected-exit", "greenlight.toml", "**/lint-baseline.xml", "**/lint.xml", "**/x.xml"] {
            cfg.exclude.push(x.into());
        }
        let engine = Engine::new(cfg);
        let run = engine.run();
        // What lint reported, less its own notes about the baseline file.
        let expected = oracle::read_lint(&case.join("expected.xml"), &case, Some("")).unwrap();
        let mut want: BTreeMap<(String, String, u32, u32, Severity), i32> = BTreeMap::new();
        for e in expected.iter().filter(|e| e.rule != "LintBaseline" && e.rule != "LintBaselineFixed") {
            *want.entry((e.rule.clone(), e.file.clone(), e.line, e.col, sev(&e.severity))).or_default() += 1;
        }
        let mut got: BTreeMap<(String, String, u32, u32, Severity), i32> = BTreeMap::new();
        for f in run.findings.iter().filter(|f| run.metas[f.rule as usize].origin == Origin::Lint) {
            *got.entry((run.metas[f.rule as usize].id.to_string(), run.files[f.file as usize].rel.clone(), f.line, f.col, run.severity(f))).or_default() += 1;
        }
        let mut diff = String::new();
        for (k, n) in &want {
            if got.get(k) != Some(n) {
                diff.push_str(&format!("  lint has {k:?} x{n}, greenlight {:?}\n", got.get(k)));
            }
        }
        for (k, n) in &got {
            if !want.contains_key(k) {
                diff.push_str(&format!("  only greenlight has {k:?} x{n}\n"));
            }
        }
        // The exit status: lint's, and the one greenlight's gate decides.
        let all: Vec<usize> = (0..run.findings.len()).collect();
        let fails = greenlight::lintopts::failing(&run, &engine.cfg, &all) > 0;
        let lint_fails = std::fs::read_to_string(case.join("expected-exit")).unwrap().trim() != "0";
        if fails != lint_fails {
            diff.push_str(&format!("  lint's run {} and greenlight's gate {}\n", if lint_fails { "fails" } else { "passes" }, if fails { "fails" } else { "passes" }));
        }
        if !diff.is_empty() {
            failures.push(format!("{name}\n{diff}"));
        }
    }
    eprintln!("lint option fixtures: {ran} run, {} differ", failures.len());
    assert!(failures.is_empty(), "fixtures that differ from lint:\n{}", failures.join("\n"));
}

/// `<option name="..." value="..."/>` of a module's `lint.xml`, of the `lint.xml`s above it and of
/// `lintConfig`, read the way lint's `Configuration.getOption` walks them: the module's own file
/// first, then its `lintConfig`, then the directories above, nearest first.
#[test]
fn lint_xml_options_follow_the_inheritance_chain() {
    let root = std::env::temp_dir().join(format!("greenlight-lint-options-chain-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let write = |rel: &str, text: &str| {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    write("settings.gradle.kts", "include(\":app\", \":lib\")\n");
    write("build.gradle.kts", "");
    write("app/build.gradle.kts", "android { lint { lintConfig = file(\"config/shared.xml\") } }\n");
    write("lib/build.gradle.kts", "");
    write("app/lint.xml", "<lint><issue id=\"Chained\"><option name=\"depth\" value=\"module\"/></issue></lint>\n");
    write(
        "app/config/shared.xml",
        "<lint><issue id=\"Chained\"><option name=\"depth\" value=\"config\"/><option name=\"from-config\" value=\"c\"/></issue></lint>\n",
    );
    write(
        "lint.xml",
        "<lint>\n  <issue id=\"Chained\"><option name=\"depth\" value=\"root\"/><option name=\"from-root\" value=\"r\"/></issue>\n  <issue id=\"all\"><option name=\"everywhere\" value=\"yes\"/></issue>\n</lint>\n",
    );
    write("app/src/main/kotlin/A.kt", "class A\n");
    write("lib/src/main/kotlin/B.kt", "class B\n");

    let mut cfg = Config::new(root.clone());
    cfg.detekt_enabled = false;
    greenlight::lintopts::scan(&mut cfg);
    let mut r = greenlight::lintopts::Resolver::new(&cfg);
    let app = "app/src/main/kotlin/A.kt";
    let lib = "lib/src/main/kotlin/B.kt";
    // The nearest file that sets an option wins: app/lint.xml, then lintConfig, then the root's.
    assert_eq!(r.option(app, "Chained", "depth").as_deref(), Some("module"));
    assert_eq!(r.option(app, "Chained", "from-config").as_deref(), Some("c"));
    assert_eq!(r.option(app, "Chained", "from-root").as_deref(), Some("r"));
    // A module without lint.xml of its own gets the root's.
    assert_eq!(r.option(lib, "Chained", "depth").as_deref(), Some("root"));
    assert_eq!(r.option(lib, "Chained", "from-config"), None);
    // `<issue id="all">` is for every issue; an issue without options falls back to it.
    assert_eq!(r.option(app, "Other", "everywhere").as_deref(), Some("yes"));
    assert_eq!(r.option(lib, "Chained", "everywhere").as_deref(), Some("yes"));
    assert_eq!(r.option(app, "Other", "depth"), None);
    let _ = std::fs::remove_dir_all(&root);
}

/// A `--config` / `[lint] config` file's options too (`Config::load_lint_xml`).
#[test]
fn lint_xml_options_load_into_the_configuration() {
    let root = std::env::temp_dir().join(format!("greenlight-lint-options-config-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("lint.xml"),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<lint>\n<issue id=\"UnsafeOptInUsageError\" severity=\"error\"><option name=\"opt-in\" value=\"com.example.Marker, com.example.Other\"/></issue>\n<issue id=\"X\"><option name=\"a\" value=\"1\"/></issue>\n<issue id=\"X\"><option name=\"a\" value=\"2\"/></issue>\n</lint>\n",
    )
    .unwrap();
    let mut cfg = Config::new(root.clone());
    cfg.load_lint_xml(&root.join("lint.xml")).unwrap();
    assert_eq!(cfg.lint_option("UnsafeOptInUsageError", "opt-in"), Some("com.example.Marker, com.example.Other"));
    // The severity of the same element is read as before.
    assert!(cfg.lint_issues.iter().any(|i| i.id == "UnsafeOptInUsageError" && i.severity == Some(Some(Severity::Error))));
    // Set in two elements of one file: the later one.
    assert_eq!(cfg.lint_option("X", "a"), Some("2"));
    assert_eq!(cfg.lint_option("X", "b"), None);
    assert_eq!(cfg.lint_option("Y", "a"), None);
    let _ = std::fs::remove_dir_all(&root);
}
