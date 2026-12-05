//! Every fixture under `tests/fixtures` is a small project with the real tool's report beside it
//! (`expected.xml`, made by detekt's or lint's own command line). dittomark must report exactly the
//! same findings: same rule, file, line, column and message.
//!
//! - `tests/fixtures/detekt/<RuleId>[-<variant>]/`: Kotlin files, an optional `config.yml`.
//! - `tests/fixtures/lint/<module>/<case>/`: a project in lint's command-line layout.
//!
//! A fixture may carry a `dittomark.toml` with the settings its real-tool run had (lint's
//! `check-test-sources`, a `[lint] config = "lint.xml"`, SDK levels): one `expected.xml` per case,
//! the case's options beside it.

use dittomark::config::Config;
use dittomark::engine::Engine;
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

/// Run one fixture; the differences, if any, as text. A known-gap case (its directory's name starts
/// with `gap-`) shows what dittomark deliberately does not report (lint's answer needs types there):
/// it may miss findings, but never report one lint does not, nor at another column or with
/// another message.
fn check(root: &Path, only: Vec<String>, detekt: bool, min_sdk: Option<u32>) -> Option<String> {
    let gap = root.file_name().is_some_and(|n| n.to_string_lossy().starts_with("gap-"));
    // A case's own settings (`dittomark.toml`: lint's `check-test-sources`, a `lint.xml`, SDK levels)
    // stand for the options its real-tool command line was run with.
    let toml = root.join("dittomark.toml");
    let mut cfg = if toml.is_file() { Config::load(root.to_path_buf(), &toml).unwrap() } else { Config::new(root.to_path_buf()) };
    cfg.only = only;
    // Only the rules of the tool that made expected.xml: lint and compose-rules share some ids
    // (ComposableNaming, CompositionLocalNaming).
    if detekt {
        cfg.lint_enabled = false;
    } else {
        cfg.detekt_enabled = false;
    }
    cfg.exclude.push("expected.xml".into());
    cfg.exclude.push("dittomark.toml".into());
    if detekt {
        cfg.detekt_all_rules = true;
        let yml = root.join("config.yml");
        if yml.is_file() {
            cfg.detekt = dittomark::yaml::parse(&std::fs::read_to_string(yml).unwrap());
            // detekt was run with `--config config.yml` and without
            // `--build-upon-default-config`: only that file's rules and settings exist.
            cfg.detekt_defaults = false;
        }
    }
    if let Some(sdk) = min_sdk {
        if !cfg.min_sdk_known {
            cfg.min_sdk = sdk;
            cfg.min_sdk_known = true;
        }
    }
    let expected_path = root.join("expected.xml");
    let expected = if detekt { oracle::read_detekt(&expected_path, root) } else { oracle::read_lint(&expected_path, root, "") }.ok()?;
    let engine = Engine::new(cfg);
    let run = engine.run();
    let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
    let table = oracle::compare(&run, &expected, &active, false);
    let mut out = String::new();
    for (rule, p) in &table {
        let wrong = if gap { p.extra != 0 || p.same_col != p.both || p.same_msg != p.both || p.same_sev != p.both } else { !p.exact() };
        if wrong {
            out.push_str(&format!(
                "  {rule}: both {} missed {} extra {} col ok {} msg ok {} severity ok {}\n",
                p.both, p.missed, p.extra, p.same_col, p.same_msg, p.same_sev
            ));
            for e in &p.sev_examples {
                out.push_str(&format!("    severity {e}\n"));
            }
            for e in &p.missed_examples {
                out.push_str(&format!("    missed  {e}\n"));
            }
            for e in &p.extra_examples {
                out.push_str(&format!("    extra   {e}\n"));
            }
            for e in &p.msg_examples {
                out.push_str(&format!("    message {e}\n"));
            }
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

/// Custom rule packs: `tests/fixtures/custom/<name>/` holds `rules.yml`, sources, and the report
/// of the tool the pack reproduces (detekt with the original plugin), `expected.xml`.
#[test]
fn custom_packs_match_their_originals() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/custom");
    let mut failures = Vec::new();
    for dir in dirs(&base) {
        let pack = dir.join("rules.yml");
        let loaded = dittomark::custom::load(&pack).unwrap();
        let examples = dittomark::custom::run_tests(&loaded);
        if !examples.is_empty() {
            failures.push(format!("{}: examples\n  {}", dir.display(), examples.join("\n  ")));
        }
        let ids: Vec<String> = loaded.tests.iter().map(|(id, _)| id.clone()).collect();
        let mut cfg = Config::new(dir.clone());
        cfg.only = ids;
        cfg.exclude = vec!["expected.xml".into(), "rules.yml".into()];
        cfg.rule_packs = vec![pack];
        let expected = oracle::read_detekt(&dir.join("expected.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
        for (rule, p) in oracle::compare(&run, &expected, &active, false) {
            if p.missed != 0 || p.extra != 0 || p.same_col != p.both || p.same_msg != p.both {
                failures.push(format!("{}: {rule} both {} missed {} extra {}", dir.display(), p.both, p.missed, p.extra));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// `android:minSdkVersion` of the fixture's manifest, if it has one.
fn manifest_min_sdk(root: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(root.join("AndroidManifest.xml")).ok()?;
    let at = text.find("minSdkVersion=\"")? + "minSdkVersion=\"".len();
    text[at..].split('"').next()?.parse().ok()
}

#[test]
fn detekt_fixtures_match_detekt() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detekt");
    let known: Vec<&str> = dittomark::rules::detekt::known().iter().filter(|(_, on)| *on).map(|(m, _)| m.id).collect();
    let (mut ran, mut failures) = (0, Vec::new());
    for dir in dirs(&base) {
        if !dir.join("expected.xml").is_file() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let rule = name.split('-').next().unwrap().to_string();
        if !known.contains(&rule.as_str()) {
            continue;
        }
        ran += 1;
        if let Some(diff) = check(&dir, vec![rule], true, None) {
            failures.push(format!("{name}\n{diff}"));
        }
    }
    eprintln!("detekt fixtures: {ran} run, {} differ", failures.len());
    assert!(failures.is_empty(), "fixtures that differ from detekt:\n{}", failures.join("\n"));
}

#[test]
fn lint_fixtures_match_lint() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/lint");
    let modules = dittomark::rules::lint::modules();
    let (mut ran, mut failures) = (0, Vec::new());
    for module_dir in dirs(&base) {
        let module = module_dir.file_name().unwrap().to_string_lossy().to_string();
        let Some((_, issues, true)) = modules.iter().find(|(m, _, _)| *m == module) else { continue };
        let only: Vec<String> = issues.iter().map(|m| m.id.to_string()).collect();
        // A case is a directory with an `expected.xml`; a directory without one groups cases.
        let mut cases = Vec::new();
        for d in dirs(&module_dir) {
            if d.join("expected.xml").is_file() {
                cases.push(d);
            } else {
                cases.extend(dirs(&d).into_iter().filter(|c| c.join("expected.xml").is_file()));
            }
        }
        for case in cases {
            ran += 1;
            // lint was run with the case's `lint.xml`: an issue it sets to `ignore` is off, so the
            // detector's `isEnabled` branches for that subset are what expected.xml shows.
            let mut only = only.clone();
            let lint_xml = case.join("lint.xml");
            if lint_xml.is_file() {
                let mut c = Config::new(case.clone());
                c.load_lint_xml(&lint_xml).unwrap();
                // `<issue id="all" severity="ignore"/>` turns off every issue not named on its own.
                let named = |id: &str| c.lint_issues.iter().find(|i| i.id == id).map(|i| i.severity);
                let all_off = named("all") == Some(Some(None));
                only.retain(|id| match named(id) {
                    Some(sev) => sev != Some(None),
                    None => !all_off,
                });
            }
            if let Some(diff) = check(&case, only, false, manifest_min_sdk(&case)) {
                failures.push(format!("{module}/{}\n{diff}", case.strip_prefix(&module_dir).unwrap().display()));
            }
        }
    }
    eprintln!("lint fixtures: {ran} run, {} differ", failures.len());
    assert!(failures.is_empty(), "fixtures that differ from lint:\n{}", failures.join("\n"));
}

/// Rules that resolve names and types: `tests/fixtures/types/<RuleId>/` holds detekt's own test
/// cases for the rule and the report of detekt run with `--analysis-mode full` against the Kotlin
/// standard library and the JDK. dittomark may leave a finding out where it cannot resolve
/// (`missed.txt` holds how many it is known to; more is a regression), but must never report
/// one detekt does not, nor at another place or with another message.
///
/// Needs the libraries: `DITTOMARK_TEST_CLASSPATH` names a file listing kotlin-stdlib's jar and
/// the JDK's `java.base.jmod`. Skipped without it. A fixture that needs another library says so
/// in `requires.txt`, and is skipped when the classpath does not have it.
///
/// Each rule runs three times: reading the libraries and keeping nothing, reading them and
/// keeping what was read, and from what was kept. The three must find the same.
#[test]
fn type_fixtures_never_over_report() {
    let Some(cp) = std::env::var_os("DITTOMARK_TEST_CLASSPATH") else {
        println!("types fixtures: skipped (DITTOMARK_TEST_CLASSPATH is not set)");
        return;
    };
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types");
    let mut failures = Vec::new();
    let (mut both, mut missed) = (0, 0);
    let kept = std::env::temp_dir().join(format!("dittomark-test-{}-fixtures", std::process::id()));
    let _ = std::fs::remove_dir_all(&kept);
    let cp_text = std::fs::read_to_string(&cp).unwrap_or_default();
    for dir in dirs(&base) {
        let rule = dir.file_name().unwrap().to_string_lossy().to_string();
        // `requires.txt`: libraries the fixture compiles against besides the standard library,
        // one part of a jar's file name per line. Without them on the classpath it is skipped.
        let requires = std::fs::read_to_string(dir.join("requires.txt")).unwrap_or_default();
        let lacking: Vec<&str> = requires.lines().map(str::trim).filter(|r| !r.is_empty() && !cp_text.lines().any(|l| Path::new(l.trim()).file_name().is_some_and(|n| n.to_string_lossy().contains(r)))).collect();
        if !lacking.is_empty() {
            println!("types fixtures: {rule} skipped (the classpath has no {})", lacking.join(", "));
            continue;
        }
        let run_with = |lib_cache: Option<&Path>| {
            let mut cfg = Config::new(dir.clone());
            cfg.only = vec![rule.clone()];
            cfg.lint_enabled = false;
            cfg.detekt_all_rules = true;
            cfg.exclude.push("expected.xml".into());
            cfg.read_classpath_file(Path::new(&cp));
            cfg.lib_cache = lib_cache.map(Path::to_path_buf);
            let engine = Engine::new(cfg);
            let run = engine.run();
            (engine, run)
        };
        let found = |run: &dittomark::engine::Run| run.findings.iter().map(|f| (f.rule, f.file, f.line, f.col, f.msg.clone())).collect::<Vec<_>>();
        let expected = oracle::read_detekt(&dir.join("expected.xml"), &dir).unwrap();
        let (engine, run) = run_with(None);
        let (_, cold) = run_with(Some(&kept));
        let (_, warm) = run_with(Some(&kept));
        if found(&cold) != found(&run) || found(&warm) != found(&run) {
            failures.push(format!("{rule}: the findings differ with the libraries kept between runs ({} plain, {} keeping, {} from what was kept)\n", run.findings.len(), cold.findings.len(), warm.findings.len()));
        }
        if cold.stats.lib_opened && !cold.stats.lib_saved {
            failures.push(format!("{rule}: the libraries were read and nothing was kept\n"));
        }
        if warm.stats.lib_opened || warm.stats.lib_cached == 0 {
            failures.push(format!("{rule}: the second run read the libraries again\n"));
        }
        let active = |id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| m.id == id && st.active);
        let allowed: u32 = std::fs::read_to_string(dir.join("missed.txt")).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        for (r, p) in &oracle::compare(&run, &expected, &active, false) {
            both += p.both;
            missed += p.missed;
            if p.extra != 0 || p.same_col != p.both || p.same_msg != p.both || p.missed as u32 > allowed {
                let mut out = format!("{r}: both {} missed {} (allowed {allowed}) extra {} col ok {} msg ok {}\n", p.both, p.missed, p.extra, p.same_col, p.same_msg);
                for e in p.extra_examples.iter().chain(&p.missed_examples).chain(&p.msg_examples) {
                    out.push_str(&format!("    {e}\n"));
                }
                failures.push(out);
            }
        }
    }
    let _ = std::fs::remove_dir_all(&kept);
    println!("types fixtures: {both} findings decided, {missed} left to the real tool");
    assert!(failures.is_empty(), "type fixtures differ:\n{}", failures.join("\n"));
}

/// `tests/fixtures/ktlint/<rule>[--<variant>]/`: Kotlin files, a `.editorconfig` (with `root = true`,
/// so nothing above the fixture counts), and ktlint 1.8.0's checkstyle report of them as
/// `expected.xml` (`tools/ktlint/run.sh lint --out expected.xml DIR`). `<rule>` is the id in the
/// `standard` rule set. The report holds every rule's findings; only the fixture's rule is
/// compared.
#[test]
fn ktlint_fixtures_match_ktlint() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ktlint");
    let known: Vec<&str> = dittomark::rules::ktlint::known().iter().filter(|(_, on)| *on).map(|(m, _)| m.id).collect();
    let (mut ran, mut failures) = (0, Vec::new());
    for dir in dirs(&base) {
        if !dir.join("expected.xml").is_file() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let rule = format!("standard:{}", name.split("--").next().unwrap());
        assert!(known.contains(&rule.as_str()), "{name}: {rule} is not implemented");
        ran += 1;
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec![rule.clone()];
        cfg.detekt_enabled = false;
        cfg.lint_enabled = false;
        cfg.ktlint_enabled = true;
        cfg.exclude.push("expected.xml".into());
        let expected = oracle::read_ktlint(&dir.join("expected.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let active = |id: &str| id == rule;
        for (r, p) in oracle::compare(&run, &expected, &active, false) {
            if !p.exact() {
                let mut s = format!("{name}: {r} both {} missed {} extra {} col ok {} msg ok {}\n", p.both, p.missed, p.extra, p.same_col, p.same_msg);
                for e in p.missed_examples.iter() {
                    s.push_str(&format!("    missed  {e}\n"));
                }
                for e in p.extra_examples.iter() {
                    s.push_str(&format!("    extra   {e}\n"));
                }
                for e in p.msg_examples.iter() {
                    s.push_str(&format!("    message {e}\n"));
                }
                failures.push(s);
            }
        }
    }
    eprintln!("ktlint fixtures: {ran} run, {} differ", failures.len());
    assert!(failures.is_empty(), "fixtures that differ from ktlint:\n{}", failures.join("\n"));
}
