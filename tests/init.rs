//! `dittomark init`: what it finds in a repository, the `dittomark.toml` it writes (which must
//! load), and that it never replaces one without `--force`.

use dittomark::config::Config;
use dittomark::rules::detekt_versions::DetektVersion;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const BIN: &str = env!("CARGO_BIN_EXE_dittomark");

fn run(args: &[&str]) -> Output {
    Command::new(BIN).args(args).env_remove("GITHUB_ACTIONS").env("DITTOMARK_CACHE_DIR", "").output().expect("run dittomark")
}

/// Run in `dir`: commands printed with a ROOT given relative to it are then the same everywhere.
fn run_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN).args(args).current_dir(dir).env_remove("GITHUB_ACTIONS").env("DITTOMARK_CACHE_DIR", "").output().expect("run dittomark")
}

fn code(o: &Output) -> i32 {
    o.status.code().expect("exit code")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dittomark-init-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dittomark::paths::canonical(&dir).unwrap()
}

fn write(root: &Path, rel: &str, content: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, content).unwrap();
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// An Android repository with everything `init` looks for.
fn full_repo(tag: &str) -> PathBuf {
    let root = temp_dir(tag);
    write(&root, "settings.gradle.kts", "include(\":app\", \":core\")\n");
    write(&root, "build.gradle.kts", "plugins { alias(libs.plugins.detekt) }\n\ndetekt {\n    buildUponDefaultConfig = true // as detekt recommends\n}\n");
    write(&root, "app/build.gradle.kts", "android {\n    defaultConfig {\n        minSdk = libs.versions.minSdk.get().toInt()\n        // minSdk = 19\n    }\n}\n");
    write(&root, "core/build.gradle.kts", "android { defaultConfig { minSdk = 26 } }\n");
    write(&root, "core/src/main/AndroidManifest.xml", "<manifest><uses-sdk android:minSdkVersion=\"21\"/></manifest>\n");
    write(&root, "core/src/main/kotlin/core/A.kt", "package core\n\nclass A\n");
    write(&root, "gradle/libs.versions.toml", "[versions]\ndetekt = \"2.0.0-alpha.5\"\nminSdk = \"24\"\n\n[plugins]\ndetekt = { id = \"dev.detekt\", version.ref = \"detekt\" }\n");
    write(&root, "config/detekt/detekt.yml", "style:\n  MagicNumber:\n    active: false\n");
    write(&root, "config/detekt/detekt-compose.yml", "Compose:\n  ModifierMissing:\n    active: true\n");
    write(&root, "tools/lint/lint.xml", "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<lint>\n    <issue id=\"Typos\" severity=\"ignore\" />\n</lint>\n");
    write(&root, "app/lint.xml", "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<lint>\n    <issue id=\"HardcodedText\" severity=\"error\" />\n</lint>\n");
    write(&root, ".editorconfig", "root = true\n\n[*.{kt,kts}]\nktlint_code_style = android_studio\n");
    write(&root, "config/detekt/baseline.xml", "<?xml version=\"1.0\" ?>\n<SmellBaseline>\n  <ManuallySuppressedIssues/>\n  <CurrentIssues/>\n</SmellBaseline>\n");
    write(&root, "app/lint-baseline.xml", "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<issues format=\"6\" by=\"lint 8.7.0\">\n</issues>\n");
    write(&root, "core/ktlint-baseline.xml", "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<baseline version=\"1.0\">\n</baseline>\n");
    root
}

#[test]
fn init_detects_what_the_repository_has_and_writes_a_file_that_loads() {
    let root = full_repo("full");
    let (parent, name) = (root.parent().unwrap(), root.file_name().unwrap().to_str().unwrap());
    let o = run_in(parent, &["init", name]);
    assert_eq!(code(&o), 0, "{}", text(&o.stderr));
    let toml = std::fs::read_to_string(root.join("dittomark.toml")).unwrap();
    for line in [
        "baseline = \"dittomark-baseline.txt\"\n",
        "config = \"config/detekt/detekt.yml\"\n",
        "# Also found: config/detekt/detekt-compose.yml.",
        "build-upon-default-config = true\n",
        "config-version = \"2.0.0-alpha.5\"\n",
        // A lint.xml in a module's directory is read anyway; one elsewhere is named.
        "# Found app/lint.xml, which, in a module's directory, is read for that module: no key needed.",
        "config = \"tools/lint/lint.xml\"\n",
        // The modules differ: 24 (the catalog, through app's script), 26, 21 (core's manifest).
        "#   24  app/build.gradle.kts\n",
        "#   26  core/build.gradle.kts\n",
        "#   21  core/src/main/AndroidManifest.xml\n",
        "min-sdk = 26\n",
        "[ktlint]\n# Found .editorconfig",
        "enabled = true\n",
    ] {
        assert!(toml.contains(line), "{line:?} not in\n{toml}");
    }
    // Comments are not read: `// minSdk = 19`.
    assert!(!toml.contains("19"), "{toml}");

    // The file loads, and says what it was written to say.
    let cfg = Config::load(root.clone(), &root.join("dittomark.toml")).unwrap();
    assert!(cfg.detekt_text.contains("MagicNumber"));
    assert_eq!(cfg.detekt_version, DetektVersion::Alpha5);
    assert!(cfg.detekt_defaults);
    assert_eq!((cfg.min_sdk, cfg.min_sdk_known), (26, true));
    assert!(cfg.ktlint_enabled);
    assert_eq!(cfg.lint_issues.len(), 1);
    assert_eq!(cfg.baseline, Some(root.join("dittomark-baseline.txt")));

    // What it found, and the commands to run next: the baselines' import first.
    let out = text(&o.stdout);
    assert!(out.contains("detekt configuration: config/detekt/detekt.yml"), "{out}");
    let import = format!("  dittomark baseline {name} --import app/lint-baseline.xml --import config/detekt/baseline.xml --import core/ktlint-baseline.xml\n");
    assert!(out.contains(&import), "{import:?} not in\n{out}");
    assert!(out.contains(&format!("  dittomark model {name}\n")), "{out}");
    assert!(out.contains(&format!("  dittomark check {name} --changed-since origin/main\n")), "{out}");

    // The import it prints runs, and `check` runs with the configuration.
    let o = run_in(parent, &["baseline", name, "--import", "app/lint-baseline.xml", "--import", "config/detekt/baseline.xml", "--import", "core/ktlint-baseline.xml"]);
    assert_eq!(code(&o), 0, "{}", text(&o.stderr));
    assert!(root.join("dittomark-baseline.txt").is_file());
    let o = run(&["check", s(&root)]);
    assert_eq!(code(&o), 0, "{}\n{}", text(&o.stdout), text(&o.stderr));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn init_never_overwrites_without_force() {
    let root = full_repo("force");
    write(&root, "dittomark.toml", "# mine\n");
    let o = run(&["init", s(&root)]);
    assert_eq!(code(&o), 2);
    let err = text(&o.stderr);
    assert!(err.contains("dittomark.toml already exists") && err.contains("--force"), "{err}");
    assert_eq!(std::fs::read_to_string(root.join("dittomark.toml")).unwrap(), "# mine\n");

    let o = run(&["init", s(&root), "--force", "--quiet"]);
    assert_eq!(code(&o), 0, "{}", text(&o.stderr));
    assert!(o.stdout.is_empty());
    let toml = std::fs::read_to_string(root.join("dittomark.toml")).unwrap();
    assert!(toml.contains("config = \"config/detekt/detekt.yml\""), "{toml}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn init_in_a_bare_repository_writes_the_defaults_commented() {
    let root = temp_dir("bare");
    write(&root, "build.gradle.kts", "android {\n    defaultConfig {\n        minSdkVersion(23)\n    }\n}\n");
    write(&root, "src/main/kotlin/A.kt", "class A\n");
    let o = run(&["init", s(&root)]);
    assert_eq!(code(&o), 0, "{}", text(&o.stderr));
    let toml = std::fs::read_to_string(root.join("dittomark.toml")).unwrap();
    for line in ["# config = \"config/detekt/detekt.yml\"", "# build-upon-default-config = false", "# No lint.xml found.", "min-sdk = 23\n", "# No .editorconfig found", "# enabled = true", "# require-model = true"] {
        assert!(toml.contains(line), "{line:?} not in\n{toml}");
    }
    assert!(!toml.contains("config-version"), "{toml}");
    let cfg = Config::load(root.clone(), &root.join("dittomark.toml")).unwrap();
    assert!(!cfg.ktlint_enabled && cfg.detekt_text.is_empty() && cfg.lint_issues.is_empty());
    assert_eq!((cfg.min_sdk, cfg.min_sdk_known), (23, true));
    let out = text(&o.stdout);
    assert!(!out.contains("--import"), "{out}");
    let _ = std::fs::remove_dir_all(&root);

    // Not a directory: an error, and nothing written.
    let o = run(&["init", "/no/such/dir/anywhere"]);
    assert_eq!(code(&o), 2);
    assert!(text(&o.stderr).contains("not a directory"));
}

#[test]
fn a_detekt_version_dittomark_does_not_follow_is_noted_not_written() {
    let root = temp_dir("old-detekt");
    write(&root, "settings.gradle", "include ':app'\n");
    write(&root, "build.gradle", "plugins {\n    id 'io.gitlab.arturbosch.detekt' version '1.23.7'\n}\n");
    write(&root, "detekt.yml", "style:\n  MaxLineLength:\n    maxLineLength: 140\n");
    write(&root, "lint.xml", "<lint/>\n");
    let o = run(&["init", s(&root)]);
    assert_eq!(code(&o), 0, "{}", text(&o.stderr));
    let toml = std::fs::read_to_string(root.join("dittomark.toml")).unwrap();
    assert!(toml.contains("config = \"detekt.yml\"\n"), "{toml}");
    assert!(toml.contains("# The build uses detekt 1.23.7 (build.gradle)"), "{toml}");
    assert!(!toml.contains("config-version ="), "{toml}");
    // The root's lint.xml is read without a key.
    assert!(toml.contains("# Found lint.xml, which, at the root, is read for every module"), "{toml}");
    assert!(!toml.contains("\nconfig = \"lint.xml\""), "{toml}");
    Config::load(root.clone(), &root.join("dittomark.toml")).unwrap();
    let _ = std::fs::remove_dir_all(&root);
}
