//! `[[detekt.sets]]`: a separate detekt configuration for a separate set of files.
//!
//! Each case under `tests/fixtures/detekt-sets/<case>/` is a project with a `greenlight.toml`
//! naming the sets, and `expected.xml`: the reports of the real detekt, run once per file set with
//! that set's configuration (`make-expected.sh`), put together. One greenlight run over the whole
//! project must report exactly those findings: same file, line, column and message.

use greenlight::config::Config;
use greenlight::engine::Engine;
use greenlight::oracle;
use std::path::{Path, PathBuf};

fn cases() -> Vec<PathBuf> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detekt-sets");
    let mut v: Vec<PathBuf> = std::fs::read_dir(base).unwrap().flatten().map(|e| e.path()).filter(|p| p.join("expected.xml").is_file()).collect();
    v.sort();
    v
}

fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("greenlight-detekt-sets-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let p = dir.join(path);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    dir
}

#[test]
fn detekt_sets_match_one_real_run_per_set() {
    let (mut ran, mut failures) = (0, Vec::new());
    for dir in cases() {
        let mut cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
        cfg.lint_enabled = false;
        // A case made with a full analysis needs the libraries (as the types fixtures do).
        if dir.join("needs-classpath.txt").is_file() {
            let Some(cp) = std::env::var_os("GREENLIGHT_TEST_CLASSPATH") else {
                eprintln!("detekt sets: {} skipped (GREENLIGHT_TEST_CLASSPATH is not set)", dir.display());
                continue;
            };
            cfg.read_classpath_file(Path::new(&cp));
            cfg.lib_cache = None;
        }
        ran += 1;
        let expected = oracle::read_detekt(&dir.join("expected.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        assert!(engine.config_errors.is_empty(), "{:?}", engine.config_errors);
        let run = engine.run();
        // A rule only a set turns on is not on in the main run: compare every rule.
        let table = oracle::compare(&run, &expected, &|_| true, true);
        let (mut both, mut missed, mut extra) = (0, 0, 0);
        for (rule, p) in &table {
            both += p.both;
            missed += p.missed;
            extra += p.extra;
            if !p.exact() {
                failures.push(format!("{}: {rule}: both {} missed {} extra {} col ok {} msg ok {}\n{:?}\n{:?}", dir.display(), p.both, p.missed, p.extra, p.same_col, p.same_msg, p.missed_examples, p.extra_examples));
            }
        }
        let total = expected.len();
        if both != total as u32 || missed != 0 || extra != 0 {
            failures.push(format!("{}: {total} expected, {both} matched, {missed} missed, {extra} extra", dir.display()));
        }
    }
    eprintln!("detekt sets: {ran} run, {} differ", failures.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A file goes to the first set whose globs match it, and a file a set took is not checked by the
/// main configuration's rules.
#[test]
fn a_file_goes_to_the_first_matching_set_and_only_to_it() {
    let dir = project(
        "first",
        &[
            ("main.yml", "style:\n  MaxLineLength:\n    active: true\n    maxLineLength: 20\n"),
            ("loose.yml", "style:\n  MaxLineLength:\n    active: true\n    maxLineLength: 80\n"),
            ("strict.yml", "style:\n  MaxLineLength:\n    active: true\n    maxLineLength: 30\n"),
            (
                "greenlight.toml",
                "[detekt]\nconfig = \"main.yml\"\nbuild-upon-default-config = false\n[[detekt.sets]]\ninclude = [\"**/build.gradle.kts\"]\nconfig = \"loose.yml\"\n[[detekt.sets]]\ninclude = [\"**/*.kts\"]\nconfig = \"strict.yml\"\n",
            ),
            ("A.kt", "val a = \"0123456789012345678901234567890\"\n"),
            ("build.gradle.kts", "val a = \"0123456789012345678901234567890\"\n"),
            ("other.kts", "val a = \"0123456789012345678901234567890\"\n"),
        ],
    );
    let mut cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
    cfg.lint_enabled = false;
    let engine = Engine::new(cfg);
    assert!(engine.config_errors.is_empty(), "{:?}", engine.config_errors);
    let run = engine.run();
    let found: Vec<String> = run.findings.iter().map(|f| run.files[f.file as usize].rel.clone()).collect();
    // A.kt: main's 20; build.gradle.kts: the first set's 80 (not reported); other.kts: the second's 30.
    assert_eq!(found, vec!["A.kt", "other.kts"]);
}

/// `inherit = true` layers the set's files over the main configuration; without it a set shares
/// nothing with the main one.
#[test]
fn a_set_replaces_the_main_configuration_unless_it_inherits() {
    let toml = |inherit: &str| format!("[detekt]\nconfig = \"main.yml\"\nbuild-upon-default-config = false\n[[detekt.sets]]\ninclude = [\"**/*.kts\"]\nconfig = \"set.yml\"\n{inherit}");
    let files = |inherit: &str| {
        vec![
            ("main.yml", "style:\n  MaxLineLength:\n    active: true\n    maxLineLength: 20\n  WildcardImport:\n    active: true\n".to_string()),
            ("set.yml", "style:\n  MaxLineLength:\n    maxLineLength: 30\n".to_string()),
            ("greenlight.toml", toml(inherit)),
            ("a.kts", "import java.io.*\nval a = \"0123456789012345678901234567890\"\n".to_string()),
        ]
    };
    let run = |name: &str, inherit: &str| {
        let owned = files(inherit);
        let refs: Vec<(&str, &str)> = owned.iter().map(|(a, b)| (*a, b.as_str())).collect();
        let dir = project(name, &refs);
        let mut cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
        cfg.lint_enabled = false;
        let engine = Engine::new(cfg);
        let run = engine.run();
        run.findings.iter().map(|f| (run.metas[f.rule as usize].id, f.line)).collect::<Vec<_>>()
    };
    // Replacing: the set's file turns nothing on.
    assert_eq!(run("replace", ""), vec![]);
    // Inheriting: the main file's rules are on, with the set's maximum.
    assert_eq!(run("inherit", "inherit = true\n"), vec![("WildcardImport", 1), ("MaxLineLength", 2)]);
}

fn load_error(name: &str, files: &[(&str, &str)]) -> String {
    let dir = project(name, files);
    match Config::load(dir.clone(), &dir.join("greenlight.toml")) {
        // (`/`-separated, so the messages read the same on Windows.)
        Err(e) => e.replace(dir.to_str().unwrap(), "<dir>").replace('\\', "/"),
        Ok(cfg) => {
            let engine = Engine::new(cfg);
            engine.config_errors.join("\n").replace(dir.to_str().unwrap(), "<dir>").replace('\\', "/")
        }
    }
}

#[test]
fn a_set_that_is_wrong_says_so() {
    // A configuration file that does not exist.
    let e = load_error("missing", &[("greenlight.toml", "[[detekt.sets]]\ninclude = [\"**/*.kts\"]\nconfig = \"nope.yml\"\n"), ("a.kts", "val a = 1\n")]);
    assert!(e.contains("[[detekt.sets]] number 1") && e.contains("detekt configuration <dir>/nope.yml"), "{e}");
    // No globs.
    let e = load_error("noglobs", &[("greenlight.toml", "[[detekt.sets]]\nconfig = \"a.yml\"\n"), ("a.yml", "")]);
    assert!(e.contains("number 1 has no `include` globs"), "{e}");
    // A glob that matches nothing.
    let e = load_error("nomatch", &[("greenlight.toml", "[[detekt.sets]]\ninclude = [\"**/*.nothing.kts\"]\nconfig = \"a.yml\"\n"), ("a.yml", ""), ("a.kts", "val a = 1\n")]);
    assert!(e.contains("number 1") && e.contains("takes no file") && e.contains("*.nothing.kts"), "{e}");
    // Everything it matches an earlier set took.
    let e = load_error(
        "starved",
        &[("greenlight.toml", "[[detekt.sets]]\ninclude = [\"**/*.kts\"]\n[[detekt.sets]]\ninclude = [\"a.kts\"]\n"), ("a.kts", "val a = 1\n")],
    );
    assert!(e.contains("number 2") && e.contains("takes no file"), "{e}");
    // An unknown key and an unknown table.
    let e = load_error("key", &[("greenlight.toml", "[[detekt.sets]]\ninclude = [\"a.kts\"]\nglob = \"x\"\n")]);
    assert!(e.contains("unknown key `glob` in [[detekt.sets]]"), "{e}");
    let e = load_error("table", &[("greenlight.toml", "[[detekt.set]]\n")]);
    assert!(e.contains("unknown table `[[detekt.set]]`"), "{e}");
}

#[test]
fn gradle_only_detekt_set_preserves_semantic_lint() {
    let dir = project(
        "gradle-keeps-lint-sem",
        &[
            ("build.gradle.kts", "plugins { id(\"com.android.application\") }\n"),
            ("kts.yml", "style:\n  MaxLineLength:\n    active: true\n"),
            ("greenlight.toml", "[[detekt.sets]]\ninclude = [\"**/build.gradle.kts\"]\nconfig = \"kts.yml\"\n"),
            ("src/main/kotlin/A.kt", "package a\nclass A\n"),
        ],
    );
    let cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
    let engine = Engine::new(cfg);
    assert!(engine.config_errors.is_empty(), "{:?}", engine.config_errors);
    assert!(engine.needs_types(), "semantic lint should remain enabled when [[detekt.sets]] only takes *.gradle.kts");

    // When a set takes Kotlin sources, semantic lint stays off to avoid a partial world.
    let dir_kt = project(
        "kt-disables-lint-sem",
        &[
            ("main.yml", "style:\n  MaxLineLength:\n    active: true\n"),
            ("greenlight.toml", "[detekt]\nenabled = true\n[[detekt.sets]]\ninclude = [\"src/test/**\"]\nconfig = \"main.yml\"\n"),
            ("src/main/kotlin/A.kt", "package a\nclass A\n"),
            ("src/test/kotlin/ATest.kt", "package a\nclass ATest\n"),
        ],
    );
    let mut cfg_kt = Config::load(dir_kt.clone(), &dir_kt.join("greenlight.toml")).unwrap();
    cfg_kt.only = vec!["SetTextI18n".into()];
    let engine_kt = Engine::new(cfg_kt);
    assert!(!engine_kt.needs_types(), "semantic lint should stay off when [[detekt.sets]] takes Kotlin sources");
}

/// When an explicit `[[detekt.sets]]` targets Gradle build scripts (e.g. `*/**/build.gradle.kts`),
/// Gradle scripts that no set took (such as the root `build.gradle.kts` and `settings.gradle.kts`)
/// must be skipped by the main detekt run, both without and with a project model.
#[test]
fn gradle_script_set_skips_untaken_root_build_scripts_in_main_run() {
    let long = format!("val longLine = \"{}\"\n", "a".repeat(130));
    let dir = project(
        "rootkts",
        &[
            ("scripts.yml", "style:\n  MaxLineLength:\n    active: false\n"),
            (
                "greenlight.toml",
                "[detekt]\nbuild-upon-default-config = true\n[[detekt.sets]]\ninclude = [\"*/**/build.gradle.kts\"]\nconfig = \"scripts.yml\"\nbuild-upon-default-config = false\n",
            ),
            ("build.gradle.kts", &long),
            ("settings.gradle.kts", &long),
            ("app/build.gradle.kts", &long),
            ("app/src/main/kotlin/A.kt", &long),
        ],
    );

    // Without a model: only A.kt is checked under the main config.
    let mut cfg = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
    cfg.lint_enabled = false;
    let engine = Engine::new(cfg);
    assert!(engine.config_errors.is_empty(), "{:?}", engine.config_errors);
    let run = engine.run();
    let files: std::collections::BTreeSet<String> = run.findings.iter().map(|f| run.files[f.file as usize].rel.clone()).collect();
    assert_eq!(files.into_iter().collect::<Vec<_>>(), vec!["app/src/main/kotlin/A.kt"]);

    // With a model attached: same behaviour (root build.gradle.kts still skipped by main run).
    let mut cfg_model = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
    cfg_model.lint_enabled = false;
    cfg_model.model = Some(std::sync::Arc::new(greenlight::model::Model::default()));
    let engine_model = Engine::new(cfg_model);
    assert!(engine_model.config_errors.is_empty(), "{:?}", engine_model.config_errors);
    let run_model = engine_model.run();
    let files_model: std::collections::BTreeSet<String> = run_model.findings.iter().map(|f| run_model.files[f.file as usize].rel.clone()).collect();
    let files_model: Vec<String> = files_model.into_iter().collect();
    assert_eq!(files_model, vec!["app/src/main/kotlin/A.kt"]);

    // When the script set enables a rule, submodule build.gradle.kts IS checked by the set while root stays skipped.
    std::fs::write(dir.join("scripts.yml"), "style:\n  MaxLineLength:\n    active: true\n    maxLineLength: 80\n").unwrap();
    let mut cfg_on = Config::load(dir.clone(), &dir.join("greenlight.toml")).unwrap();
    cfg_on.lint_enabled = false;
    let run_on = Engine::new(cfg_on).run();
    let files_on: std::collections::BTreeSet<String> = run_on.findings.iter().map(|f| run_on.files[f.file as usize].rel.clone()).collect();
    let files_on: Vec<String> = files_on.into_iter().collect();
    assert_eq!(files_on, vec!["app/build.gradle.kts", "app/src/main/kotlin/A.kt"]);
}
