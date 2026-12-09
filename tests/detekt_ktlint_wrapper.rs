use greenlight::config::Config;
use greenlight::engine::Engine;
use greenlight::rules::detekt::ktlint_wrapper;
use greenlight::rules::detekt_versions::DetektVersion;
use std::path::PathBuf;

fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dm-ktlint-wrapper-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (rel, body) in files {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, body).unwrap();
    }
    dir
}

#[test]
fn all_101_wrapper_rules_are_registered() {
    assert_eq!(ktlint_wrapper::METAS.len(), 101);
    let reg = greenlight::rules::Registry::builtin();
    let count = reg.kt.iter().filter(|r| r.meta().set == "ktlint").count();
    assert_eq!(count, 101, "expected every ktlint-wrapper rule to resolve in ktlint::by_id");
}

#[test]
fn inactive_without_ktlint_section_even_with_all_rules() {
    let dir = project(
        "no-section",
        &[("A.kt", "package a;\nimport java.util.*\nval x = 1;;\n")],
    );
    let mut cfg = Config::new(dir.clone());
    cfg.lint_enabled = false;
    cfg.detekt_all_rules = true;
    cfg.detekt = greenlight::yaml::parse("style:\n  active: true\n");
    let run = Engine::new(cfg).run();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(run.findings.iter().all(|f| run.metas[f.rule as usize].set != "ktlint"));
}

#[test]
fn wrapper_runs_file_node_token_gap_hooks_and_code_styles() {
    let kt = "package a\n\nimport java.util.Date\nimport org.example.Foo\n\nval ok = \"x\" //no-space\nval x = \"0123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789\"\nfun f() {\n  val badIndent = 1;\n}\nfun g(\n    a: Int,\n    b: Int,\n) = Unit\n";
    let dir = project("hooks", &[("A.kt", kt)]);

    // intellij_idea default: maxLineLength=120, trailing comma allowed, strict grouped import layout.
    let mut cfg = Config::new(dir.clone());
    cfg.lint_enabled = false;
    cfg.detekt_defaults = false;
    cfg.detekt = greenlight::yaml::parse(
        "ktlint:\n  active: true\n  code_style: 'intellij_idea'\n  CommentSpacing:\n    active: true\n  ImportOrdering:\n    active: true\n  Indentation:\n    active: true\n  MaximumLineLength:\n    active: true\n  NoSemicolons:\n    active: true\n  TrailingCommaOnDeclarationSite:\n    active: true\n",
    );
    let run = Engine::new(cfg).run();
    let ids: Vec<&str> = run.findings.iter().map(|f| run.metas[f.rule as usize].id).collect();
    assert!(ids.contains(&"CommentSpacing"), "gap hook missing: {ids:?}");
    assert!(ids.contains(&"ImportOrdering"), "node hook ImportOrdering missing: {ids:?}");
    assert!(ids.contains(&"Indentation"), "file hook Indentation missing: {ids:?}");
    assert!(ids.contains(&"NoSemicolons"), "token hook NoSemicolons missing: {ids:?}");
    assert!(!ids.contains(&"MaximumLineLength"), "108 chars should pass under intellij_idea 120: {ids:?}");
    assert!(!ids.contains(&"TrailingCommaOnDeclarationSite"), "trailing comma allowed under intellij_idea: {ids:?}");

    // android_studio: maxLineLength=100, trailing comma disallowed, '*' alphabetical import layout.
    let mut cfg2 = Config::new(dir.clone());
    cfg2.lint_enabled = false;
    cfg2.detekt_defaults = false;
    cfg2.detekt = greenlight::yaml::parse(
        "ktlint:\n  active: true\n  code_style: 'android_studio'\n  ImportOrdering:\n    active: true\n  MaximumLineLength:\n    active: true\n  TrailingCommaOnDeclarationSite:\n    active: true\n",
    );
    let run2 = Engine::new(cfg2).run();
    let _ = std::fs::remove_dir_all(&dir);
    let ids2: Vec<&str> = run2.findings.iter().map(|f| run2.metas[f.rule as usize].id).collect();
    assert!(ids2.contains(&"MaximumLineLength"), "108 chars should fail under android_studio 100: {ids2:?}");
    assert!(ids2.contains(&"TrailingCommaOnDeclarationSite"), "trailing comma should fail under android_studio: {ids2:?}");
    assert!(!ids2.contains(&"ImportOrdering"), "'*' layout under android_studio should allow import order: {ids2:?}");
}

#[test]
fn supports_detekt_suppressions_and_aliases() {
    let dir = project(
        "suppress",
        &[(
            "Sup.kt",
            "@file:Suppress(\"Indentation\")\n\npackage a\n\n@Suppress(\"MaxLineLength\")\nval line = \"01234567890123456789012345678901234567890123456789\"\n\n@Suppress(\"NoSemicolons\")\nfun f() {\n  val badIndentAndSemi = 1;\n}\n",
        )],
    );
    let mut cfg = Config::new(dir.clone());
    cfg.lint_enabled = false;
    cfg.detekt = greenlight::yaml::parse(
        "ktlint:\n  active: true\n  MaximumLineLength:\n    active: true\n    maxLineLength: 30\n  Indentation:\n    active: true\n  NoSemicolons:\n    active: true\n",
    );
    let run = Engine::new(cfg).run();
    let _ = std::fs::remove_dir_all(&dir);
    let ktlint_findings: Vec<_> = run
        .findings
        .iter()
        .filter(|f| run.metas[f.rule as usize].set == "ktlint")
        .map(|f| (run.metas[f.rule as usize].id, f.line, f.col))
        .collect();
    assert!(ktlint_findings.is_empty(), "expected all suppressed findings cleared, got {ktlint_findings:?}");
}

#[test]
fn alpha5_vs_alpha7_wrapper_differences() {
    let dir = project(
        "versions",
        &[(
            "Imports.kt",
            "package a\n\nimport java.util.Date\n\nval x = 1\n",
        )],
    );

    // Alpha.5: NoUnusedImports is active by default, ConditionWrapping exists, ContextParameterListWrapping warns.
    let mut cfg5 = Config::new(dir.clone());
    cfg5.lint_enabled = false;
    cfg5.detekt_version = DetektVersion::Alpha5;
    cfg5.detekt = greenlight::yaml::parse("ktlint:\n  active: true\n  ContextParameterListWrapping:\n    active: true\n");
    cfg5.check_detekt_rule_sets();
    assert!(cfg5.warnings.iter().any(|w| w.contains("ContextParameterListWrapping")));
    let run5 = Engine::new(cfg5).run();
    assert!(run5.findings.iter().any(|f| run5.metas[f.rule as usize].id == "NoUnusedImports"));

    // Alpha.7: NoUnusedImports is inactive by default, ConditionWrapping warns.
    let mut cfg7 = Config::new(dir.clone());
    cfg7.lint_enabled = false;
    cfg7.detekt_version = DetektVersion::Alpha7;
    cfg7.detekt = greenlight::yaml::parse("ktlint:\n  active: true\n  ConditionWrapping:\n    active: true\n");
    cfg7.check_detekt_rule_sets();
    assert!(cfg7.warnings.iter().any(|w| w.contains("ConditionWrapping")));
    let run7 = Engine::new(cfg7).run();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!run7.findings.iter().any(|f| run7.metas[f.rule as usize].id == "NoUnusedImports"));
}
