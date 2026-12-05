//! The lint checks that resolve names and types (`rules::lint::types`), against the real lint.
//!
//! `tests/fixtures/lint-types/<module>/<case>/` is a project in lint's command-line layout with
//! lint's own report of it beside it (`expected.xml`, written by `tools/lint/oracle.sh`).
//! dittomark may leave a finding to lint where it cannot resolve (`missed.txt` holds how many it
//! is known to; more is a regression), but must never report one lint does not, nor at another
//! place or with another message.
//!
//! Needs the libraries the reports were made against: `DITTOMARK_TEST_LINT_CLASSPATH` names a
//! file listing the SDK's `android.jar` (of the platform `oracle.sh` compiled against, with its
//! `data/` beside it), kotlin-stdlib's jar, and the jars the cases name in `requires.txt` (the
//! start of a jar's file name per line). Skipped without it; a case whose libraries are not
//! listed is skipped too.
//!
//! Each case runs three times: reading the libraries and keeping nothing, reading them and
//! keeping what was read, and from what was kept. The three must find the same, and the third
//! must open no archive.

use dittomark::config::Config;
use dittomark::engine::{Engine, Run};
use dittomark::oracle;
use std::path::{Path, PathBuf};

fn dirs(p: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = match std::fs::read_dir(p) {
        Ok(rd) => rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect(),
        Err(_) => Vec::new(),
    };
    v.sort();
    v
}

/// `android:minSdkVersion` of the fixture's manifest, if it has one.
fn manifest_min_sdk(root: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(root.join("AndroidManifest.xml")).ok()?;
    let at = text.find("minSdkVersion=\"")? + "minSdkVersion=\"".len();
    text[at..].split('"').next()?.parse().ok()
}

/// `android:targetSdkVersion` of the fixture's manifest, if it has one.
fn manifest_target_sdk(root: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(root.join("AndroidManifest.xml")).ok()?;
    let at = text.find("targetSdkVersion=\"")? + "targetSdkVersion=\"".len();
    text[at..].split('"').next()?.parse().ok()
}

#[test]
fn lint_type_fixtures_never_over_report() {
    let Some(cp) = std::env::var_os("DITTOMARK_TEST_LINT_CLASSPATH") else {
        println!("lint type fixtures: skipped (DITTOMARK_TEST_LINT_CLASSPATH is not set)");
        return;
    };
    let cp_text = std::fs::read_to_string(&cp).unwrap_or_default();
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lint-types");
    let modules = dittomark::rules::lint::modules();
    let kept = std::env::temp_dir().join(format!("dittomark-test-{}-lint-types", std::process::id()));
    let _ = std::fs::remove_dir_all(&kept);
    let mut failures = Vec::new();
    let (mut ran, mut both, mut missed) = (0, 0, 0);
    for module_dir in dirs(&base) {
        let module = module_dir.file_name().unwrap().to_string_lossy().to_string();
        let Some((_, issues, true)) = modules.iter().find(|(m, _, _)| *m == module) else { continue };
        let only: Vec<String> = issues.iter().map(|m| m.id.to_string()).collect();
        for case in dirs(&module_dir).into_iter().filter(|c| c.join("expected.xml").is_file()) {
            let name = format!("{module}/{}", case.file_name().unwrap().to_string_lossy());
            let requires = std::fs::read_to_string(case.join("requires.txt")).unwrap_or_default();
            let lacking: Vec<&str> = requires.lines().map(str::trim).filter(|r| !r.is_empty() && !cp_text.lines().any(|l| Path::new(l.trim()).file_name().is_some_and(|n| n.to_string_lossy().starts_with(r)))).collect();
            if !lacking.is_empty() {
                println!("lint type fixtures: {name} skipped (the classpath has no {})", lacking.join(", "));
                continue;
            }
            ran += 1;
            let run_with = |lib_cache: Option<&Path>| {
                let toml = case.join("dittomark.toml");
                let mut cfg = if toml.is_file() { Config::load(case.clone(), &toml).unwrap() } else { Config::new(case.clone()) };
                cfg.only = only.clone();
                cfg.detekt_enabled = false;
                for f in ["expected.xml", "missed.txt", "requires.txt", "dittomark.toml"] {
                    cfg.exclude.push(f.into());
                }
                if let (false, Some(sdk)) = (cfg.min_sdk_known, manifest_min_sdk(&case)) {
                    cfg.min_sdk = sdk;
                    cfg.min_sdk_known = true;
                }
                if cfg.target_sdk.is_none() {
                    cfg.target_sdk = manifest_target_sdk(&case);
                }
                cfg.read_classpath_file(Path::new(&cp));
                cfg.lib_cache = lib_cache.map(Path::to_path_buf);
                let engine = Engine::new(cfg);
                let run = engine.run();
                (engine, run)
            };
            let found = |run: &Run| run.findings.iter().map(|f| (f.rule, f.file, f.line, f.col, f.msg.clone())).collect::<Vec<_>>();
            let (engine, run) = run_with(None);
            let (_, cold) = run_with(Some(&kept));
            let (_, warm) = run_with(Some(&kept));
            if found(&cold) != found(&run) || found(&warm) != found(&run) {
                failures.push(format!("{name}: the findings differ with the libraries kept between runs ({} plain, {} keeping, {} from what was kept)\n", run.findings.len(), cold.findings.len(), warm.findings.len()));
            }
            if warm.stats.lib_opened {
                failures.push(format!("{name}: the second run read the libraries again\n"));
            }
            let expected = oracle::read_lint(&case.join("expected.xml"), &case, Some("")).unwrap();
            let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
            let allowed: u32 = std::fs::read_to_string(case.join("missed.txt")).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
            let mut case_missed = 0;
            let mut out = String::new();
            for (r, p) in &oracle::compare(&run, &expected, &active, false) {
                both += p.both;
                missed += p.missed;
                case_missed += p.missed as u32;
                if p.extra != 0 || p.same_col != p.both || p.same_msg != p.both || p.same_sev != p.both {
                    out.push_str(&format!("  {r}: both {} missed {} extra {} col ok {} msg ok {} severity ok {}\n", p.both, p.missed, p.extra, p.same_col, p.same_msg, p.same_sev));
                    for e in p.extra_examples.iter().chain(&p.msg_examples).chain(&p.sev_examples) {
                        out.push_str(&format!("    {e}\n"));
                    }
                }
            }
            if case_missed > allowed {
                out.push_str(&format!("  missed {case_missed}, where missed.txt allows {allowed}\n"));
            }
            if !out.is_empty() {
                failures.push(format!("{name}\n{out}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&kept);
    println!("lint type fixtures: {ran} run, {both} findings decided, {missed} left to the real tool");
    assert!(failures.is_empty(), "lint type fixtures differ:\n{}", failures.join("\n"));
}
