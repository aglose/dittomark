//! `dittomark model`: run the project's Gradle wrapper with an init script and write the model.

use super::{key, Artifact, GeneratedField, Model, Module, Placeholder, MODEL_FILE};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const INIT_SCRIPT: &str = include_str!("classpath.init.gradle");
const TASK: &str = "dittomarkModel";

/// The arguments every run needs.
const GRADLE_ARGS: &[&str] = &[
    // The init script reaches into every project, which isolated projects forbid, and its tasks
    // read the project model, which the configuration cache cannot store.
    "-Dorg.gradle.unsafe.isolated-projects=false",
    "-Dorg.gradle.isolated-projects=false",
    "--no-configuration-cache",
    // One module that fails does not keep the others out of the model.
    "--continue",
    "--quiet",
    "--console=plain",
];

const USAGE: &str = "\
Usage: dittomark model [ROOT] [--gradlew PATH] [--java-home DIR] [--quiet] [-- GRADLE_ARGS…]

Runs ROOT's Gradle wrapper and writes ROOT/.dittomark/model: each module's compile classpaths,
android.jar, the JDK, lint/detekt configuration, and source sets, for `check`. Run it again
when the build files change (`check` says when). No project code is compiled; Gradle may download
what the build's dependencies need.

  --gradlew PATH    Path to the Gradle wrapper (`gradlew` / `gradlew.bat`), else searched in ROOT and ancestors
  --java-home DIR   JAVA_HOME for Gradle, if the build wants another JDK than the environment's
  --quiet           Print only warnings and errors
  -- GRADLE_ARGS    Passed to Gradle as they are (`-- --offline --stacktrace`)
";

struct Args {
    root: PathBuf,
    gradlew: Option<PathBuf>,
    java_home: Option<PathBuf>,
    quiet: bool,
    gradle: Vec<String>,
}

/// The command line after `model`. Returns the exit code: 0 for a complete model, 1 for one
/// written with parts missing; an error when none was written.
pub fn command(args: &[String]) -> Result<i32, String> {
    let mut a = Args { root: PathBuf::from("."), gradlew: None, java_home: None, quiet: false, gradle: Vec::new() };
    let mut it = args.iter();
    let mut root_set = false;
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--" => a.gradle.extend(it.by_ref().cloned()),
            "--gradlew" => a.gradlew = Some(PathBuf::from(it.next().ok_or("--gradlew needs a value")?)),
            "--java-home" => a.java_home = Some(PathBuf::from(it.next().ok_or("--java-home needs a value")?)),
            "--quiet" => a.quiet = true,
            "--help" | "-h" => {
                print!("{USAGE}");
                return Ok(0);
            }
            _ if arg.starts_with('-') => return Err(format!("unknown option `{arg}` (Gradle's own go after `--`)")),
            _ if !root_set => {
                a.root = PathBuf::from(arg);
                root_set = true;
            }
            _ => return Err(format!("unexpected argument `{arg}`")),
        }
    }
    generate(&a)
}

fn find_wrapper(root: &Path, explicit: Option<&Path>) -> Result<PathBuf, String> {
    let name = if cfg!(windows) { "gradlew.bat" } else { "gradlew" };
    if let Some(p) = explicit {
        let cand = if p.is_file() { p.to_path_buf() } else { root.join(p) };
        if !cand.is_file() {
            return Err(format!("{}: Gradle wrapper not found", p.display()));
        }
        return Ok(cand.canonicalize().map(crate::paths::plain).unwrap_or(cand));
    }
    let mut dir = Some(root);
    while let Some(d) = dir {
        let cand = d.join(name);
        if cand.is_file() {
            return Ok(cand);
        }
        dir = d.parent();
    }
    Err(format!(
        "{}: no Gradle wrapper in this directory or its ancestors; pass --gradlew PATH or run `dittomark model` on the directory of the Gradle build",
        root.join(name).display()
    ))
}

fn generate(a: &Args) -> Result<i32, String> {
    let root = crate::paths::plain(a.root.canonicalize().map_err(|e| format!("{}: {e}", a.root.display()))?);
    let wrapper = find_wrapper(&root, a.gradlew.as_deref())?;
    if let Some(j) = &a.java_home {
        if !j.join("bin").is_dir() {
            return Err(format!("{}: not a JDK (no bin/ in it)", j.display()));
        }
    }
    let work = Work::new()?;
    let script = work.dir.join("dittomark.init.gradle");
    let raw_file = work.dir.join("gradle-model.tsv");
    std::fs::write(&script, INIT_SCRIPT).map_err(|e| format!("{}: {e}", script.display()))?;

    // Taken before Gradle runs: a build file edited meanwhile makes the model stale.
    let key = key::staleness_key(&root);

    let mut args: Vec<String> = vec!["--init-script".into(), script.display().to_string(), TASK.into()];
    args.push(format!("-Ddittomark.out={}", raw_file.display()));
    args.extend(GRADLE_ARGS.iter().map(|s| s.to_string()));
    args.extend(a.gradle.iter().cloned());
    let mut cmd = launch(&wrapper);
    cmd.args(&args).current_dir(&root);
    if let Some(j) = &a.java_home {
        cmd.env("JAVA_HOME", j);
    }
    if !a.quiet {
        eprintln!("dittomark: running Gradle in {} (it configures every module, which can take minutes)", root.display());
    }
    let t = Instant::now();
    let status = cmd.status().map_err(|e| format!("{}: {e}", wrapper.display()))?;
    let took = t.elapsed().as_secs_f64();

    let raw = std::fs::read_to_string(&raw_file).unwrap_or_default();
    let (mut model, java_home) = read_raw(&raw, &root);
    let rerun = || {
        let env = a.java_home.as_ref().map(|j| format!("JAVA_HOME={} ", quote(&j.display().to_string()))).unwrap_or_default();
        let w = if wrapper.parent() == Some(root.as_path()) { "./gradlew".to_string() } else { quote(&wrapper.display().to_string()) };
        let mut line = format!("cd {} && {env}{w}", quote(&root.display().to_string()));
        for arg in args.iter().filter(|a| *a != "--quiet") {
            line.push(' ');
            line.push_str(&quote(arg));
        }
        line
    };
    if model.modules.is_empty() {
        // Kept, so that the command printed here can be run.
        work.keep();
        let why = if status.success() {
            "Gradle ran, but no project has a compile classpath".to_string()
        } else {
            format!("Gradle failed ({status}); its messages are above. If it asks for another Java version, pass --java-home")
        };
        return Err(format!("no model written: {why}.\nTo run Gradle again by hand:\n  {}", rerun()));
    }
    model.key = key;
    model.jdk = java_home.as_deref().and_then(java_base);
    model.jdk_release = model.jdk.as_deref().and_then(super::portable::jdk_release);
    if model.jdk.is_none() {
        let at = java_home.map(|p| p.display().to_string()).unwrap_or_default();
        model.failed.push(("java.base".into(), format!("no jmods/java.base.jmod or rt.jar in the JDK {at}")));
    }

    // A task can fail without saying what it could not resolve; the model is partial all the same.
    if !status.success() && model.failed.is_empty() {
        model.failed.push(("Gradle".into(), format!("failed ({status}) before every module was read")));
    }

    let target = root.join(MODEL_FILE);
    write_model(&target, &model, &root)?;

    let complete = model.failed.is_empty();
    if !a.quiet {
        let android = model.modules.iter().filter(|m| !m.boot.is_empty()).count();
        eprintln!(
            "dittomark: wrote {}: {} modules ({android} Android), {} compile classpaths, {} library files, in {took:.0} s",
            target.display(),
            model.modules.len(),
            model.modules.iter().map(|m| m.classpaths.len()).sum::<usize>(),
            model.artifacts.len(),
        );
    }
    if key::staleness_key(&root) != model.key {
        eprintln!("dittomark: warning: build files changed while Gradle ran; `check` will call the model out of date");
    }
    if !complete {
        work.keep();
        if !status.success() {
            eprintln!("dittomark: warning: Gradle failed ({status}); its messages are above");
        }
        if !model.failed.is_empty() {
            eprintln!("dittomark: warning: {} things could not be resolved:", model.failed.len());
            for (what, why) in model.failed.iter().take(10) {
                eprintln!("  {what}: {}", shorten(why, 200));
            }
            if model.failed.len() > 10 {
                eprintln!("  … and {} more (the `failed` lines of the model)", model.failed.len() - 10);
            }
        }
        eprintln!("dittomark: the model is incomplete; the libraries it lacks are unknown to `check`. To run Gradle again by hand:\n  {}", rerun());
        return Ok(1);
    }
    Ok(0)
}

fn shorten(s: &str, max: usize) -> String {
    match s.char_indices().nth(max) {
        Some((i, _)) => format!("{}…", &s[..i]),
        None => s.to_string(),
    }
}

/// `s` as one word of a POSIX shell.
pub(crate) fn quote(s: &str) -> String {
    if !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_./=:,+@".contains(&b)) {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

fn launch(wrapper: &Path) -> Command {
    if cfg!(windows) {
        let mut c = Command::new("cmd");
        c.arg("/c").arg(wrapper);
        return c;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // A wrapper checked out without its executable bit is still a shell script.
        if std::fs::metadata(wrapper).is_ok_and(|m| m.permissions().mode() & 0o111 == 0) {
            let mut c = Command::new("sh");
            c.arg(wrapper);
            return c;
        }
    }
    Command::new(wrapper)
}

/// A temporary directory of this run's own, removed unless kept.
struct Work {
    dir: PathBuf,
    kept: std::cell::Cell<bool>,
}

impl Work {
    fn new() -> Result<Work, String> {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("dittomark-model-{}-{nanos}", std::process::id()));
        // Not `create_dir_all`: a directory someone else made is not ours to run a script from.
        std::fs::create_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        Ok(Work { dir, kept: std::cell::Cell::new(false) })
    }

    fn keep(&self) {
        self.kept.set(true);
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        if !self.kept.get() {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }
}

/// The JDK's `java.base` in a Java home: its jmod, or a Java 8's `rt.jar`.
fn java_base(home: &Path) -> Option<PathBuf> {
    ["jmods/java.base.jmod", "jre/lib/rt.jar", "lib/rt.jar"].iter().map(|p| home.join(p)).find(|p| p.is_file())
}

#[derive(Default)]
struct RawModule {
    dir: String,
    kind: Option<String>,
    min_sdk: Option<u32>,
    target_sdk: Option<u32>,
    boot: Vec<PathBuf>,
    project_deps: Vec<String>,
    /// Configuration → its artifacts' numbers, in the order given.
    classpaths: BTreeMap<String, Vec<usize>>,
    /// Configuration → its library manifests' numbers, in the order given.
    manifests: BTreeMap<String, Vec<usize>>,
    placeholders: Vec<Placeholder>,
    res_values: Vec<GeneratedField>,
    build_config_fields: Vec<GeneratedField>,
    lint: crate::lintopts::LintOptions,
    vector_support_lib: Option<bool>,
    source_dirs: Vec<super::SourceDir>,
    detekt: Vec<super::DetektModel>,
}

fn rel_path(raw: &str, root: &Path) -> String {
    let p = Path::new(raw);
    match p.strip_prefix(root) {
        Ok(r) if r.as_os_str().is_empty() => ".".into(),
        Ok(r) => r.to_string_lossy().replace('\\', "/"),
        Err(_) => raw.replace('\\', "/"),
    }
}

/// What the init script wrote (its header says what), as a model without a key or JDK, and the
/// daemon's Java home. Lines come in whatever order the projects ran; the model does not
/// depend on it.
fn read_raw(raw: &str, root: &Path) -> (Model, Option<PathBuf>) {
    let mut java_home = None;
    let mut modules: BTreeMap<&str, RawModule> = BTreeMap::new();
    let mut ids: HashMap<(&str, &str), usize> = HashMap::new();
    let mut artifacts: Vec<(&str, &str)> = Vec::new();
    let mut manifest_ids: HashMap<(&str, &str), usize> = HashMap::new();
    let mut lib_manifests: Vec<(&str, &str)> = Vec::new();
    let mut model = Model::default();
    let detekt_of = |m: &mut RawModule, task: &str| -> usize {
        if let Some(i) = m.detekt.iter().position(|d| d.task == task) {
            i
        } else {
            m.detekt.push(super::DetektModel { task: task.to_string(), ..Default::default() });
            m.detekt.len() - 1
        }
    };
    for line in raw.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        match (f.first().copied(), f.len()) {
            (Some("jdk"), 2) => java_home = Some(PathBuf::from(f[1])),
            (Some("module"), 3) => {
                modules.entry(f[1]).or_default().dir = rel_path(f[2], root);
            }
            (Some("kind"), 3) => {
                modules.entry(f[1]).or_default().kind = Some(f[2].into());
            }
            (Some("sdk"), 4) => {
                let m = modules.entry(f[1]).or_default();
                if let Ok(n) = f[2].parse() {
                    m.min_sdk = Some(n);
                }
                if let Ok(n) = f[3].parse() {
                    m.target_sdk = Some(n);
                }
            }
            (Some("placeholder"), n) if n >= 4 => {
                let p = Placeholder { scope: f[2].into(), name: f[3].into(), value: f.get(4).copied().unwrap_or("").into() };
                let list = &mut modules.entry(f[1]).or_default().placeholders;
                if !list.contains(&p) {
                    list.push(p);
                }
            }
            (Some(which @ ("res-value" | "build-config-field")), n) if n >= 5 => {
                let g = GeneratedField { scope: f[2].into(), kind: f[3].into(), name: f[4].into(), value: f.get(5).copied().unwrap_or("").into() };
                let m = modules.entry(f[1]).or_default();
                let list = if which == "res-value" { &mut m.res_values } else { &mut m.build_config_fields };
                if !list.contains(&g) {
                    list.push(g);
                }
            }
            (Some("lint-flag"), 4) => {
                if let Ok(v) = f[3].parse::<bool>() {
                    let lint = &mut modules.entry(f[1]).or_default().lint;
                    match f[2] {
                        "warningsAsErrors" => lint.warnings_as_errors = Some(v),
                        "ignoreWarnings" => lint.ignore_warnings = Some(v),
                        "checkAllWarnings" => lint.check_all_warnings = Some(v),
                        "ignoreTestSources" => lint.ignore_test_sources = Some(v),
                        "ignoreTestFixturesSources" => lint.ignore_test_fixtures_sources = Some(v),
                        "checkTestSources" => lint.check_test_sources = Some(v),
                        "checkDependencies" => lint.check_dependencies = Some(v),
                        "abortOnError" => lint.abort_on_error = Some(v),
                        "checkReleaseBuilds" => lint.check_release_builds = Some(v),
                        _ => {}
                    }
                }
            }
            (Some("lint-list"), n) if n >= 3 => {
                let ids: Vec<String> = f.get(3).copied().unwrap_or("").split(' ').filter(|s| !s.is_empty()).map(str::to_string).collect();
                let lint = &mut modules.entry(f[1]).or_default().lint;
                match f[2] {
                    "disable" => lint.disable.extend(ids),
                    "enable" => lint.enable.extend(ids),
                    name => lint.add(name, &ids),
                }
            }
            (Some("lint-file"), 4) => {
                let path = rel_path(f[3], root);
                let lint = &mut modules.entry(f[1]).or_default().lint;
                match f[2] {
                    "lintConfig" if !lint.lint_config.contains(&path) => lint.lint_config.push(path),
                    "baseline" => lint.baseline = Some(path),
                    _ => {}
                }
            }
            (Some("vector-support"), 3) => {
                if let Ok(v) = f[2].parse::<bool>() {
                    modules.entry(f[1]).or_default().vector_support_lib = Some(v);
                }
            }
            (Some("src-dir"), 5) => {
                let sd = super::SourceDir { set: f[2].into(), kind: f[3].into(), path: rel_path(f[4], root) };
                let list = &mut modules.entry(f[1]).or_default().source_dirs;
                if !list.contains(&sd) {
                    list.push(sd);
                }
            }
            (Some("detekt-config"), 4) => {
                let path = rel_path(f[3], root);
                let m = modules.entry(f[1]).or_default();
                let i = detekt_of(m, f[2]);
                if !m.detekt[i].config.contains(&path) {
                    m.detekt[i].config.push(path);
                }
            }
            (Some("detekt-include"), 4) => {
                let m = modules.entry(f[1]).or_default();
                let i = detekt_of(m, f[2]);
                if !m.detekt[i].includes.iter().any(|s| s == f[3]) {
                    m.detekt[i].includes.push(f[3].into());
                }
            }
            (Some("detekt-exclude"), 4) => {
                let m = modules.entry(f[1]).or_default();
                let i = detekt_of(m, f[2]);
                if !m.detekt[i].excludes.iter().any(|s| s == f[3]) {
                    m.detekt[i].excludes.push(f[3].into());
                }
            }
            (Some("detekt-flag"), 5) => {
                if let Ok(v) = f[4].parse::<bool>() {
                    let m = modules.entry(f[1]).or_default();
                    let i = detekt_of(m, f[2]);
                    match f[3] {
                        "buildUponDefaultConfig" => m.detekt[i].build_upon_default_config = Some(v),
                        "allRules" => m.detekt[i].all_rules = Some(v),
                        _ => {}
                    }
                }
            }
            (Some("detekt-baseline"), 4) => {
                let path = rel_path(f[3], root);
                let m = modules.entry(f[1]).or_default();
                let i = detekt_of(m, f[2]);
                m.detekt[i].baseline = Some(path);
            }
            (Some("boot"), 3) => modules.entry(f[1]).or_default().boot.push(f[2].into()),
            (Some("project-dep"), 3) => {
                modules.entry(f[1]).or_default().project_deps.push(f[2].into());
            }
            (Some("config"), 3) => {
                modules.entry(f[1]).or_default().classpaths.entry(f[2].into()).or_default();
            }
            (Some("artifact"), 5) => {
                let next = artifacts.len();
                let id = *ids.entry((f[3], f[4])).or_insert(next);
                if id == next {
                    artifacts.push((f[3], f[4]));
                }
                modules.entry(f[1]).or_default().classpaths.entry(f[2].into()).or_default().push(id);
            }
            (Some("manifest-config"), 3) => {
                modules.entry(f[1]).or_default().manifests.entry(f[2].into()).or_default();
            }
            (Some("manifest"), 5) => {
                let next = lib_manifests.len();
                let id = *manifest_ids.entry((f[3], f[4])).or_insert(next);
                if id == next {
                    lib_manifests.push((f[3], f[4]));
                }
                modules.entry(f[1]).or_default().manifests.entry(f[2].into()).or_default().push(id);
            }
            (Some("error"), n) if n >= 3 => model.failed.push((format!("{} {}", f[1], f[2]), f.get(3).copied().unwrap_or("").into())),
            _ => {}
        }
    }
    // Numbered by name, so that two runs of the same build write the same file.
    let mut order: Vec<usize> = (0..artifacts.len()).collect();
    order.sort_by_key(|&i| artifacts[i]);
    let mut number = vec![0; order.len()];
    for (new, &old) in order.iter().enumerate() {
        number[old] = new;
    }
    model.artifacts = order.iter().map(|&i| Artifact { coordinates: artifacts[i].0.into(), path: artifacts[i].1.into() }).collect();

    let mut m_order: Vec<usize> = (0..lib_manifests.len()).collect();
    m_order.sort_by_key(|&i| lib_manifests[i]);
    let mut m_number = vec![0; m_order.len()];
    for (new, &old) in m_order.iter().enumerate() {
        m_number[old] = new;
    }
    model.lib_manifests = m_order.iter().map(|&i| Artifact { coordinates: lib_manifests[i].0.into(), path: lib_manifests[i].1.into() }).collect();

    model.modules = modules
        .into_iter()
        .map(|(path, mut m)| {
            m.project_deps.sort();
            m.project_deps.dedup();
            Module {
                path: path.into(),
                dir: m.dir,
                kind: m.kind,
                min_sdk: m.min_sdk,
                target_sdk: m.target_sdk,
                boot: m.boot,
                project_deps: m.project_deps,
                classpaths: m.classpaths.into_iter().map(|(n, ids)| (n, ids.into_iter().map(|i| number[i]).collect())).collect(),
                manifests: m.manifests.into_iter().map(|(n, ids)| (n, ids.into_iter().map(|i| m_number[i]).collect())).collect(),
                placeholders: m.placeholders,
                res_values: m.res_values,
                build_config_fields: m.build_config_fields,
                lint: m.lint,
                vector_support_lib: m.vector_support_lib,
                source_dirs: m.source_dirs,
                detekt: m.detekt,
            }
        })
        .collect();
    model.failed.sort();
    model.failed.dedup();
    (model, java_home)
}

/// Write `model` to `target`, its paths portable: under this environment's homes, or `root`.
fn write_model(target: &Path, model: &Model, root: &Path) -> Result<(), String> {
    let homes = super::portable::Homes::from_env().with_root(root);
    let dir = target.parent().expect("the model file is in a directory");
    let fail = |p: &Path, e: std::io::Error| format!("{}: {e}", p.display());
    std::fs::create_dir_all(dir).map_err(|e| fail(dir, e))?;
    let ignore = dir.join(".gitignore");
    if !ignore.exists() {
        std::fs::write(&ignore, "*\n").map_err(|e| fail(&ignore, e))?;
    }
    // Written beside it and renamed: a `check` meanwhile reads the old model or the new one.
    let partial = dir.join(format!("model.{}.tmp", std::process::id()));
    std::fs::write(&partial, model.write_with(&homes)).map_err(|e| fail(&partial, e))?;
    std::fs::rename(&partial, target).map_err(|e| fail(target, e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gradle_output_becomes_a_model() {
        let raw = "jdk\t/jdk\n\
                   module\t:lib\t/p/lib\n\
                   kind\t:lib\tlib\n\
                   sdk\t:lib\t24\t\n\
                   config\t:lib\tcompileClasspath\n\
                   artifact\t:lib\tcompileClasspath\tz:z:1\t/c/z.jar\n\
                   artifact\t:lib\tcompileClasspath\ta:a:1\t/c/a.jar\n\
                   jdk\t/jdk\n\
                   module\t:\t/p\n\
                   module\t:app\t/p/app\n\
                   kind\t:app\tapp\n\
                   sdk\t:app\t24\t35\n\
                   boot\t:app\t/sdk/platforms/android-36/android.jar\n\
                   project-dep\t:app\t:lib\n\
                   project-dep\t:app\t:lib\n\
                   config\t:app\tdebugCompileClasspath\n\
                   artifact\t:app\tdebugCompileClasspath\ta:a:1\t/c/a.jar\n\
                   config\t:app\treleaseCompileClasspath\n\
                   manifest-config\t:app\tdebugRuntimeClasspath\n\
                   manifest\t:app\tdebugRuntimeClasspath\tandroidx.core:core:1.13.0\t/c/core/AndroidManifest.xml\n\
                   error\t:app\treleaseCompileClasspath: x:y:1\tnot found\n\
                   a line cut short";
        let (m, home) = read_raw(raw, Path::new("/p"));
        assert_eq!(home, Some(PathBuf::from("/jdk")));
        assert_eq!(m.artifacts.iter().map(|a| a.coordinates.as_str()).collect::<Vec<_>>(), ["a:a:1", "z:z:1"]);
        assert_eq!(m.lib_manifests.iter().map(|a| a.coordinates.as_str()).collect::<Vec<_>>(), ["androidx.core:core:1.13.0"]);
        assert_eq!(m.modules.iter().map(|m| (m.path.as_str(), m.dir.as_str())).collect::<Vec<_>>(), [(":", "."), (":app", "app"), (":lib", "lib")]);
        assert_eq!(m.modules[1].kind.as_deref(), Some("app"));
        assert_eq!(m.modules[1].min_sdk, Some(24));
        assert_eq!(m.modules[1].target_sdk, Some(35));
        assert_eq!(m.modules[1].project_deps, vec![":lib"]);
        assert_eq!(m.modules[1].boot.len(), 1);
        assert_eq!(m.modules[1].classpaths, [("debugCompileClasspath".to_string(), vec![0]), ("releaseCompileClasspath".to_string(), vec![])]);
        assert_eq!(m.modules[1].manifests, [("debugRuntimeClasspath".to_string(), vec![0])]);
        assert_eq!(m.modules[2].kind.as_deref(), Some("lib"));
        assert_eq!(m.modules[2].min_sdk, Some(24));
        assert_eq!(m.modules[2].target_sdk, None);
        assert_eq!(m.modules[2].classpaths, [("compileClasspath".to_string(), vec![1, 0])]);
        assert_eq!(m.failed, [(":app releaseCompileClasspath: x:y:1".to_string(), "not found".to_string())]);
    }

    #[test]
    fn placeholders_res_values_and_build_config_fields_are_kept_per_scope() {
        let raw = "module\t:app\t/p/app\n\
                   placeholder\t:app\tdefaultConfig\tauthority\tcom.example\n\
                   placeholder\t:app\tflavor:paid\tauthority\tcom.example.paid\n\
                   placeholder\t:app\tbuildType:debug\tblank\t\n\
                   placeholder\t:app\tdefaultConfig\tauthority\tcom.example\n\
                   res-value\t:app\tdefaultConfig\tstring\thost\texample.com\n\
                   res-value\t:app\tflavor:paid\tstring\thost\tpaid.example.com\n\
                   build-config-field\t:app\tdefaultConfig\tString\tHOST\t\"example.com\"\n\
                   build-config-field\t:app\tbuildType:release\tboolean\tVERBOSE\tfalse\n\
                   placeholder\t:app\ttoo-short";
        let (m, _) = read_raw(raw, Path::new("/p"));
        let app = &m.modules[0];
        // In the order given, each once; an empty value stays.
        assert_eq!(app.placeholders.len(), 3);
        assert_eq!(app.placeholder("authority"), Some("com.example"));
        assert_eq!(app.placeholders_named("authority").map(|p| p.scope.as_str()).collect::<Vec<_>>(), ["defaultConfig", "flavor:paid"]);
        assert_eq!(app.placeholders[2], Placeholder { scope: "buildType:debug".into(), name: "blank".into(), value: String::new() });
        assert_eq!(app.placeholder("blank"), None);
        assert_eq!(app.res_values_named("host").map(|g| g.value.as_str()).collect::<Vec<_>>(), ["example.com", "paid.example.com"]);
        assert_eq!(app.build_config_fields_named("HOST").next().map(|g| (g.kind.as_str(), g.value.as_str())), Some(("String", "\"example.com\"")));
        assert_eq!(app.build_config_fields.len(), 2);
        // They survive the model file.
        let again = Model::parse(&Model { key: "k".into(), ..m }.write()).unwrap();
        assert_eq!(again.modules[0].placeholders.len(), 3);
        assert_eq!(again.modules[0].res_values.len(), 2);
        assert_eq!(again.modules[0].build_config_fields[1].scope, "buildType:release");
    }

    #[test]
    fn rerun_words_are_quoted_for_a_shell() {
        assert_eq!(quote("-Ddittomark.out=/tmp/a.tsv"), "-Ddittomark.out=/tmp/a.tsv");
        assert_eq!(quote("/My Projects/it's"), "'/My Projects/it'\\''s'");
    }

    #[test]
    fn find_wrapper_walks_ancestors_and_honors_explicit_path() {
        let base = std::env::temp_dir().join(format!("dittomark-gradlew-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let name = if cfg!(windows) { "gradlew.bat" } else { "gradlew" };
        let sub = base.join("composite/sub");
        let other = base.join("other");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::create_dir_all(&other).unwrap();
        let root_gw = base.join(name);
        let custom_gw = other.join("custom-gw");
        std::fs::write(&root_gw, "#!/bin/sh\n").unwrap();
        std::fs::write(&custom_gw, "#!/bin/sh\n").unwrap();

        assert_eq!(find_wrapper(&sub, None).unwrap(), root_gw);
        assert_eq!(find_wrapper(&sub, Some(&custom_gw)).unwrap(), custom_gw.canonicalize().map(crate::paths::plain).unwrap());
        let err = find_wrapper(&sub, Some(Path::new("missing-gw"))).unwrap_err();
        assert!(err.contains("Gradle wrapper not found"), "{err}");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn read_raw_parses_lint_vector_source_dirs_and_detekt_records() {
        let raw = "\
module\t:app\t/p/app
lint-flag\t:app\twarningsAsErrors\ttrue
lint-flag\t:app\tcheckDependencies\ttrue
lint-list\t:app\tdisable\tHardcodedText IconLocation
lint-list\t:app\tfatal\tMissingPermission
lint-file\t:app\tlintConfig\t/p/app/lint.xml
lint-file\t:app\tbaseline\t/p/app/lint-baseline.xml
vector-support\t:app\ttrue
src-dir\t:app\tmain\tres\t/p/app/custom-res
src-dir\t:app\tmain\tmanifest\t/p/app/CustomManifest.xml
src-dir\t:app\ttest\tjava\t/p/app/custom-tests
detekt-config\t:app\textension\t/p/config/detekt.yml
detekt-include\t:app\textension\t**/*.kt
detekt-exclude\t:app\textension\t**/generated/**
detekt-flag\t:app\textension\tbuildUponDefaultConfig\ttrue
detekt-flag\t:app\textension\tallRules\tfalse
detekt-baseline\t:app\textension\t/p/app/detekt-baseline.xml
project-dep\t:app\t:shared:core
";
        let (m, _) = read_raw(raw, Path::new("/p"));
        let app = &m.modules[0];
        assert_eq!(app.lint.warnings_as_errors, Some(true));
        assert_eq!(app.lint.check_dependencies, Some(true));
        assert_eq!(app.lint.disable, vec!["HardcodedText", "IconLocation"]);
        assert_eq!(app.lint.fatal, vec!["MissingPermission"]);
        assert_eq!(app.lint.lint_config, vec!["app/lint.xml"]);
        assert_eq!(app.lint.baseline.as_deref(), Some("app/lint-baseline.xml"));
        assert_eq!(app.vector_support_lib, Some(true));
        assert_eq!(app.source_dirs.len(), 3);
        assert_eq!(app.source_dirs[0], super::super::SourceDir { set: "main".into(), kind: "res".into(), path: "app/custom-res".into() });
        assert_eq!(app.source_dirs[1], super::super::SourceDir { set: "main".into(), kind: "manifest".into(), path: "app/CustomManifest.xml".into() });
        assert_eq!(app.source_dirs[2], super::super::SourceDir { set: "test".into(), kind: "java".into(), path: "app/custom-tests".into() });
        assert_eq!(app.detekt.len(), 1);
        assert_eq!(app.detekt[0].config, vec!["config/detekt.yml"]);
        assert_eq!(app.detekt[0].includes, vec!["**/*.kt"]);
        assert_eq!(app.detekt[0].excludes, vec!["**/generated/**"]);
        assert_eq!(app.detekt[0].build_upon_default_config, Some(true));
        assert_eq!(app.detekt[0].all_rules, Some(false));
        assert_eq!(app.detekt[0].baseline.as_deref(), Some("app/detekt-baseline.xml"));
        assert_eq!(app.project_deps, vec![":shared:core"]);
    }
}
