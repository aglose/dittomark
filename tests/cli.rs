//! The command line's conventions, run as the `dittomark` binary: `--version`, each command's
//! `--help`, the exit-code contract (0 clean, 1 findings, 2 errors) and `--exit-zero`,
//! `--no-types` / `--require-model` (and their `[types]` keys), parallel `fix`, and `rules --json`
//! / `explain`.

use dittomark::model::{key, Model, MODEL_FILE};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_dittomark");

fn run(args: &[&str]) -> Output {
    Command::new(BIN).args(args).env_remove("GITHUB_ACTIONS").env("DITTOMARK_CACHE_DIR", "").output().expect("run dittomark")
}

fn code(o: &Output) -> i32 {
    o.status.code().expect("exit code")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dittomark-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// A fixture whose findings come only from a rule that needs types.
fn typed_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/AbstractClassCanBeConcreteClass")
}

const TYPED_RULE: &str = "AbstractClassCanBeConcreteClass";

#[test]
fn version_prints_version_commit_and_target() {
    let outs: Vec<String> = ["--version", "-V", "version"]
        .iter()
        .map(|a| {
            let o = run(&[a]);
            assert_eq!(code(&o), 0, "{a}");
            stdout(&o)
        })
        .collect();
    assert_eq!(outs[0], outs[1]);
    assert_eq!(outs[0], outs[2]);
    let line = outs[0].trim_end();
    let prefix = format!("dittomark {} (", env!("CARGO_PKG_VERSION"));
    assert!(line.starts_with(&prefix) && line.ends_with(')'), "{line}");
    // `(<commit> <target>)`: two words, the commit `unknown` without git.
    let inner = &line[prefix.len()..line.len() - 1];
    let words: Vec<&str> = inner.split(' ').collect();
    assert_eq!(words.len(), 2, "{line}");
    assert!(!words[0].is_empty() && !words[1].is_empty(), "{line}");
}

#[test]
fn every_command_has_its_own_help() {
    for cmd in ["init", "check", "fix", "baseline", "rules", "explain", "parity", "dump", "parse-check", "test-rules", "version"] {
        for flag in ["--help", "-h"] {
            let o = run(&[cmd, flag]);
            assert_eq!(code(&o), 0, "{cmd} {flag}: {}", stderr(&o));
            assert!(stdout(&o).starts_with(&format!("Usage: dittomark {cmd}")), "{cmd} {flag}: {}", stdout(&o));
        }
        // After other options too, and as `help COMMAND`.
        let o = run(&[cmd, "--quiet", "--help"]);
        assert_eq!(code(&o), 0, "{cmd}");
        let o2 = run(&["help", cmd]);
        assert_eq!(code(&o2), 0, "help {cmd}");
        assert_eq!(stdout(&o), stdout(&o2), "{cmd}");
    }
    let check = stdout(&run(&["check", "--help"]));
    for opt in ["--no-types", "--require-model", "--exit-zero", "Exit status:"] {
        assert!(check.contains(opt), "check --help lacks {opt}");
    }
    // `model` keeps its own.
    let o = run(&["model", "--help"]);
    assert_eq!(code(&o), 0);
    let o = run(&["help", "model"]);
    assert_eq!(code(&o), 0);
    // The whole usage.
    for args in [&["help"][..], &["--help"], &["-h"], &["help", "--help"]] {
        let o = run(args);
        assert_eq!(code(&o), 0, "{args:?}");
        assert!(stdout(&o).contains("Exit status:"), "{args:?}");
    }
}

#[test]
fn usage_errors_exit_2() {
    let o = run(&[]);
    assert_eq!(code(&o), 2);
    let o = run(&["frobnicate"]);
    assert_eq!(code(&o), 2);
    let o = run(&["help", "frobnicate"]);
    assert_eq!(code(&o), 2);
    let o = run(&["check", "--bogus"]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("dittomark check --help"), "{}", stderr(&o));
    let o = run(&["check", "--threads"]);
    assert_eq!(code(&o), 2);
}

#[test]
fn exit_codes_clean_findings_and_errors() {
    let dir = temp_dir("exit");
    std::fs::write(dir.join("Clean.kt"), "package p\n").unwrap();
    let clean = run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--quiet"]);
    assert_eq!(code(&clean), 0, "{}", stderr(&clean));

    std::fs::write(dir.join("Empty.kt"), "package p\n\nfun f() {}\n").unwrap();
    let found = run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--quiet"]);
    assert_eq!(code(&found), 1, "{}", stderr(&found));
    assert!(stdout(&found).contains("[EmptyFunctionBlock]"));

    // --exit-zero: the same report, exit 0.
    let shadow = run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--quiet", "--exit-zero"]);
    assert_eq!(code(&shadow), 0);
    assert_eq!(stdout(&shadow), stdout(&found));

    // Errors stay 2 with --exit-zero: a missing root, an invalid dittomark.toml, a bad format.
    let missing = dir.join("no-such-dir");
    assert_eq!(code(&run(&["check", s(&missing), "--exit-zero"])), 2);
    let toml = dir.join("bad.toml");
    std::fs::write(&toml, "[types]\nnonsense = 1\n").unwrap();
    assert_eq!(code(&run(&["check", s(&dir), "--config", s(&toml), "--exit-zero"])), 2);
    std::fs::write(&toml, "[types]\nenabled = maybe\n").unwrap();
    assert_eq!(code(&run(&["check", s(&dir), "--config", s(&toml)])), 2);
    assert_eq!(code(&run(&["check", s(&dir), "--format", "yaml"])), 2);

    // A stale baseline entry fails only with --strict.
    let baseline = dir.join("baseline.xml");
    assert_eq!(code(&run(&["baseline", s(&dir), "--only", "EmptyFunctionBlock", "--baseline", s(&baseline), "--quiet"])), 0);
    assert_eq!(code(&run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--baseline", s(&baseline), "--quiet"])), 0);
    std::fs::remove_file(dir.join("Empty.kt")).unwrap();
    assert_eq!(code(&run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--baseline", s(&baseline), "--quiet"])), 0);
    assert_eq!(code(&run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--baseline", s(&baseline), "--quiet", "--strict"])), 1);
    assert_eq!(code(&run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--baseline", s(&baseline), "--quiet", "--strict", "--exit-zero"])), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn no_types_turns_typed_rules_off_and_skips_the_second_pass() {
    let fixture = typed_fixture();
    let typed = run(&["check", s(&fixture), "--only", TYPED_RULE, "--no-baseline", "--stats"]);
    assert_eq!(code(&typed), 1, "{}", stderr(&typed));
    assert!(stdout(&typed).contains(TYPED_RULE));
    assert!(stderr(&typed).contains("type rules: 20 files again"), "{}", stderr(&typed));

    let fast = run(&["check", s(&fixture), "--only", TYPED_RULE, "--no-baseline", "--stats", "--no-types"]);
    assert_eq!(code(&fast), 0, "{}", stderr(&fast));
    assert_eq!(stdout(&fast), "");
    let err = stderr(&fast);
    assert!(!err.contains("files again"), "the second pass ran: {err}");
    assert!(err.contains("type rules: off"), "{err}");
    assert!(err.contains("0 rules on"), "{err}");

    // The same from dittomark.toml.
    let dir = temp_dir("no-types-toml");
    let toml = dir.join("dittomark.toml");
    std::fs::write(&toml, "[types]\nenabled = false # syntax only\n").unwrap();
    let from_toml = run(&["check", s(&fixture), "--only", TYPED_RULE, "--no-baseline", "--stats", "--config", s(&toml)]);
    assert_eq!(code(&from_toml), 0, "{}", stderr(&from_toml));
    assert!(stderr(&from_toml).contains("type rules: off"));

    // The typed rule's baseline entries are held, not reported gone: --strict still passes.
    let baseline = dir.join("baseline.xml");
    assert_eq!(code(&run(&["baseline", s(&fixture), "--only", TYPED_RULE, "--baseline", s(&baseline), "--quiet"])), 0);
    let strict = run(&["check", s(&fixture), "--only", TYPED_RULE, "--baseline", s(&baseline), "--strict", "--no-types"]);
    assert_eq!(code(&strict), 0, "{}", stderr(&strict));
    assert!(!stderr(&strict).contains("no longer found"), "{}", stderr(&strict));
    // Nor does writing the baseline without types drop them: it refuses instead.
    let rewrite = run(&["baseline", s(&fixture), "--only", TYPED_RULE, "--baseline", s(&baseline), "--quiet", "--no-types"]);
    assert_eq!(code(&rewrite), 2, "{}", stderr(&rewrite));
    assert!(std::fs::read_to_string(&baseline).unwrap().contains(TYPED_RULE));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn no_types_never_adds_findings() {
    // Every rule (detekt's all, lint's, ktlint's) over a typed fixture: what --no-types reports
    // is a subset of what the full run reports.
    let fixture = typed_fixture();
    let lines = |o: &Output| -> Vec<String> {
        let mut v: Vec<String> = stdout(o).lines().map(str::to_string).collect();
        v.sort();
        v
    };
    let all = run(&["check", s(&fixture), "--all-rules", "--ktlint", "--no-baseline", "--quiet"]);
    let fast = run(&["check", s(&fixture), "--all-rules", "--ktlint", "--no-baseline", "--quiet", "--no-types"]);
    let (all, fast) = (lines(&all), lines(&fast));
    assert!(fast.len() < all.len());
    for l in &fast {
        assert!(all.binary_search(l).is_ok(), "--no-types reported what the full run does not: {l}");
    }
}

#[test]
fn require_model_fails_without_a_fresh_model() {
    let dir = temp_dir("require-model");
    std::fs::write(dir.join("settings.gradle.kts"), "rootProject.name = \"p\"\n").unwrap();
    std::fs::write(dir.join("A.kt"), "package p\n\nabstract class A { fun f() = 1 }\n").unwrap();
    let args = |extra: &[&'static str]| -> Vec<String> {
        let mut v = vec!["check".to_string(), s(&dir).to_string(), "--only".into(), TYPED_RULE.into(), "--no-baseline".into(), "--quiet".into()];
        v.extend(extra.iter().map(|e| e.to_string()));
        v
    };
    let go = |extra: &[&'static str]| {
        let a = args(extra);
        let refs: Vec<&str> = a.iter().map(String::as_str).collect();
        run(&refs)
    };

    // Without --require-model, a missing model is a warning and the run goes on.
    let lenient = go(&[]);
    assert_ne!(code(&lenient), 2, "{}", stderr(&lenient));

    // Missing.
    let missing = go(&["--require-model", "--exit-zero"]);
    assert_eq!(code(&missing), 2, "{}", stderr(&missing));
    assert!(stderr(&missing).contains("--require-model: no .dittomark/model"), "{}", stderr(&missing));

    // Out of date.
    std::fs::create_dir_all(dir.join(".dittomark")).unwrap();
    let stale = Model { key: "00000000000000000000000000000000".into(), ..Model::default() };
    std::fs::write(dir.join(MODEL_FILE), stale.write()).unwrap();
    let out_of_date = go(&["--require-model"]);
    assert_eq!(code(&out_of_date), 2);
    assert!(stderr(&out_of_date).contains("out of date"), "{}", stderr(&out_of_date));

    // Unreadable.
    std::fs::write(dir.join(MODEL_FILE), "not a model\n").unwrap();
    assert_eq!(code(&go(&["--require-model"])), 2);

    // Fresh: the run goes on (and finds what it finds).
    let fresh = Model { key: key::staleness_key(&dir), ..Model::default() };
    std::fs::write(dir.join(MODEL_FILE), fresh.write()).unwrap();
    let ok = go(&["--require-model"]);
    assert_eq!(code(&ok), 1, "{}", stderr(&ok));

    // From dittomark.toml; the command line's --no-types over it; both on the command line clash.
    std::fs::remove_file(dir.join(MODEL_FILE)).unwrap();
    std::fs::write(dir.join("dittomark.toml"), "[types]\nrequire-model = true\n").unwrap();
    assert_eq!(code(&go(&[])), 2);
    assert_eq!(code(&go(&["--no-types"])), 0);
    assert_eq!(code(&go(&["--no-types", "--require-model"])), 2);
    std::fs::write(dir.join("dittomark.toml"), "[types]\nrequire-model = true\nenabled = false\n").unwrap();
    assert_eq!(code(&go(&[])), 2);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn fix_in_parallel_reports_in_path_order() {
    let dir = temp_dir("fix-parallel");
    let mut expected = Vec::new();
    for i in 0..40 {
        let sub = dir.join(format!("m{}", i % 5));
        std::fs::create_dir_all(&sub).unwrap();
        let file = sub.join(format!("F{i:02}.kt"));
        // Every third file is already formatted.
        if i % 3 == 0 {
            std::fs::write(&file, "package p\n\nfun f(a: Int) {\n    val x = 1\n}\n").unwrap();
        } else {
            std::fs::write(&file, "package p\n\nfun f(a :Int): Unit {\n    val x = 1;  \n}\n").unwrap();
            expected.push(dittomark::paths::canonical(&file).unwrap());
        }
    }
    expected.sort();
    let want: String = expected.iter().map(|p| format!("would fix: {}\n", p.display())).collect();
    for threads in ["1", "3", "8"] {
        let o = run(&["fix", s(&dir), "--dry-run", "--threads", threads]);
        assert_eq!(code(&o), 1, "{}", stderr(&o));
        assert_eq!(stdout(&o), want, "--threads {threads}");
    }
    assert_eq!(code(&run(&["fix", s(&dir), "--dry-run", "--exit-zero", "--quiet"])), 0);

    let o = run(&["fix", s(&dir), "--threads", "4"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let fixed: Vec<String> = stdout(&o).lines().map(str::to_string).collect();
    assert_eq!(fixed.len(), expected.len());
    for (line, p) in fixed.iter().zip(&expected) {
        assert!(line.starts_with(&format!("fixed: {} (", p.display())), "{line}");
    }
    for p in &expected {
        assert_eq!(std::fs::read_to_string(p).unwrap(), "package p\n\nfun f(a: Int) {\n    val x = 1\n}\n");
    }
    let again = run(&["fix", s(&dir), "--dry-run"]);
    assert_eq!(code(&again), 0);
    assert_eq!(stdout(&again), "");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rules_json_lists_every_rule() {
    let text = run(&["rules"]);
    let json = run(&["rules", "--json"]);
    assert_eq!(code(&json), 0);
    let out = stdout(&json);
    assert!(out.starts_with("[\n") && out.ends_with("\n]\n"), "not a JSON array");
    let objects: Vec<&str> = out.lines().filter(|l| l.starts_with('{')).collect();
    // One per rule `rules` lists (its last line is the count).
    assert_eq!(objects.len(), stdout(&text).lines().count() - 1);
    for o in &objects {
        for field in ["\"id\":", "\"origin\":", "\"set\":", "\"implemented\":", "\"default_active\":", "\"severity\":", "\"requires_types\":", "\"aliases\":", "\"default_excludes\":"] {
            assert!(o.contains(field), "{o} lacks {field}");
        }
    }
    let find = |id: &str| objects.iter().find(|o| o.starts_with(&format!("{{\"id\":\"{id}\","))).copied().unwrap_or_else(|| panic!("no {id}"));
    assert!(find(TYPED_RULE).contains("\"requires_types\":true"));
    assert!(find("LongMethod").contains("\"origin\":\"detekt\",\"set\":\"complexity\",\"implemented\":true,\"default_active\":true"));
    assert!(find("LongMethod").contains("\"requires_types\":false"));
    assert!(find("NewApi").contains("\"origin\":\"lint\""));

    let unported = run(&["rules", "--unported", "--json"]);
    assert_eq!(code(&unported), 0);
    let u = stdout(&unported);
    assert!(u.starts_with("[\n") && u.lines().filter(|l| l.starts_with('{')).all(|l| l.contains("\"reason\":")));
}

#[test]
fn explain_describes_one_rule() {
    let o = run(&["explain", "LongMethod"]);
    assert_eq!(code(&o), 0);
    let t = stdout(&o);
    assert!(t.starts_with("LongMethod\n"), "{t}");
    assert!(t.contains("origin:            detekt") && t.contains("rule set:          complexity") && t.contains("needs types:       no"), "{t}");

    let o = run(&["explain", TYPED_RULE]);
    assert!(stdout(&o).contains("needs types:       yes"));

    let o = run(&["explain", "LongMethod", "--json"]);
    assert_eq!(code(&o), 0);
    let j = stdout(&o);
    assert!(j.starts_with("[\n{\"id\":\"LongMethod\",\"origin\":\"detekt\""), "{j}");

    let o = run(&["explain", "NoSuchRuleAtAll"]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("no rule `NoSuchRuleAtAll`"));
    assert_eq!(code(&run(&["explain"])), 2);
}

/// Under GitHub Actions the default text report becomes annotations, but an explicit `--format`
/// is kept (the release workflow's installed-copy check reads the text report there).
#[test]
fn github_actions_keeps_an_explicit_format() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/detekt-sets");
    let in_actions = |extra: &[&str]| {
        let mut args = vec!["check", s(&root), "--no-baseline"];
        args.extend_from_slice(extra);
        let o = Command::new(BIN).args(&args).env("GITHUB_ACTIONS", "true").env("DITTOMARK_CACHE_DIR", "").output().expect("run dittomark");
        assert_eq!(code(&o), 1, "{extra:?}: {}", stderr(&o));
        stdout(&o)
    };
    let text = in_actions(&["--format", "text"]);
    assert!(text.contains(": error: ") && !text.contains("::error "), "explicit text under Actions:\n{text}");
    let default = in_actions(&[]);
    assert!(default.contains("::error file="), "default under Actions:\n{default}");
}
