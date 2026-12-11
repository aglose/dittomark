//! Custom detekt rules run from their Kotlin source, end to end: each case under
//! `tests/fixtures/rulesrc/<case>/` is a rule module, the code it checks, a detekt configuration
//! and the reports of the real detekt (`expected.xml`, and the baseline it wrote:
//! `baseline.xml`), made with `tools/rulesrc/oracle.sh` (`tests/fixtures/rulesrc/regen.sh`).
//! One greenlight run over the case must report exactly what detekt reported: same file, line,
//! column, message and severity, and nothing more.
//!
//! The cases are ignored until `rulesrc::run::EXECUTION` is on (the integrator turns it on once
//! the evaluator, the lowering and the PSI view are in): run them with
//! `cargo test --test rulesrc -- --ignored`.
//!
//! A case is a directory with a rule module (`rules/`, the key `rules` of `case.txt` says
//! otherwise), the input (`src/`), `detekt.yml` and `case.txt` (`version = 1.23.8 |
//! 2.0.0-alpha.7`, `also = 2.0.0-alpha.5`, `flags = --build-upon-default-config`, `config = ...`).
//! A `greenlight.toml` in the case is the project's own (the case of two detekt runs has one);
//! otherwise one is written from `case.txt`.

use greenlight::baseline_import;
use greenlight::config::Config;
use greenlight::engine::{Engine, Run};
use greenlight::oracle;
use greenlight::rulesrc::run::origin_is;
use greenlight::rules::Origin;
use std::path::{Path, PathBuf};

const IGNORE: &str = "until rulesrc::run::EXECUTION is on";

fn base() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rulesrc")
}

fn case_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(base()).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("expected.xml").is_file()).collect();
    v.sort();
    v
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(e.file_name()));
        } else {
            std::fs::copy(&p, to.join(e.file_name())).unwrap();
        }
    }
}

/// A `key = value` of `case.txt`, the last one.
fn key(dir: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(dir.join("case.txt")).ok()?;
    text.lines().filter_map(|l| l.strip_prefix(key)?.trim_start().strip_prefix('=').map(|v| v.trim().to_string())).last()
}

/// The case in a project of its own: a copy, with its `greenlight.toml`.
fn project(case: &Path, version: &str) -> PathBuf {
    let name = case.file_name().unwrap().to_string_lossy().into_owned();
    let root = std::env::temp_dir().join(format!("greenlight-rulesrc-{}-{name}-{version}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    copy_dir(case, &root);
    let root = greenlight::paths::canonical(&root).unwrap();
    if !root.join("greenlight.toml").is_file() {
        let rules = key(case, "rules").unwrap_or_else(|| "rules".into());
        let config = key(case, "config").unwrap_or_else(|| "detekt.yml".into());
        let upon = key(case, "flags").is_some_and(|f| f.contains("--build-upon-default-config"));
        // The module is a directory of its own, or (the template's layout) the case itself: then
        // its `src/main` is the rule sources, not an input.
        let module = if rules == "." { "src/main".to_string() } else { rules.clone() };
        let mut toml = format!("exclude = [\"{module}/**\", \"*.xml\", \"*.txt\", \"*.yml\", \"*.md\", \"LICENSE\"]\n\n[detekt]\nconfig = \"{config}\"\nbuild-upon-default-config = {upon}\nrule-sources = [\"{rules}\"]\n");
        if version.starts_with("2.0.0-alpha") {
            toml.push_str(&format!("config-version = \"{version}\"\n"));
        }
        std::fs::write(root.join("greenlight.toml"), toml).unwrap();
    }
    root
}

fn engine(root: &Path) -> Engine {
    let mut cfg = Config::load(root.to_path_buf(), &root.join("greenlight.toml")).unwrap();
    cfg.lint_enabled = false;
    cfg.ktlint_enabled = false;
    let engine = Engine::new(cfg);
    assert!(engine.config_errors.is_empty(), "{:?}", engine.config_errors);
    engine
}

/// Every `expected*.xml` of a case with the detekt release that wrote it and its baseline.
fn variants(case: &Path) -> Vec<(String, PathBuf, Option<PathBuf>)> {
    let version = key(case, "version").unwrap_or_else(|| "2.0.0-alpha.7".into());
    let mut out = vec![(version, case.join("expected.xml"), Some(case.join("baseline.xml")).filter(|p| p.is_file()))];
    let mut also: Vec<String> = std::fs::read_to_string(case.join("case.txt")).unwrap_or_default().lines().filter_map(|l| l.strip_prefix("also")?.trim_start().strip_prefix('=').map(|v| v.trim().to_string())).collect();
    also.sort();
    for v in also {
        out.push((v.clone(), case.join(format!("expected-{v}.xml")), Some(case.join(format!("baseline-{v}.xml"))).filter(|p| p.is_file())));
    }
    out
}

/// greenlight's findings against the real detekt's: a failure message per difference.
fn differences(run: &Run, expected: &[oracle::Expected], label: &str) -> Vec<String> {
    let table = oracle::compare(run, expected, &|_| true, true);
    let mut out = Vec::new();
    let (mut both, mut missed, mut extra) = (0, 0, 0);
    for (rule, p) in &table {
        both += p.both;
        missed += p.missed;
        extra += p.extra;
        if !p.exact() {
            out.push(format!("{label}: {rule}: both {} missed {} extra {} col ok {} msg ok {} severity ok {}\n  missed {:?}\n  extra {:?}", p.both, p.missed, p.extra, p.same_col, p.same_msg, p.same_sev, p.missed_examples, p.extra_examples));
        }
    }
    if both as usize != expected.len() || missed != 0 || extra != 0 {
        out.push(format!("{label}: {} expected, {both} matched, {missed} missed, {extra} extra", expected.len()));
    }
    out
}

/// The baseline detekt wrote for the case's findings, imported: every entry of it names a finding
/// greenlight reports (by file name, rule and signature).
fn baseline_failures(root: &Path, engine: &Engine, run: &Run, baseline: &Path, label: &str) -> Vec<String> {
    let active = |o: Origin, id: &str| engine.metas.iter().zip(&engine.states).any(|(m, st)| origin_is(m, o) && m.id == id && st.active);
    let out = root.join("imported-baseline.xml");
    let _ = std::fs::remove_file(&out);
    match baseline_import::import(run, root, &[baseline.to_string_lossy().into_owned()], &out, &active) {
        Ok(r) if r.unmatched == 0 && r.matched > 0 => Vec::new(),
        Ok(r) => vec![format!("{label}: baseline: {} read, {} matched, {} unmatched\n{}", r.read, r.matched, r.unmatched, r.text)],
        Err(e) => vec![format!("{label}: baseline: {e}")],
    }
}

fn check_case(case: &Path) -> Vec<String> {
    let mut failures = Vec::new();
    for (version, expected_xml, baseline) in variants(case) {
        let label = format!("{} ({version})", case.file_name().unwrap().to_string_lossy());
        let root = project(case, &version);
        let expected = oracle::read_detekt(&root.join(expected_xml.file_name().unwrap()), &root).unwrap();
        let engine = engine(&root);
        let run = engine.run();
        failures.extend(differences(&run, &expected, &label));
        let warnings = engine.cfg.rulesrc_session.warnings();
        if !warnings.is_empty() {
            failures.push(format!("{label}: a source rule stopped: {warnings:?}"));
        }
        if let Some(b) = baseline {
            let copy = root.join(b.file_name().unwrap());
            failures.extend(baseline_failures(&root, &engine, &run, &copy, &label));
        }
    }
    failures
}

fn case(name: &str) {
    let dir = base().join(name);
    assert!(dir.join("expected.xml").is_file(), "no case {name}");
    let failures = check_case(&dir);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_cases_are_all_listed_here() {
    let names: Vec<String> = case_dirs().iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["aws-toolkit-jetbrains", "detekt-custom-rule-template", "detekt-sets", "element-x-style", "kts-scripts", "suppress-config", "v1-module", "v2-module"]);
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn element_x_style_rules_report_what_detekt_reports() {
    let _ = IGNORE;
    case("element-x-style");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn a_2x_module_matches_detekt_alpha_7_and_alpha_5() {
    case("v2-module");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn a_1x_module_matches_detekt_1_23() {
    case("v1-module");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn kts_script_files_are_checked_as_detekt_checks_them() {
    case("kts-scripts");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn detekt_sets_give_source_rules_each_sets_configuration() {
    case("detekt-sets");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn suppress_aliases_excludes_includes_and_severity_follow_detekt() {
    case("suppress-config");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn the_custom_rule_template_runs_unmodified() {
    case("detekt-custom-rule-template");
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn a_provider_only_the_other_generation_lists_is_not_loaded() {
    // Real detekt 2.x reports nothing for the 1.x-only registration (`expected.xml` has no finding):
    // nor does greenlight, and it does not hand the rules to the JVM run either.
    case("aws-toolkit-jetbrains");
}

/// A project of a rule module and its input, for the cases with no oracle.
fn synthetic(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("greenlight-rulesrc-synthetic-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    for (path, text) in files {
        let p = root.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    greenlight::paths::canonical(&root).unwrap()
}

const SYNTH_RULES: &str = r#"package com.example.rules

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass

class Provider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Synth")
    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::EveryClass, ::Explodes))
}

class EveryClass(config: Config) : Rule(config, "Reports every class") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        report(Finding(Entity.atName(klass), "class ${klass.name}"))
    }
}

class Explodes(config: Config) : Rule(config, "Throws on one class") {
    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        if (klass.name == "Bad") error("boom")
        report(Finding(Entity.atName(klass), "fine ${klass.name}"))
    }
}
"#;

const SYNTH_CONFIG: &str = "Synth:\n  active: true\n  EveryClass:\n    active: true\n  Explodes:\n    active: true\n";

fn synthetic_project(name: &str, sources: &[(&str, &str)]) -> PathBuf {
    let mut files: Vec<(&str, &str)> = vec![
        ("rules/src/main/kotlin/com/example/rules/Rules.kt", SYNTH_RULES),
        ("rules/src/main/resources/META-INF/services/dev.detekt.api.RuleSetProvider", "com.example.rules.Provider\n"),
        ("detekt.yml", SYNTH_CONFIG),
        ("greenlight.toml", "exclude = [\"rules/**\"]\n\n[detekt]\nconfig = \"detekt.yml\"\nbuild-upon-default-config = false\nrule-sources = [\"rules\"]\n"),
    ];
    files.extend_from_slice(sources);
    synthetic(name, &files)
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn a_rule_that_stops_on_one_file_loses_all_its_findings_and_warns_once() {
    let root = synthetic_project("stop", &[("src/A.kt", "class Good\n"), ("src/B.kt", "class Bad\n"), ("src/C.kt", "class AlsoGood\n")]);
    let engine = engine(&root);
    let run = engine.run();
    let by_rule = |id: &str| run.findings.iter().filter(|f| run.metas[f.rule as usize].id == id).count();
    assert_eq!(by_rule("Explodes"), 0, "a stopped rule reports nothing, anywhere");
    assert_eq!(by_rule("EveryClass"), 3, "the other rules of the module run on");
    let warnings = engine.cfg.rulesrc_session.warnings();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].starts_with("rule sources: Synth > Explodes stopped on "), "{}", warnings[0]);
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn a_file_with_syntax_errors_is_not_run() {
    let root = synthetic_project("syntax", &[("src/A.kt", "class Good\n"), ("src/Broken.kt", "class Broken {\n    fun (\n")]);
    let engine = engine(&root);
    let run = engine.run();
    let files: Vec<&str> = run.findings.iter().filter(|f| run.metas[f.rule as usize].id == "EveryClass").map(|f| run.files[f.file as usize].rel.as_str()).collect();
    assert_eq!(files, ["src/A.kt"]);
    assert!(engine.cfg.rulesrc_session.warnings().is_empty());
}

#[test]
#[ignore = "until rulesrc::run::EXECUTION is on"]
fn a_stop_in_a_detekt_set_run_drops_the_rule_everywhere_and_warns_once() {
    let toml = "exclude = [\"rules/**\"]\n\n[detekt]\nconfig = \"detekt.yml\"\nbuild-upon-default-config = false\nrule-sources = [\"rules\"]\n\n[[detekt.sets]]\ninclude = [\"src/other/**\"]\nconfig = \"detekt.yml\"\n";
    let root = synthetic_project("sets-stop", &[("src/A.kt", "class Good\n"), ("src/other/B.kt", "class Bad\n")]);
    std::fs::write(root.join("greenlight.toml"), toml).unwrap();
    let engine = engine(&root);
    let run = engine.run();
    assert_eq!(run.findings.iter().filter(|f| run.metas[f.rule as usize].id == "Explodes").count(), 0);
    assert_eq!(engine.cfg.rulesrc_session.warnings().len(), 1);
}
