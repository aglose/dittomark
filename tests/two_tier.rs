//! Two CI jobs, one baseline: a fast job runs greenlight alone, a deep job adds the real tools'
//! reports (`--import-lint`, `[import]`). The baseline marks the entries a report brought in
//! (`GuardedBy @lint 1033cc4f`); a run that read no report of that tool holds them (neither matched
//! nor gone) and every rewrite carries them, so the fast job leaves the deep job's entries alone.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_greenlight");

fn run(args: &[&str]) -> Output {
    Command::new(BIN).args(args).env_remove("GITHUB_ACTIONS").env("GREENLIGHT_CACHE_DIR", "").output().expect("run greenlight")
}

fn code(o: &Output) -> i32 {
    o.status.code().expect("exit code")
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// One Kotlin file: an empty function (detekt's `EmptyFunctionBlock`, which greenlight runs), a
/// line where lint's `DefaultLocale` (ported, on) reports nothing natively, and a line lint's
/// `GuardedBy` (not ported) reports on. `lint.xml` is a lint report of the last two.
fn project(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("greenlight-two-tier-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src/main/java/a")).unwrap();
    std::fs::write(
        dir.join("src/main/java/a/Foo.kt"),
        "package a\n\nclass Foo {\n    fun f() {\n    }\n\n    fun g(x: Int): String = x.toString()\n\n    fun h(): Int = synchronized(this) { 1 }\n}\n",
    )
    .unwrap();
    std::fs::write(dir.join("greenlight.toml"), "baseline = \"greenlight-baseline.txt\"\n").unwrap();
    std::fs::write(dir.join("lint.xml"), lint_report(&[GUARDED_BY, DEFAULT_LOCALE])).unwrap();
    dir
}

const GUARDED_BY: &str = r#"<issue id="GuardedBy" severity="Error" message="Access guarded by lock" category="Correctness" priority="5"><location file="src/main/java/a/Foo.kt" line="9" column="20"/></issue>"#;
const DEFAULT_LOCALE: &str = r#"<issue id="DefaultLocale" severity="Warning" message="Implicitly using the default locale" category="Correctness" priority="6"><location file="src/main/java/a/Foo.kt" line="7" column="31"/></issue>"#;

fn lint_report(issues: &[&str]) -> String {
    format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<issues format=\"6\" by=\"lint 8.7.0\">\n{}\n</issues>\n", issues.join("\n"))
}

/// The baseline the deep job writes: lint's two findings marked, greenlight's own not.
const MARKED: &str = "# greenlight baseline v1\nsrc/main/java/a/Foo.kt\n  DefaultLocale @lint a88e0454\n  EmptyFunctionBlock 0a22f9d0\n  GuardedBy @lint 1033cc4f\n";

/// The same entries as v0.3.0 wrote them, with no markers.
const UNMARKED: &str = "# greenlight baseline v1\nsrc/main/java/a/Foo.kt\n  DefaultLocale a88e0454\n  EmptyFunctionBlock 0a22f9d0\n  GuardedBy 1033cc4f\n";

const NATIVE_ONLY: &str = "# greenlight baseline v1\nsrc/main/java/a/Foo.kt\n  EmptyFunctionBlock 0a22f9d0\n";

fn baseline_of(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("greenlight-baseline.txt")).unwrap()
}

#[test]
fn the_deep_job_marks_the_entries_its_report_brought_in() {
    let dir = project("marks");
    let o = run(&["baseline", s(&dir), "--import-lint", s(&dir.join("lint.xml"))]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(baseline_of(&dir), MARKED);
    // With the report, every entry is matched.
    let o = run(&["check", s(&dir), "--import-lint", s(&dir.join("lint.xml")), "--strict"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(stderr(&o).contains("0 new findings (0 errors), 3 in the baseline\n"), "{}", stderr(&o));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_fast_job_leaves_imported_entries_alone() {
    let dir = project("fast");
    let bl = dir.join("greenlight-baseline.txt");
    let foo = dir.join("src/main/java/a/Foo.kt");
    // No report at all, and one `[import]` names that is not there.
    let missing = dir.join("absent.toml");
    std::fs::write(&missing, "baseline = \"greenlight-baseline.txt\"\n\n[import]\nlint = [\"build/lint-results.xml\"]\n").unwrap();
    for config in [&[][..], &["--config", s(&missing)][..]] {
        std::fs::write(&bl, MARKED).unwrap();
        let o = run(&[&["check", s(&dir)][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        // Held: neither matched nor reported gone.
        assert!(stderr(&o).contains("0 new findings (0 errors), 1 in the baseline\n"), "{}", stderr(&o));
        let o = run(&[&["check", s(&dir), "--strict"][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        let o = run(&[&["check", s(&foo), "--root", s(&dir), "--strict"][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));

        let o = run(&[&["baseline", s(&dir)][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert!(stderr(&o).contains("keeping 2 entries of reports this run did not read"), "{}", stderr(&o));
        assert_eq!(baseline_of(&dir), MARKED);
        let o = run(&[&["baseline", s(&dir), "--prune"][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert!(stderr(&o).contains("pruned 0 stale baseline entries (3 remaining)"), "{}", stderr(&o));
        assert_eq!(baseline_of(&dir), MARKED);
        let o = run(&[&["baseline", "--update", s(&foo), "--root", s(&dir)][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert_eq!(baseline_of(&dir), MARKED);
        let o = run(&[&["baseline", "--prune", s(&foo), "--root", s(&dir)][..], config].concat());
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert_eq!(baseline_of(&dir), MARKED);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn with_the_report_a_fixed_imported_finding_is_gone_and_pruned() {
    let dir = project("fixed");
    let bl = dir.join("greenlight-baseline.txt");
    let report = dir.join("lint-now.xml");
    // GuardedBy (not ported) fixed; then DefaultLocale (ported, silent natively there) fixed.
    for (left, kept) in [(DEFAULT_LOCALE, "  DefaultLocale @lint a88e0454\n"), (GUARDED_BY, "  GuardedBy @lint 1033cc4f\n")] {
        std::fs::write(&report, lint_report(&[left])).unwrap();
        let after = NATIVE_ONLY.to_string() + kept;
        let after = {
            // Rule lines sorted by rule.
            let mut lines: Vec<&str> = after.lines().collect();
            lines[2..].sort();
            lines.join("\n") + "\n"
        };
        std::fs::write(&bl, MARKED).unwrap();
        let o = run(&["check", s(&dir), "--import-lint", s(&report)]);
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert!(stderr(&o).contains("0 new findings (0 errors), 2 in the baseline, 1 baseline entries no longer found"), "{}", stderr(&o));
        let o = run(&["check", s(&dir), "--import-lint", s(&report), "--strict"]);
        assert_eq!(code(&o), 1, "{}", stderr(&o));
        let o = run(&["baseline", s(&dir), "--prune", "--import-lint", s(&report)]);
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert!(stderr(&o).contains("pruned 1 stale baseline entries (2 remaining)"), "{}", stderr(&o));
        assert_eq!(baseline_of(&dir), after);
        std::fs::write(&bl, MARKED).unwrap();
        let o = run(&["baseline", s(&dir), "--import-lint", s(&report)]);
        assert_eq!(code(&o), 0, "{}", stderr(&o));
        assert_eq!(baseline_of(&dir), after);
        // And the fast job keeps what is left.
        let o = run(&["check", s(&dir), "--strict"]);
        assert_eq!(code(&o), 0, "{}", stderr(&o));
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_rule_ported_later_matches_its_marked_entry_and_the_rewrite_unmarks_it() {
    let dir = project("ported");
    let report = dir.join("detekt.xml");
    std::fs::write(
        &report,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<checkstyle version=\"4.3\">\n<file name=\"src/main/java/a/Foo.kt\">\n\t<error line=\"4\" column=\"13\" severity=\"error\" message=\"This empty block of code can be removed.\" source=\"detekt.EmptyFunctionBlock\" />\n</file>\n</checkstyle>\n",
    )
    .unwrap();
    // While greenlight did not run the rule, its finding came from detekt's report.
    let o = run(&["baseline", s(&dir), "--only", "DefaultLocale", "--import-detekt", s(&report)]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let marked = "# greenlight baseline v1\nsrc/main/java/a/Foo.kt\n  EmptyFunctionBlock @detekt 0a22f9d0\n";
    assert_eq!(baseline_of(&dir), marked);
    // Now it runs: its own finding matches the marked entry, with no report read.
    let o = run(&["check", s(&dir), "--only", "EmptyFunctionBlock", "--strict"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(stderr(&o).contains("0 new findings (0 errors), 1 in the baseline\n"), "{}", stderr(&o));
    let o = run(&["baseline", s(&dir), "--only", "EmptyFunctionBlock"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(baseline_of(&dir), NATIVE_ONLY);
    // `--prune` marks a matched entry by what found it, too.
    std::fs::write(dir.join("greenlight-baseline.txt"), marked).unwrap();
    let o = run(&["baseline", s(&dir), "--only", "EmptyFunctionBlock", "--prune"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(baseline_of(&dir), NATIVE_ONLY);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_unmarked_baseline_behaves_as_before() {
    let dir = project("unmarked");
    let bl = dir.join("greenlight-baseline.txt");
    std::fs::write(&bl, UNMARKED).unwrap();
    // With the report, it holds what it held.
    let o = run(&["check", s(&dir), "--import-lint", s(&dir.join("lint.xml")), "--strict"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    // Without, its entries of the report's findings are gone, as before markers.
    let o = run(&["check", s(&dir)]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(stderr(&o).contains("1 in the baseline, 2 baseline entries no longer found (run `greenlight baseline` to drop them)"), "{}", stderr(&o));
    let o = run(&["check", s(&dir), "--strict"]);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    let o = run(&["baseline", s(&dir), "--prune"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(baseline_of(&dir), NATIVE_ONLY);
    std::fs::write(&bl, UNMARKED).unwrap();
    let o = run(&["baseline", s(&dir)]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(!stderr(&o).contains("keeping"), "{}", stderr(&o));
    assert_eq!(baseline_of(&dir), NATIVE_ONLY);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn baseline_import_keeps_the_markers_of_the_baseline_it_adds_to() {
    let dir = project("import");
    std::fs::write(dir.join("greenlight-baseline.txt"), MARKED).unwrap();
    std::fs::write(
        dir.join("detekt-baseline.xml"),
        "<?xml version=\"1.0\" ?>\n<SmellBaseline>\n  <ManuallySuppressedIssues/>\n  <CurrentIssues>\n    <ID>MagicNumber:Foo.kt$Foo$42</ID>\n  </CurrentIssues>\n</SmellBaseline>\n",
    )
    .unwrap();
    let o = run(&["baseline", s(&dir), "--import", "detekt-baseline.xml"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(baseline_of(&dir), MARKED);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn imported_entries_of_rules_that_need_types_do_not_stop_a_rewrite_without_types() {
    // `UnusedVariable` needs types; its entry came from detekt's report, which this run did not
    // read: carried, so `--no-types` has nothing to refuse.
    let dir = project("types");
    let marked = MARKED.replace("  GuardedBy", "  UnusedVariable @detekt 0000002a\n  GuardedBy");
    std::fs::write(dir.join("greenlight-baseline.txt"), &marked).unwrap();
    let o = run(&["baseline", s(&dir), "--no-types"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    let mut want: Vec<&str> = marked.lines().collect();
    want[2..].sort();
    assert_eq!(baseline_of(&dir), want.join("\n") + "\n");
    // Unmarked, it is greenlight's own entry: refused, as before.
    std::fs::write(dir.join("greenlight-baseline.txt"), marked.replace("@detekt ", "")).unwrap();
    let o = run(&["baseline", s(&dir), "--no-types"]);
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    assert!(stderr(&o).contains("write the baseline with types on"), "{}", stderr(&o));
    let _ = std::fs::remove_dir_all(&dir);
}
