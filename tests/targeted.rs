//! Targeted runs, as the `dittomark` binary runs them: `check FILE…`, `--files-from`,
//! `--changed-since` / `--staged` in a git repository, `fix` on the same, and the baseline's
//! judging of the files a targeted run does not report on.
//!
//! The acceptance bar: a targeted run reports exactly the full run's findings in the targeted
//! files, whether it analyses the whole project, runs the second pass on the targeted files alone
//! (no rule of it looking at other files beyond their declarations), or (no rule on looking
//! across files) checks only them.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_dittomark");

fn cmd(dir: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(BIN);
    c.args(args).current_dir(dir).env_remove("GITHUB_ACTIONS").env("DITTOMARK_CACHE_DIR", "");
    c
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    cmd(dir, args).output().expect("run dittomark")
}

fn run_stdin(dir: &Path, args: &[&str], input: &str) -> Output {
    let mut child = cmd(dir, args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("run dittomark");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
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
    let dir = std::env::temp_dir().join(format!("dittomark-targeted-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dittomark::paths::canonical(&dir).unwrap()
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// The findings of a `--format json` report, one line each, and the file of each.
fn findings(json: &str) -> Vec<(String, String)> {
    json.lines()
        .filter(|l| l.starts_with("{\"rule\":"))
        .map(|l| {
            let at = l.find("\"file\":\"").expect("file") + 8;
            let end = at + l[at..].find("\",\"line\"").expect("line");
            (l[at..end].to_string(), l.trim_end_matches(',').to_string())
        })
        .collect()
}

fn files_reported(o: &Output) -> Vec<String> {
    let mut v: Vec<String> = findings(&stdout(o)).into_iter().map(|(f, _)| f).collect();
    v.dedup();
    v
}

fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Every file of a fixture a rule could report on, relative to it, sorted.
fn fixture_files(root: &Path) -> Vec<String> {
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            if p.is_dir() {
                if !name.starts_with('.') && name != "build" {
                    walk(&p, root, out);
                }
            } else if !name.starts_with("expected") && !matches!(name.as_str(), "missed.txt" | "runs.txt" | "make-expected.sh") {
                out.push(p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

fn under(file: &str, target: &str) -> bool {
    file == target || (file.starts_with(target) && file.as_bytes().get(target.len()) == Some(&b'/'))
}

/// Run a fixture whole and targeted (by paths and by `--files-from -`), and check the targeted
/// runs report exactly the full run's findings in the targeted files. Returns how many findings
/// the targeted runs reported, whether the run checked only the targeted files, and whether its
/// second pass ran on them alone.
fn compare(fixture: &Path, flags: &[&str]) -> (usize, bool, bool) {
    let mut full_args = vec!["check", fixture.to_str().unwrap(), "--no-baseline", "--format", "json", "--quiet"];
    full_args.extend(flags);
    let full = run_in(fixture, &full_args);
    assert!(code(&full) < 2, "{}: {flags:?}: {}", fixture.display(), stderr(&full));
    let full = findings(&stdout(&full));
    let files = fixture_files(fixture);
    // Every other file, and the first with a finding; then, the first directory.
    let mut picks: Vec<String> = files.iter().step_by(2).cloned().collect();
    if let Some((f, _)) = full.first() {
        picks.push(f.clone());
    }
    picks.sort();
    picks.dedup();
    let mut sets = vec![picks];
    if let Some(dir) = files.iter().find_map(|f| f.split_once('/').map(|(d, _)| d.to_string())) {
        sets.push(vec![dir]);
    }
    let (mut reported, mut narrowed, mut second) = (0, false, false);
    for targets in &sets {
        let want: Vec<&String> = full.iter().filter(|(f, _)| targets.iter().any(|t| under(f, t))).map(|(_, l)| l).collect();
        let mut args = vec!["check", "--root", ".", "--no-baseline", "--format", "json", "--stats"];
        args.extend(flags);
        let mut by_paths = args.clone();
        by_paths.extend(targets.iter().map(String::as_str));
        let o = run_in(fixture, &by_paths);
        assert!(code(&o) < 2, "{}: {flags:?} {targets:?}: {}", fixture.display(), stderr(&o));
        let got: Vec<String> = findings(&stdout(&o)).into_iter().map(|(_, l)| l).collect();
        assert_eq!(got.iter().collect::<Vec<_>>(), want, "{}: {flags:?}: targeted {targets:?} differs from the full run's findings in them", fixture.display());
        narrowed |= stderr(&o).contains("checked, and only they");
        second |= stderr(&o).contains("the second pass on them alone");
        reported += got.len();
        // The same files, listed on standard input (directories are not files: only the files).
        let listed: Vec<&String> = targets.iter().filter(|t| fixture.join(t).is_file()).collect();
        if listed.len() == targets.len() {
            let mut from = args.clone();
            from.extend(["--files-from", "-"]);
            let input: String = listed.iter().map(|t| format!("{t}\n")).collect();
            let o = run_stdin(fixture, &from, &input);
            assert!(code(&o) < 2, "{}: {flags:?} --files-from: {}", fixture.display(), stderr(&o));
            let got: Vec<String> = findings(&stdout(&o)).into_iter().map(|(_, l)| l).collect();
            assert_eq!(got.iter().collect::<Vec<_>>(), want, "{}: {flags:?}: --files-from {targets:?}", fixture.display());
        }
    }
    (reported, narrowed, second)
}

/// The fixtures compared: typed rules, lint's Gradle and resource checks (project checks among
/// them), lint's typed checks, detekt sets, modules with baselines, ktlint.
fn fixtures() -> Vec<PathBuf> {
    let base = manifest_dir().join("tests/fixtures");
    let mut v = Vec::new();
    for dir in ["types", "lint-types", "lint/gradle_options", "lint/gradle", "ktlint"] {
        let mut subs: Vec<PathBuf> = std::fs::read_dir(base.join(dir)).unwrap().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        subs.sort();
        // A spread of each kind, not all of them.
        let step = (subs.len() / 6).max(1);
        v.extend(subs.into_iter().step_by(step).take(6));
    }
    for one in ["lint/font", "lint/all_caps", "lint/comment", "detekt-sets/two-sets", "detekt-sets/types-two-runs", "baseline-import", "custom/element-x"] {
        v.push(base.join(one));
    }
    v
}

/// A Gradle build of an Android module and a JVM one (lint's findings in the latter dropped),
/// with lint's and detekt's findings in both.
fn two_modules() -> PathBuf {
    let root = temp_dir("two-modules");
    write(&root.join("settings.gradle.kts"), "include(\":app\", \":jvm\")\n");
    write(&root.join("build.gradle.kts"), "");
    write(&root.join("app/build.gradle.kts"), "plugins {\n    id(\"com.android.application\")\n}\n");
    write(&root.join("jvm/build.gradle.kts"), "plugins {\n    kotlin(\"jvm\")\n}\n");
    let src = "package p\n\nimport android.util.Log\n\nclass A {\n    fun ab() {\n        Log.d(\"T\", \"x\" + ab())\n        val p = \"/sdcard/x\"\n    }\n}\n";
    for m in ["app", "jvm"] {
        write(&root.join(m).join("src/main/kotlin/p/A.kt"), src);
        write(&root.join(m).join("src/main/kotlin/p/B.kt"), &src.replace("class A", "class B"));
        write(&root.join(m).join("src/main/res/layout/main.xml"), "<LinearLayout xmlns:android=\"http://schemas.android.com/apk/res/android\">\n    <TextView android:text=\"Hello\" />\n</LinearLayout>\n");
    }
    write(&root.join("app/src/main/AndroidManifest.xml"), "<manifest xmlns:android=\"http://schemas.android.com/apk/res/android\" package=\"p\" />\n");
    root
}

#[test]
fn targeted_runs_report_exactly_the_full_runs_findings_in_those_files() {
    let no_lint = temp_dir("no-lint").join("dittomark.toml");
    write(&no_lint, "[lint]\nenabled = false\n");
    let no_lint = no_lint.to_str().unwrap().to_string();
    let variants: Vec<(&str, Vec<&str>)> = vec![
        // Typed rules and lint's project checks on: the whole project is analysed.
        ("everything", vec!["--all-rules", "--ktlint"]),
        ("no types", vec!["--all-rules", "--ktlint", "--no-types"]),
        // Typed rules on, lint off: every file's declarations read, the second pass on the
        // targeted files alone.
        ("typed, no lint", vec!["--all-rules", "--ktlint", "--config", &no_lint]),
        // detekt's and ktlint's per-file rules only: the targeted files alone are checked.
        // (Not with --all-rules: some of its rules, ForbiddenMethodCall with its default list among
        // them, have a second pass even with --no-types.)
        ("per-file", vec!["--ktlint", "--no-types", "--config", &no_lint]),
        // lint's per-file checks, in Gradle builds of several modules: likewise.
        ("lint per-file", vec!["--no-types", "--only", "HardcodedText,IgnoreWithoutReason,LogConditional,SdCardPath"]),
    ];
    let mut total = vec![0usize; variants.len()];
    let mut second_narrowed = 0;
    let mut all = fixtures();
    all.push(two_modules());
    for fixture in &all {
        for (i, (name, flags)) in variants.iter().enumerate() {
            let (n, narrowed, second) = compare(fixture, flags);
            total[i] += n;
            match *name {
                "everything" => assert!(!narrowed, "{}: typed rules on, yet only the targeted files were checked", fixture.display()),
                "typed, no lint" => {
                    assert!(!narrowed, "{}: typed rules on, yet only the targeted files were checked", fixture.display());
                    second_narrowed += usize::from(second);
                }
                "per-file" | "lint per-file" => assert!(narrowed, "{}: {name}: no rule looks across files, yet the whole project was analysed", fixture.display()),
                _ => {}
            }
        }
    }
    // All but a project with a rule pack's or a plugin's rules (which may look anywhere).
    eprintln!("typed, no lint: the second pass on the targeted files alone in {second_narrowed} of {} projects", all.len());
    assert!(second_narrowed + 1 >= all.len(), "typed, no lint: the second pass ran on every file in {} projects", all.len() - second_narrowed);
    for (i, (name, _)) in variants.iter().enumerate() {
        eprintln!("{name}: {} findings of targeted runs compared, over {} projects", total[i], all.len());
        assert!(total[i] > 20, "{name}: the targeted runs reported only {} findings: the comparison proves little", total[i]);
    }
}

#[test]
fn paths_find_the_root_and_single_directory_is_the_root() {
    let repo = temp_dir("root");
    write(&repo.join("settings.gradle.kts"), "");
    write(&repo.join("app/src/main/kotlin/A.kt"), "fun ab() {}\n");
    write(&repo.join("app/src/main/kotlin/B.kt"), "fun cd() {}\n");
    write(&repo.join("lib/C.kt"), "fun ef() {}\n");
    let only = ["--only", "FunctionNameMinLength", "--no-baseline", "--format", "json"];
    fn with<'a>(extra: &[&'a str], only: &[&'a str]) -> Vec<&'a str> {
        [extra, only].concat()
    }
    // From a subdirectory: the root is the directory with settings.gradle.kts above, and paths
    // are reported relative to it.
    let o = run_in(&repo.join("app/src"), &with(&["check", "main/kotlin/A.kt"], &only));
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    assert_eq!(files_reported(&o), ["app/src/main/kotlin/A.kt"]);
    // Several paths, a directory among them.
    let o = run_in(&repo, &with(&["check", "lib", "app/src/main/kotlin/B.kt"], &only));
    assert_eq!(files_reported(&o), ["app/src/main/kotlin/B.kt", "lib/C.kt"]);
    // One directory alone is the root: the whole of it, paths relative to it.
    let o = run_in(&repo, &with(&["check", "app"], &only));
    assert_eq!(files_reported(&o), ["src/main/kotlin/A.kt", "src/main/kotlin/B.kt"]);
    // With --root, one directory is a target.
    let o = run_in(&repo, &with(&["check", "--root", ".", "app"], &only));
    assert_eq!(files_reported(&o), ["app/src/main/kotlin/A.kt", "app/src/main/kotlin/B.kt"]);
    // No path: the current directory is the root, as ever.
    let o = run_in(&repo, &with(&["check"], &only));
    assert_eq!(files_reported(&o).len(), 3);
    // A path that does not exist, or one outside the root, is an error.
    let o = run_in(&repo, &with(&["check", "Nope.kt", "lib"], &only));
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("Nope.kt"), "{}", stderr(&o));
    let o = run_in(&repo, &with(&["check", "--root", "app", "lib/C.kt"], &only));
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("is not under the root"), "{}", stderr(&o));
    // --files-from: missing files skipped; none left is a clean run with an empty report.
    let o = run_stdin(&repo, &with(&["check", "--files-from", "-"], &only), "lib/C.kt\nGone.kt\n\n");
    assert_eq!(files_reported(&o), ["lib/C.kt"]);
    let list = repo.join("list.txt");
    write(&list, "Gone.kt\n");
    let o = run_in(&repo, &with(&["check", "--files-from", list.to_str().unwrap()], &only));
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert_eq!(stdout(&o).trim(), "[\n]", "{}", stdout(&o));
    assert!(stderr(&o).contains("no files to check"), "{}", stderr(&o));
    // `baseline` takes the whole project only.
    let o = run_in(&repo, &["baseline", "lib/C.kt", "--baseline", "b.txt"]);
    assert_eq!(code(&o), 2);
}

fn git(dir: &Path, args: &[&str]) {
    let o = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", "-c", "core.autocrlf=false"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .expect("run git");
    assert!(o.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&o.stderr));
}

/// A repository with a committed file left alone, one staged, one changed but not staged, one
/// untracked, one ignored, one deleted, one renamed and one newly added (staged): each with a
/// finding of FunctionNameMinLength.
fn git_repo(tag: &str) -> PathBuf {
    let repo = temp_dir(tag);
    git(&repo, &["init", "-q"]);
    write(&repo.join("settings.gradle.kts"), "");
    write(&repo.join(".gitignore"), "Ignored.kt\n");
    for f in ["Committed.kt", "Staged.kt", "Unstaged.kt", "Deleted.kt", "Old.kt"] {
        write(&repo.join("src").join(f), "fun ab() {}\n");
    }
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    write(&repo.join("src/Staged.kt"), "fun ab() {}\nfun cd() {}\n");
    git(&repo, &["add", "src/Staged.kt"]);
    write(&repo.join("src/Unstaged.kt"), "fun ab() {}\nfun ef() {}\n");
    write(&repo.join("src/Untracked.kt"), "fun ab() {}\n");
    write(&repo.join("src/Ignored.kt"), "fun ab() {}\n");
    std::fs::remove_file(repo.join("src/Deleted.kt")).unwrap();
    git(&repo, &["mv", "src/Old.kt", "src/New.kt"]);
    write(&repo.join("src/Added.kt"), "fun ab() {}\n");
    git(&repo, &["add", "src/Added.kt"]);
    repo
}

const ONLY: [&str; 5] = ["--only", "FunctionNameMinLength", "--no-baseline", "--format", "json"];

#[test]
fn changed_since_and_staged_take_the_files_git_says() {
    let repo = git_repo("git");
    let check = |extra: &[&str]| run_in(&repo, &[&["check"], extra, &ONLY[..]].concat());
    let o = check(&["--changed-since", "HEAD", "--stats"]);
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    assert_eq!(files_reported(&o), ["src/Added.kt", "src/New.kt", "src/Staged.kt", "src/Unstaged.kt", "src/Untracked.kt"]);
    assert!(stderr(&o).contains("checked, and only they"), "{}", stderr(&o));
    // Staged: the index against HEAD (a rename's new name; not what is only in the working tree).
    let o = check(&["--staged"]);
    assert_eq!(files_reported(&o), ["src/Added.kt", "src/New.kt", "src/Staged.kt"]);
    // With paths: the changed files under them.
    let o = check(&["--changed-since", "HEAD", "src/Unstaged.kt", "src/Committed.kt"]);
    assert_eq!(files_reported(&o), ["src/Unstaged.kt"]);
    // From a subdirectory: the root is found above, and git's paths are the repository's.
    let o = run_in(&repo.join("src"), &[&["check", "--changed-since", "HEAD"], &ONLY[..]].concat());
    assert_eq!(files_reported(&o).len(), 5, "{}", stderr(&o));
    // After a commit, nothing has changed since HEAD: a clean run.
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-q", "-m", "more"]);
    let o = check(&["--changed-since", "HEAD"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(files_reported(&o).is_empty());
    let o = check(&["--changed-since", "HEAD~1"]);
    assert_eq!(files_reported(&o), ["src/Added.kt", "src/New.kt", "src/Staged.kt", "src/Unstaged.kt", "src/Untracked.kt"]);
    // A bad ref, and a directory outside any repository: exit 2, saying why.
    let o = check(&["--changed-since", "no-such-ref"]);
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("`no-such-ref` is not a commit"), "{}", stderr(&o));
    let o = check(&["--changed-since", "--all"]);
    assert_eq!(code(&o), 2, "{}", stderr(&o));
    let outside = temp_dir("no-git");
    write(&outside.join("A.kt"), "fun ab() {}\n");
    let o = Command::new(BIN)
        .args([&["check", "--changed-since", "HEAD"], &ONLY[..]].concat())
        .current_dir(&outside)
        .env("GIT_CEILING_DIRECTORIES", outside.parent().unwrap())
        .env("DITTOMARK_CACHE_DIR", "")
        .output()
        .unwrap();
    assert_eq!(code(&o), 2);
    assert!(stderr(&o).contains("not in a git repository"), "{}", stderr(&o));
}

#[test]
fn baseline_entries_of_untargeted_files_are_held() {
    let repo = git_repo("baseline");
    let b = repo.join("baseline.txt");
    let bl = b.to_str().unwrap();
    let only = ["--only", "FunctionNameMinLength", "--baseline", bl];
    let o = run_in(&repo, &[&["baseline"], &only[..]].concat());
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    // Every finding of the targeted files is in the baseline; the other files' entries, not
    // looked for, are not gone: --strict passes.
    let o = run_in(&repo, &[&["check", "--strict", "src/Staged.kt"], &only[..]].concat());
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(!stderr(&o).contains("no longer found"), "{}", stderr(&o));
    let o = run_in(&repo, &[&["check", "--strict", "--changed-since", "HEAD"], &only[..]].concat());
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    // A targeted file's finding fixed: its entry is gone, and --strict fails.
    write(&repo.join("src/Staged.kt"), "fun abc() {}\nfun cd() {}\n");
    let o = run_in(&repo, &[&["check", "--strict", "src/Staged.kt"], &only[..]].concat());
    assert_eq!(code(&o), 1, "{}", stderr(&o));
    assert!(stderr(&o).contains("1 baseline entries no longer found"), "{}", stderr(&o));
    // The same with typed rules on (the whole project analysed): the same answer.
    let typed = ["--only", "FunctionNameMinLength,AbstractClassCanBeConcreteClass", "--baseline", bl];
    let o = run_in(&repo, &[&["check", "--strict", "src/Unstaged.kt"], &typed[..]].concat());
    assert_eq!(code(&o), 0, "{}", stderr(&o));
}

#[test]
fn fix_takes_the_same_targets() {
    let repo = git_repo("fix");
    // Trailing spaces, which ktlint's standard fixers remove: committed in one file (unchanged
    // since HEAD, so not a target), staged in one, changed but not staged in another.
    write(&repo.join("src/Committed.kt"), "fun ab() {}   \n");
    git(&repo, &["commit", "-q", "-m", "spaces", "--", "src/Committed.kt"]);
    for f in ["Staged.kt", "Unstaged.kt"] {
        write(&repo.join("src").join(f), "fun ab() {}   \n");
    }
    git(&repo, &["add", "src/Staged.kt"]);
    let o = run_in(&repo, &["fix", "--staged"]);
    assert_eq!(code(&o), 0, "{}", stderr(&o));
    assert!(stdout(&o).contains("src/Staged.kt"), "{}", stdout(&o));
    assert!(!stdout(&o).contains("Unstaged"), "{}", stdout(&o));
    assert_eq!(std::fs::read_to_string(repo.join("src/Staged.kt")).unwrap(), "fun ab() {}\n");
    assert_eq!(std::fs::read_to_string(repo.join("src/Unstaged.kt")).unwrap(), "fun ab() {}   \n");
    // Files given (as pre-commit passes them), and --dry-run.
    let o = run_in(&repo, &["fix", "--dry-run", "src/Unstaged.kt"]);
    assert_eq!(code(&o), 1);
    assert!(stdout(&o).contains("would fix") && stdout(&o).contains("Unstaged.kt") && !stdout(&o).contains("Committed"), "{}", stdout(&o));
    let o = run_in(&repo, &["fix", "--changed-since", "HEAD", "--dry-run"]);
    assert!(stdout(&o).contains("Unstaged.kt") && !stdout(&o).contains("Committed"), "{}", stdout(&o));
}

#[test]
fn check_and_fix_help_show_the_target_options() {
    for c in ["check", "fix"] {
        let o = run_in(&manifest_dir(), &[c, "--help"]);
        assert_eq!(code(&o), 0);
        for opt in ["PATH...", "--root DIR", "--changed-since REF", "--staged", "--files-from FILE"] {
            assert!(stdout(&o).contains(opt), "{c} --help lacks {opt}");
        }
    }
    let o = run_in(&manifest_dir(), &["help"]);
    assert!(stdout(&o).contains("--changed-since REF"), "{}", stdout(&o));
}
