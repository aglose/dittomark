//! The project model: what Gradle knows that the sources don't say, written once by
//! `dittomark model` ([`gradle`]) and read by every `check` without Gradle or a JVM.
//!
//! # The model file
//!
//! `ROOT/.dittomark/model` (the directory holds a `.gitignore` of `*`, so it is never committed;
//! CI caches it with the Gradle cache its paths point into). UTF-8 text, one record per line,
//! fields separated by single tabs; empty lines and lines starting with `#` are skipped.
//!
//! ```text
//! dittomark-model  1                          the first line: the format's version
//! key        <32 hex digits>                  the build files' hash when the model was made
//! jdk        <path>                           the JDK's java.base (a .jmod, or rt.jar)
//! artifact   <group:name:version>  <path>     one library file; numbered 0, 1, 2… in order
//! module     <project path>  <directory>      `:app`  `app`; relative to the root, `.` for it
//! boot       <path>                           of the module above: android.jar of its compile SDK
//! classpath  <configuration>  <artifacts>     of the module above: numbers and ranges (`0-4 7`),
//!                                             in the order Gradle gave them
//! failed     <project path and what>  <why>   something Gradle could not resolve
//! ```
//!
//! `artifact` lines come before the `classpath` lines that name them. A reader skips a record
//! kind it does not know, so more can be said about a module later (merged manifest, `resValue`,
//! lint options, compiler plugins) without a new format version; the version changes only when
//! what an existing record means does.

pub mod gradle;
pub mod key;

use crate::config::Config;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// The model file, relative to the project root.
pub const MODEL_FILE: &str = ".dittomark/model";

const HEADER: &str = "dittomark-model";
const VERSION: &str = "1";

#[derive(Debug, Default, PartialEq)]
pub struct Model {
    /// [`key::staleness_key`] of the project when Gradle ran.
    pub key: String,
    pub jdk: Option<PathBuf>,
    pub artifacts: Vec<Artifact>,
    pub modules: Vec<Module>,
    /// What Gradle could not resolve: where, and why.
    pub failed: Vec<(String, String)>,
}

#[derive(Debug, PartialEq)]
pub struct Artifact {
    /// `group:name:version`, or `file:name` for a file dependency.
    pub coordinates: String,
    pub path: PathBuf,
}

#[derive(Debug, Default, PartialEq)]
pub struct Module {
    /// The Gradle project path: `:`, `:app`, `:core:ui`.
    pub path: String,
    /// Its directory, relative to the root (`.` for the root itself; absolute if outside it).
    pub dir: String,
    /// AGP's boot classpath (`android.jar`), for an Android module.
    pub boot: Vec<PathBuf>,
    /// Its compile classpaths: the configuration's name and indices into `Model::artifacts`.
    pub classpaths: Vec<(String, Vec<usize>)>,
}

impl Model {

    /// Whether the module at `module_dir` transitively depends on `group_artifact`
    /// (`"group:artifact"`, e.g. `"androidx.appcompat:appcompat"`), according to its resolved
    /// compile classpaths. Returns `None` when the module is unknown or has no resolved
    /// classpaths in the model.
    pub fn depends_on(&self, module_dir: &str, group_artifact: &str) -> Option<bool> {
        let norm = module_dir.trim_matches('/');
        let norm = if norm.is_empty() { "." } else { norm };
        let m = self.modules.iter().find(|m| {
            let d = m.dir.trim_matches('/');
            let d = if d.is_empty() { "." } else { d };
            d == norm
        })?;
        if m.classpaths.is_empty() {
            return None;
        }
        let prefix = format!("{group_artifact}:");
        for (_, indices) in &m.classpaths {
            for &idx in indices {
                if let Some(art) = self.artifacts.get(idx) {
                    if art.coordinates.starts_with(&prefix) {
                        return Some(true);
                    }
                }
            }
        }
        Some(false)
    }

    pub fn parse(text: &str) -> Result<Model, String> {
        let mut lines = text.lines().enumerate().filter(|(_, l)| !l.is_empty() && !l.starts_with('#'));
        let first = lines.next().map(|(_, l)| l.split('\t').collect::<Vec<_>>()).unwrap_or_default();
        if first.first() != Some(&HEADER) {
            return Err("not a dittomark model".into());
        }
        if first.get(1) != Some(&VERSION) {
            return Err(format!("format version {} (this dittomark reads {VERSION})", first.get(1).unwrap_or(&"?")));
        }
        let mut m = Model::default();
        for (n, line) in lines {
            let f: Vec<&str> = line.split('\t').collect();
            let bad = || format!("line {}: malformed `{}`", n + 1, f[0]);
            let field = |i: usize| f.get(i).copied().ok_or_else(bad);
            match f[0] {
                "key" => m.key = field(1)?.to_string(),
                "jdk" => m.jdk = Some(PathBuf::from(field(1)?)),
                "artifact" => m.artifacts.push(Artifact { coordinates: field(1)?.to_string(), path: PathBuf::from(field(2)?) }),
                "module" => m.modules.push(Module { path: field(1)?.to_string(), dir: field(2)?.to_string(), ..Module::default() }),
                "boot" => {
                    let p = PathBuf::from(field(1)?);
                    m.modules.last_mut().ok_or_else(bad)?.boot.push(p);
                }
                "classpath" => {
                    let ids = parse_ids(f.get(2).copied().unwrap_or(""), m.artifacts.len()).ok_or_else(bad)?;
                    let name = field(1)?.to_string();
                    m.modules.last_mut().ok_or_else(bad)?.classpaths.push((name, ids));
                }
                "failed" => m.failed.push((field(1)?.to_string(), f.get(2).copied().unwrap_or("").to_string())),
                _ => {}
            }
        }
        if m.key.is_empty() {
            return Err("no `key` record".into());
        }
        Ok(m)
    }

    pub fn write(&self) -> String {
        let mut out = format!(
            "{HEADER}\t{VERSION}\n# Written by `dittomark model`; do not edit. The format is described in dittomark's src/model/mod.rs.\n"
        );
        out.push_str(&format!("key\t{}\n", self.key));
        if let Some(j) = &self.jdk {
            out.push_str(&format!("jdk\t{}\n", j.display()));
        }
        for a in &self.artifacts {
            out.push_str(&format!("artifact\t{}\t{}\n", a.coordinates, a.path.display()));
        }
        for m in &self.modules {
            out.push_str(&format!("module\t{}\t{}\n", m.path, m.dir));
            for b in &m.boot {
                out.push_str(&format!("boot\t{}\n", b.display()));
            }
            for (name, ids) in &m.classpaths {
                out.push_str(&format!("classpath\t{name}\t{}\n", write_ids(ids)));
            }
        }
        for (what, why) in &self.failed {
            out.push_str(&format!("failed\t{what}\t{why}\n"));
        }
        out
    }

    /// Every module's classpaths as one, each file once, in an order that does not depend on how
    /// Gradle was run. The resolver takes the first file that has a class, so: the platform first,
    /// as on a boot classpath (android.jar, the newest compile SDK first, then the JDK), then the
    /// libraries by name, a library's newest version first, as Gradle itself would pick it.
    pub fn union_classpath(&self) -> Vec<PathBuf> {
        let mut seen: HashSet<&Path> = HashSet::new();
        let mut out = Vec::new();
        let mut boot: Vec<&PathBuf> = self.modules.iter().flat_map(|m| &m.boot).collect();
        boot.sort_by(|a, b| platform_of(b).cmp(&platform_of(a)).then_with(|| a.cmp(b)));
        let mut libs: Vec<&Artifact> = self.artifacts.iter().collect();
        libs.sort_by(|a, b| {
            let (an, av) = split_version(&a.coordinates);
            let (bn, bv) = split_version(&b.coordinates);
            an.cmp(bn).then_with(|| compare_versions(bv, av)).then_with(|| a.path.cmp(&b.path))
        });
        for p in boot.into_iter().chain(self.jdk.as_ref()).chain(libs.into_iter().map(|a| &a.path)) {
            if seen.insert(p) {
                out.push(p.clone());
            }
        }
        out
    }
}

/// The platform level in an SDK path (`…/platforms/android-36.1/android.jar` → `(36, 1)`).
fn platform_of(p: &Path) -> (u32, u32) {
    let Some(name) = p.parent().and_then(|d| d.file_name()).and_then(|n| n.to_str()) else { return (0, 0) };
    let Some(level) = name.strip_prefix("android-") else { return (0, 0) };
    let mut parts = level.split(|c: char| !c.is_ascii_digit()).map(|s| s.parse().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}

fn split_version(coordinates: &str) -> (&str, &str) {
    match coordinates.rsplit_once(':') {
        Some((name, version)) if !coordinates.starts_with("file:") => (name, version),
        _ => (coordinates, ""),
    }
}

/// Maven-like order: numbers as numbers, and a qualifier (`-alpha01`, `-rc1`) before the release.
fn compare_versions(a: &str, b: &str) -> Ordering {
    let split = |v: &str| -> Vec<String> { v.split(['.', '-', '+', '_']).map(str::to_string).collect() };
    let (a, b) = (split(a), split(b));
    for i in 0..a.len().max(b.len()) {
        let number = |s: Option<&String>| s.map(|s| s.parse::<u64>().ok());
        let ord = match (number(a.get(i)), number(b.get(i))) {
            (Some(Some(x)), Some(Some(y))) => x.cmp(&y),
            (Some(Some(_)), Some(None)) => Ordering::Greater,
            (Some(None), Some(Some(_))) => Ordering::Less,
            (Some(None), Some(None)) => a[i].cmp(&b[i]),
            // One ran out: `1.0.1` is after `1.0`, `1.0-rc1` before it.
            (Some(Some(_)), None) => Ordering::Greater,
            (Some(None), None) => Ordering::Less,
            (None, Some(Some(_))) => Ordering::Less,
            (None, Some(None)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };
        if ord != Ordering::Equal {
            return ord;
        }
    }
    Ordering::Equal
}

fn parse_ids(s: &str, count: usize) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    for part in s.split(' ').filter(|p| !p.is_empty()) {
        let (from, to) = match part.split_once('-') {
            Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
            None => {
                let n: usize = part.parse().ok()?;
                (n, n)
            }
        };
        if from > to || to >= count {
            return None;
        }
        out.extend(from..=to);
    }
    Some(out)
}

fn write_ids(ids: &[usize]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < ids.len() {
        let mut j = i;
        while j + 1 < ids.len() && ids[j + 1] == ids[j] + 1 {
            j += 1;
        }
        parts.push(if j == i { ids[i].to_string() } else { format!("{}-{}", ids[i], ids[j]) });
        i = j + 1;
    }
    parts.join(" ")
}

/// Gives the type rules their libraries from the project's model, when the configuration and the
/// command line name no classpath. A model that is absent, unreadable or older than the build
/// files adds nothing and one warning: the run goes on with library types unknown.
pub fn apply(cfg: &mut Config) {
    apply_read(cfg, None);
}

/// What `apply` reads (the model, checked against the build files, whose walk takes a while in a
/// large build), read on another thread while the run is set up. `None` when there is no model
/// to read or a classpath is given.
pub fn read_ahead(cfg: &Config) -> Option<std::thread::JoinHandle<Read>> {
    if cfg.classpath_given || !cfg.classpath.is_empty() || !cfg.root.join(MODEL_FILE).is_file() {
        return None;
    }
    let root = cfg.root.clone();
    std::thread::Builder::new().spawn(move || read(&root)).ok()
}

/// `apply`, with what `read_ahead` read, if anything.
pub fn apply_read(cfg: &mut Config, ahead: Option<std::thread::JoinHandle<Read>>) {
    if cfg.classpath_given || !cfg.classpath.is_empty() {
        return;
    }
    let (classpath, warnings) = match ahead.map(|h| h.join()) {
        Some(Ok(r)) => r,
        _ => read(&cfg.root),
    };
    cfg.warnings.extend(warnings);
    if let Some(classpath) = classpath {
        cfg.classpath = classpath;
    }
}

/// The model's classpath, if it gives one, and the warnings about it.
pub type Read = (Option<Vec<PathBuf>>, Vec<String>);

fn read(root: &Path) -> Read {
    let mut warnings = Vec::new();
    let path = root.join(MODEL_FILE);
    let unknown = "library types are unknown; run `dittomark model`";
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Without a Gradle build there is nothing to make a model from.
            if is_gradle_build(root) {
                warnings.push(format!("no {MODEL_FILE}: {unknown} (or pass --classpath)"));
            }
            return (None, warnings);
        }
        Err(e) => {
            warnings.push(format!("{MODEL_FILE}: {e}: {unknown}"));
            return (None, warnings);
        }
    };
    let model = match Model::parse(&text) {
        Ok(m) => m,
        Err(e) => {
            warnings.push(format!("{MODEL_FILE}: {e}: {unknown}"));
            return (None, warnings);
        }
    };
    if model.key != key::staleness_key(root) {
        warnings.push(format!("{MODEL_FILE} is out of date (the build files changed since it was made): {unknown}"));
        return (None, warnings);
    }
    let mut classpath = model.union_classpath();
    let all = classpath.len();
    // Gradle cleans its caches: a library of the model may since have gone.
    classpath.retain(|p| p.is_file());
    let gone = all - classpath.len();
    let mut notes = Vec::new();
    if gone > 0 {
        notes.push(format!("{gone} of its {all} libraries are no longer on disk"));
    }
    if !model.failed.is_empty() {
        notes.push(format!("Gradle could not resolve {} things when it was made", model.failed.len()));
    }
    if !notes.is_empty() {
        warnings.push(format!("{MODEL_FILE} is incomplete ({}): some library types are unknown; run `dittomark model`", notes.join("; ")));
    }
    (Some(classpath), warnings)
}

fn is_gradle_build(root: &Path) -> bool {
    ["settings.gradle.kts", "settings.gradle", "build.gradle.kts", "build.gradle"].iter().any(|f| root.join(f).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Model {
        let art = |c: &str, p: &str| Artifact { coordinates: c.into(), path: p.into() };
        Model {
            key: "00112233445566778899aabbccddeeff".into(),
            jdk: Some("/jdk/jmods/java.base.jmod".into()),
            artifacts: vec![
                art("g:lib:1.2.0", "/c/lib-1.2.0.jar"),
                art("g:lib:1.10.0", "/c/lib-1.10.0.jar"),
                art("a:other:2.0", "/c/with space/other-2.0.jar"),
                art("file:local.jar", "/p/libs/local.jar"),
            ],
            modules: vec![
                Module {
                    path: ":app".into(),
                    dir: "app".into(),
                    boot: vec!["/sdk/platforms/android-34/android.jar".into()],
                    classpaths: vec![("debugCompileClasspath".into(), vec![0, 1, 2, 3]), ("releaseCompileClasspath".into(), vec![2, 0])],
                },
                Module {
                    path: ":lib".into(),
                    dir: "lib".into(),
                    boot: vec!["/sdk/platforms/android-36/android.jar".into()],
                    classpaths: vec![("debugCompileClasspath".into(), vec![])],
                },
            ],
            failed: vec![(":lib debugCompileClasspath".into(), "not found".into())],
        }
    }

    #[test]
    fn written_models_read_back() {
        let m = sample();
        let text = m.write();
        assert!(text.contains("classpath\tdebugCompileClasspath\t0-3\n"));
        assert!(text.contains("classpath\treleaseCompileClasspath\t2 0\n"));
        assert_eq!(Model::parse(&text).unwrap(), m);
    }

    #[test]
    fn unknown_records_are_skipped() {
        let text = "dittomark-model\t1\n# a comment\n\nkey\tabc\nmodule\t:app\tapp\nmanifest\t/m.xml\nclasspath\tdebugCompileClasspath\t\n";
        let m = Model::parse(text).unwrap();
        assert_eq!(m.modules[0].classpaths, vec![("debugCompileClasspath".to_string(), vec![])]);
    }

    #[test]
    fn bad_models_are_errors() {
        assert!(Model::parse("").is_err());
        assert!(Model::parse("something else\n").is_err());
        assert!(Model::parse("dittomark-model\t2\nkey\tabc\n").is_err());
        assert!(Model::parse("dittomark-model\t1\n").is_err());
        // A classpath naming an artifact that is not there, and one with no module.
        assert!(Model::parse("dittomark-model\t1\nkey\ta\nmodule\t:a\ta\nclasspath\tc\t0\n").is_err());
        assert!(Model::parse("dittomark-model\t1\nkey\ta\nboot\t/x\n").is_err());
    }

    #[test]
    fn union_is_platform_first_then_newest_version_first() {
        let cp: Vec<String> = sample().union_classpath().iter().map(|p| p.display().to_string()).collect();
        assert_eq!(
            cp,
            [
                "/sdk/platforms/android-36/android.jar",
                "/sdk/platforms/android-34/android.jar",
                "/jdk/jmods/java.base.jmod",
                "/c/with space/other-2.0.jar",
                "/p/libs/local.jar",
                "/c/lib-1.10.0.jar",
                "/c/lib-1.2.0.jar",
            ]
        );
    }

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(compare_versions("1.10.0", "1.9.9"), Ordering::Greater);
        assert_eq!(compare_versions("1.0.0-alpha01", "1.0.0"), Ordering::Less);
        assert_eq!(compare_versions("1.0.0-alpha02", "1.0.0-alpha01"), Ordering::Greater);
        assert_eq!(compare_versions("1.0.1", "1.0"), Ordering::Greater);
        assert_eq!(compare_versions("1.0", "1.0-rc1"), Ordering::Greater);
        assert_eq!(compare_versions("2.0", "2.0"), Ordering::Equal);
    }

    #[test]
    fn apply_uses_a_fresh_model_and_warns_once_otherwise() {
        let dir = std::env::temp_dir().join(format!("dittomark-apply-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".dittomark")).unwrap();
        let run = || {
            let mut cfg = Config::new(dir.clone());
            apply(&mut cfg);
            (cfg.classpath, cfg.warnings)
        };
        // No Gradle build: nothing to say.
        assert_eq!(run(), (vec![], vec![]));
        std::fs::write(dir.join("settings.gradle.kts"), "include(\":app\")\n").unwrap();
        let (cp, warnings) = run();
        assert!(cp.is_empty() && warnings.len() == 1 && warnings[0].starts_with("no .dittomark/model"), "{warnings:?}");

        let jar = dir.join("a.jar");
        std::fs::write(&jar, "jar").unwrap();
        let model = Model {
            key: key::staleness_key(&dir),
            artifacts: vec![Artifact { coordinates: "g:a:1".into(), path: jar.clone() }],
            ..Model::default()
        };
        std::fs::write(dir.join(MODEL_FILE), model.write()).unwrap();
        assert_eq!(run(), (vec![jar.clone()], vec![]));

        // A classpath named by the user wins.
        let mut cfg = Config::new(dir.clone());
        cfg.classpath_given = true;
        apply(&mut cfg);
        assert!(cfg.classpath.is_empty() && cfg.warnings.is_empty());

        std::fs::write(dir.join("settings.gradle.kts"), "include(\":app\", \":lib\")\n").unwrap();
        let (cp, warnings) = run();
        assert!(cp.is_empty() && warnings.len() == 1 && warnings[0].contains("out of date"), "{warnings:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn depends_on_checks_transitive_artifacts() {
        let text = "\
dittomark-model\t1
key\t0123456789abcdef0123456789abcdef
artifact\tandroidx.appcompat:appcompat:1.7.0\t/cache/appcompat-1.7.0.aar
artifact\torg.jetbrains.kotlin:kotlin-stdlib:2.0.0\t/cache/kotlin-stdlib.jar
module\t:app\tapp
classpath\tdebugCompileClasspath\t0-1
module\t:core\tcore
classpath\tdebugCompileClasspath\t1
";
        let m = Model::parse(text).unwrap();
        assert_eq!(m.depends_on("app", "androidx.appcompat:appcompat"), Some(true));
        assert_eq!(m.depends_on("core", "androidx.appcompat:appcompat"), Some(false));
        assert_eq!(m.depends_on("missing", "androidx.appcompat:appcompat"), None);
    }
}
