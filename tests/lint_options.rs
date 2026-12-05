//! lint's Gradle options (`lint { }`, or `[lint]` keys): which findings are reported, with which
//! severity, and whether the run fails.
//!
//! `tests/fixtures/lint/gradle_options/<case>/` is a small Android Gradle project (AGP 9.6.0-alpha02,
//! lint 32.6.0-alpha02) with the options under test, `expected.xml` (the XML report of a real
//! `./gradlew :app:lintDebug` of it, paths made relative to the project) and `expected-exit` (that
//! run's exit status). A case with a `dittomark.toml` states the options there instead of in its build
//! script (`[lint] gradle = false` keeps the build script out of it); its report is the real one of the
//! same options set in the build.

use dittomark::config::Config;
use dittomark::engine::Engine;
use dittomark::oracle;
use dittomark::rules::{Origin, Severity};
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
        let toml = case.join("dittomark.toml");
        let mut cfg = if toml.is_file() { Config::load(case.clone(), &toml).unwrap() } else { Config::new(case.clone()) };
        cfg.detekt_enabled = false;
        for x in ["expected.xml", "expected-exit", "dittomark.toml", "**/lint-baseline.xml", "**/lint.xml", "**/x.xml"] {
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
                diff.push_str(&format!("  lint has {k:?} x{n}, dittomark {:?}\n", got.get(k)));
            }
        }
        for (k, n) in &got {
            if !want.contains_key(k) {
                diff.push_str(&format!("  only dittomark has {k:?} x{n}\n"));
            }
        }
        // The exit status: lint's, and the one dittomark's gate decides.
        let all: Vec<usize> = (0..run.findings.len()).collect();
        let fails = dittomark::lintopts::failing(&run, &engine.cfg, &all) > 0;
        let lint_fails = std::fs::read_to_string(case.join("expected-exit")).unwrap().trim() != "0";
        if fails != lint_fails {
            diff.push_str(&format!("  lint's run {} and dittomark's gate {}\n", if lint_fails { "fails" } else { "passes" }, if fails { "fails" } else { "passes" }));
        }
        if !diff.is_empty() {
            failures.push(format!("{name}\n{diff}"));
        }
    }
    eprintln!("lint option fixtures: {ran} run, {} differ", failures.len());
    assert!(failures.is_empty(), "fixtures that differ from lint:\n{}", failures.join("\n"));
}
