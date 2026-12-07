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
//! key           <32 hex digits>               the build files' hash when the model was made
//! jdk           <path>                        the JDK's java.base (a .jmod, or rt.jar)
//! artifact      <group:name:version>  <path>  one library file; numbered 0, 1, 2… in order
//! lib-manifest  <group:name:version>  <path>  one library AAR manifest; numbered 0, 1, 2…
//! module        <project path>  <directory>   `:app`  `app`; relative to the root, `.` for it
//! kind          <app|lib|feature|test>        of the module above: Android module kind
//! sdk           <minSdk>  <targetSdk>         of the module above: defaultConfig SDK levels
//! boot          <path>                        of the module above: android.jar of its compile SDK
//! project-deps  <project paths>               of the module above: space-separated project deps
//! classpath     <configuration>  <artifacts>  of the module above: numbers and ranges (`0-4 7`),
//!                                             in the order Gradle gave them
//! manifest-set  <configuration>  <manifests>  of the module above: indices into lib-manifest
//! placeholder   <scope>  <name>  <value>      of the module above: a `manifestPlaceholders` entry
//! res-value     <scope>  <type>  <name>  <value>   of the module above: a `resValue(type, name, value)`
//! build-config-field  <scope>  <type>  <name>  <value>   of the module above: a `buildConfigField`
//! failed        <project path and what> <why> something Gradle could not resolve
//! ```
//!
//! The `<scope>` of `placeholder`, `res-value` and `build-config-field` is where the build sets
//! it: `defaultConfig`, `buildType:<name>` or `flavor:<name>`. They are not merged into one
//! variant's values here (which wins depends on the variant the check looks at); records of one
//! kind keep the order Gradle gave them within a scope, the scopes in the order above.
//!
//! `artifact` and `lib-manifest` lines come before the `classpath` and `manifest-set` lines that
//! name them. A reader skips a record kind it does not know, so more can be said about a module
//! later (`resValue`, lint options, compiler plugins) without a new format version; the version
//! changes only when what an existing record means does.

pub mod gradle;
pub mod key;

use crate::config::Config;
use std::cmp::Ordering;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
    /// External library AAR manifests (`AndroidManifest.xml`), numbered 0, 1, 2… in order.
    pub lib_manifests: Vec<Artifact>,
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

/// A `manifestPlaceholders` entry of a module's build: `${name}` in a manifest stands for `value`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Placeholder {
    /// `defaultConfig`, `buildType:<name>` or `flavor:<name>`.
    pub scope: String,
    pub name: String,
    pub value: String,
}

/// A generated field of a module's build: `resValue(type, name, value)` or
/// `buildConfigField(type, name, value)`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GeneratedField {
    /// `defaultConfig`, `buildType:<name>` or `flavor:<name>`.
    pub scope: String,
    /// A resource type (`string`, `integer`, …) for `resValue`, a Java type for `buildConfigField`.
    pub kind: String,
    pub name: String,
    /// As the build wrote it: for a `buildConfigField`, Java source (`\"x\"`, `true`).
    pub value: String,
}

#[derive(Debug, Default, PartialEq)]
pub struct Module {
    /// The Gradle project path: `:`, `:app`, `:core:ui`.
    pub path: String,
    /// Its directory, relative to the root (`.` for the root itself; absolute if outside it).
    pub dir: String,
    /// Android module kind (`"app"`, `"lib"`, `"feature"`, `"test"`), if known.
    pub kind: Option<String>,
    /// `defaultConfig.minSdk`, if known.
    pub min_sdk: Option<u32>,
    /// `defaultConfig.targetSdk`, if known.
    pub target_sdk: Option<u32>,
    /// AGP's boot classpath (`android.jar`), for an Android module.
    pub boot: Vec<PathBuf>,
    /// Transitive local project module paths this module depends on (`:core:ui`, …).
    pub project_deps: Vec<String>,
    /// Its compile classpaths: the configuration's name and indices into `Model::artifacts`.
    pub classpaths: Vec<(String, Vec<usize>)>,
    /// Its external library manifests: the configuration's name and indices into `Model::lib_manifests`.
    pub manifests: Vec<(String, Vec<usize>)>,
    /// Its `manifestPlaceholders`, from `defaultConfig`, the build types and the product flavors.
    pub placeholders: Vec<Placeholder>,
    /// Its `resValue`s, in the same scopes.
    pub res_values: Vec<GeneratedField>,
    /// Its `buildConfigField`s, in the same scopes.
    pub build_config_fields: Vec<GeneratedField>,
}

impl Module {
    /// The `manifestPlaceholders` entries named `name`, in every scope that sets it.
    pub fn placeholders_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Placeholder> + 'a {
        self.placeholders.iter().filter(move |p| p.name == name)
    }

    /// The value `defaultConfig` gives the manifest placeholder `name`: what applies to a variant
    /// without a build type or flavor that sets it too.
    pub fn placeholder(&self, name: &str) -> Option<&str> {
        self.placeholders.iter().find(|p| p.name == name && p.scope == "defaultConfig").map(|p| p.value.as_str())
    }

    /// The `resValue`s that define a resource named `name`, in every scope that sets it.
    pub fn res_values_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a GeneratedField> + 'a {
        self.res_values.iter().filter(move |g| g.name == name)
    }

    /// The `buildConfigField`s named `name`, in every scope that sets it.
    pub fn build_config_fields_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a GeneratedField> + 'a {
        self.build_config_fields.iter().filter(move |g| g.name == name)
    }
}

fn norm_dir(d: &str) -> &str {
    let trimmed = d.trim_matches('/');
    if trimmed.is_empty() { "." } else { trimmed }
}

impl Model {
    /// Look up a module by its directory relative to the project root (`"."` or `""` for root).
    pub fn find_module(&self, module_dir: &str) -> Option<&Module> {
        let norm = norm_dir(module_dir);
        self.modules.iter().find(|m| norm_dir(&m.dir) == norm)
    }

    /// Find the module owning a project-relative file path (longest matching module directory).
    pub fn module_for_file(&self, rel_path: &str) -> Option<&Module> {
        let rel = rel_path.trim_start_matches('/');
        let mut best: Option<(&Module, usize)> = None;
        for m in &self.modules {
            let d = norm_dir(&m.dir);
            let matched = if d == "." {
                Some(0)
            } else if rel == d || rel.strip_prefix(d).is_some_and(|rest| rest.starts_with('/')) {
                Some(d.len())
            } else {
                None
            };
            if let Some(len) = matched {
                if best.is_none_or(|(_, best_len)| len > best_len) {
                    best = Some((m, len));
                }
            }
        }
        best.map(|(m, _)| m)
    }

    /// Whether the module at `module_dir` transitively depends on `group_artifact`
    /// (`"group:artifact"`, e.g. `"androidx.appcompat:appcompat"`), according to its resolved
    /// compile classpaths. Returns `None` when the module is unknown or has no resolved
    /// classpaths in the model.
    pub fn depends_on(&self, module_dir: &str, group_artifact: &str) -> Option<bool> {
        let m = self.find_module(module_dir)?;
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

    /// External library AAR manifests resolved for `module_dir`.
    /// Returns `None` if the module is unknown, has no manifest sets recorded (e.g., an older
    /// model), had a manifest/runtime resolution failure, or any listed manifest file is missing
    /// on disk.
    pub fn module_manifests(&self, module_dir: &str) -> Option<Vec<&Path>> {
        let m = self.find_module(module_dir)?;
        if m.manifests.is_empty() {
            return None;
        }
        let mod_prefix = format!("{} ", m.path);
        for (what, _) in &self.failed {
            if what == "Gradle" {
                return None;
            }
            if let Some(rest) = what.strip_prefix(&mod_prefix) {
                let cfg_name = rest.split(':').next().unwrap_or(rest).trim();
                if m.manifests.iter().any(|(c, _)| c == cfg_name) || cfg_name.ends_with("RuntimeClasspath") {
                    return None;
                }
            }
        }
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for (cfg, ids) in &m.manifests {
            if cfg.to_ascii_lowercase().contains("test") {
                continue;
            }
            for &idx in ids {
                let art = self.lib_manifests.get(idx)?;
                if !art.path.is_file() {
                    return None;
                }
                if seen.insert(art.path.as_path()) {
                    out.push(art.path.as_path());
                }
            }
        }
        Some(out)
    }

    /// Transitive local project modules that `module` depends on (not including `module` itself).
    pub fn transitive_project_deps(&self, module: &Module) -> Vec<&Module> {
        let mut visited: HashSet<&str> = HashSet::new();
        visited.insert(module.path.as_str());
        let mut stack: Vec<&str> = module.project_deps.iter().map(String::as_str).collect();
        let mut out = Vec::new();
        while let Some(dep_path) = stack.pop() {
            if !visited.insert(dep_path) {
                continue;
            }
            if let Some(dep) = self.modules.iter().find(|m| m.path == dep_path) {
                out.push(dep);
                stack.extend(dep.project_deps.iter().map(String::as_str));
            }
        }
        out
    }

    /// The main project module(s) that lint analyses `module_dir` as part of:
    /// - an `"app"` module is its own main project;
    /// - any other module is checked under the `"app"` module(s) that transitively depend on it
    ///   (or itself if no `"app"` module depends on it).
    pub fn main_modules_for(&self, module_dir: &str) -> Option<Vec<&Module>> {
        let m = self.find_module(module_dir)?;
        if m.kind.as_deref() == Some("app") {
            return Some(vec![m]);
        }
        let mut apps = Vec::new();
        for other in &self.modules {
            if other.path == m.path {
                continue;
            }
            if other.kind.as_deref() == Some("app") && self.transitive_project_deps(other).iter().any(|d| d.path == m.path) {
                apps.push(other);
            }
        }
        if apps.is_empty() {
            // If kind is unknown and another module depends on it, include both so callers that
            // union held permissions never over-report.
            if m.kind.is_none() {
                for other in &self.modules {
                    if other.path != m.path && self.transitive_project_deps(other).iter().any(|d| d.path == m.path) {
                        apps.push(other);
                    }
                }
            }
            apps.push(m);
        }
        Some(apps)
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
                "lib-manifest" => m.lib_manifests.push(Artifact { coordinates: field(1)?.to_string(), path: PathBuf::from(field(2)?) }),
                "module" => m.modules.push(Module { path: field(1)?.to_string(), dir: field(2)?.to_string(), ..Module::default() }),
                "kind" => {
                    let k = field(1)?.to_string();
                    m.modules.last_mut().ok_or_else(bad)?.kind = Some(k);
                }
                "sdk" => {
                    let min = f.get(1).copied().unwrap_or("");
                    let target = f.get(2).copied().unwrap_or("");
                    let min_sdk = if min.is_empty() { None } else { Some(min.parse().map_err(|_| bad())?) };
                    let target_sdk = if target.is_empty() { None } else { Some(target.parse().map_err(|_| bad())?) };
                    let md = m.modules.last_mut().ok_or_else(bad)?;
                    md.min_sdk = min_sdk;
                    md.target_sdk = target_sdk;
                }
                "boot" => {
                    let p = PathBuf::from(field(1)?);
                    m.modules.last_mut().ok_or_else(bad)?.boot.push(p);
                }
                "project-deps" => {
                    let deps: Vec<String> = f.get(1).copied().unwrap_or("").split(' ').filter(|s| !s.is_empty()).map(str::to_string).collect();
                    m.modules.last_mut().ok_or_else(bad)?.project_deps = deps;
                }
                "classpath" => {
                    let ids = parse_ids(f.get(2).copied().unwrap_or(""), m.artifacts.len()).ok_or_else(bad)?;
                    let name = field(1)?.to_string();
                    m.modules.last_mut().ok_or_else(bad)?.classpaths.push((name, ids));
                }
                "manifest-set" => {
                    let ids = parse_ids(f.get(2).copied().unwrap_or(""), m.lib_manifests.len()).ok_or_else(bad)?;
                    let name = field(1)?.to_string();
                    m.modules.last_mut().ok_or_else(bad)?.manifests.push((name, ids));
                }
                "placeholder" => {
                    let p = Placeholder { scope: field(1)?.to_string(), name: field(2)?.to_string(), value: f.get(3).copied().unwrap_or("").to_string() };
                    m.modules.last_mut().ok_or_else(bad)?.placeholders.push(p);
                }
                "res-value" | "build-config-field" => {
                    let g = GeneratedField {
                        scope: field(1)?.to_string(),
                        kind: field(2)?.to_string(),
                        name: field(3)?.to_string(),
                        value: f.get(4).copied().unwrap_or("").to_string(),
                    };
                    let md = m.modules.last_mut().ok_or_else(bad)?;
                    if f[0] == "res-value" {
                        md.res_values.push(g);
                    } else {
                        md.build_config_fields.push(g);
                    }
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
        for a in &self.lib_manifests {
            out.push_str(&format!("lib-manifest\t{}\t{}\n", a.coordinates, a.path.display()));
        }
        for m in &self.modules {
            out.push_str(&format!("module\t{}\t{}\n", m.path, m.dir));
            if let Some(k) = &m.kind {
                out.push_str(&format!("kind\t{k}\n"));
            }
            if m.min_sdk.is_some() || m.target_sdk.is_some() {
                let min = m.min_sdk.map(|n| n.to_string()).unwrap_or_default();
                let target = m.target_sdk.map(|n| n.to_string()).unwrap_or_default();
                out.push_str(&format!("sdk\t{min}\t{target}\n"));
            }
            for b in &m.boot {
                out.push_str(&format!("boot\t{}\n", b.display()));
            }
            if !m.project_deps.is_empty() {
                out.push_str(&format!("project-deps\t{}\n", m.project_deps.join(" ")));
            }
            for (name, ids) in &m.classpaths {
                out.push_str(&format!("classpath\t{name}\t{}\n", write_ids(ids)));
            }
            for (name, ids) in &m.manifests {
                out.push_str(&format!("manifest-set\t{name}\t{}\n", write_ids(ids)));
            }
            for p in &m.placeholders {
                out.push_str(&format!("placeholder\t{}\t{}\t{}\n", p.scope, p.name, p.value));
            }
            for g in &m.res_values {
                out.push_str(&format!("res-value\t{}\t{}\t{}\t{}\n", g.scope, g.kind, g.name, g.value));
            }
            for g in &m.build_config_fields {
                out.push_str(&format!("build-config-field\t{}\t{}\t{}\t{}\n", g.scope, g.kind, g.name, g.value));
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
/// to read.
pub fn read_ahead(cfg: &Config) -> Option<std::thread::JoinHandle<Read>> {
    if !cfg.root.join(MODEL_FILE).is_file() {
        return None;
    }
    let root = cfg.root.clone();
    std::thread::Builder::new().spawn(move || read(&root)).ok()
}

/// `apply`, with what `read_ahead` read, if anything.
pub fn apply_read(cfg: &mut Config, ahead: Option<std::thread::JoinHandle<Read>>) {
    if cfg.classpath_given || !cfg.classpath.is_empty() {
        // Still attach a fresh model if one is present, without touching classpath or warnings.
        if cfg.model.is_none() {
            if let Some(m) = match ahead.map(|h| h.join()) {
                Some(Ok((_, model, _))) => model,
                _ if cfg.root.join(MODEL_FILE).is_file() => read(&cfg.root).1,
                _ => None,
            } {
                cfg.model = Some(m);
            }
        }
        return;
    }
    let (classpath, model, warnings) = match ahead.map(|h| h.join()) {
        Some(Ok(r)) => r,
        _ => read(&cfg.root),
    };
    cfg.warnings.extend(warnings);
    if let Some(classpath) = classpath {
        cfg.classpath = classpath;
    }
    if let Some(model) = model {
        cfg.model = Some(model);
    }
}

/// Attach a fresh model silently when no semantic type rules are active (so checks that read
/// `Model::depends_on` or manifests can use it without warning when no model exists).
pub fn apply_model_only(cfg: &mut Config, ahead: Option<std::thread::JoinHandle<Read>>) {
    if cfg.model.is_some() {
        return;
    }
    let model = match ahead.map(|h| h.join()) {
        Some(Ok((_, model, _))) => model,
        _ if cfg.root.join(MODEL_FILE).is_file() => read(&cfg.root).1,
        _ => None,
    };
    if let Some(model) = model {
        cfg.model = Some(model);
    }
}

/// Why the project has no usable model (`--require-model`): what `read` warns of when it reads
/// none.
pub fn problem(root: &Path) -> String {
    let (_, model, warnings) = read(root);
    match (model, warnings.into_iter().next()) {
        (None, Some(w)) => w,
        _ => format!("no {MODEL_FILE}: run `dittomark model` (on the Gradle build) to make it"),
    }
}

/// The model's classpath, the parsed model if fresh, and the warnings about it.
pub type Read = (Option<Vec<PathBuf>>, Option<Arc<Model>>, Vec<String>);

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
            return (None, None, warnings);
        }
        Err(e) => {
            warnings.push(format!("{MODEL_FILE}: {e}: {unknown}"));
            return (None, None, warnings);
        }
    };
    let model = match Model::parse(&text) {
        Ok(m) => m,
        Err(e) => {
            warnings.push(format!("{MODEL_FILE}: {e}: {unknown}"));
            return (None, None, warnings);
        }
    };
    if model.key != key::staleness_key(root) {
        warnings.push(format!("{MODEL_FILE} is out of date (the build files changed since it was made): {unknown}"));
        return (None, None, warnings);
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
    (Some(classpath), Some(Arc::new(model)), warnings)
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
            lib_manifests: vec![
                art("androidx.core:core:1.13.0", "/c/core/AndroidManifest.xml"),
            ],
            modules: vec![
                Module {
                    path: ":app".into(),
                    dir: "app".into(),
                    kind: Some("app".into()),
                    min_sdk: Some(24),
                    target_sdk: Some(35),
                    boot: vec!["/sdk/platforms/android-34/android.jar".into()],
                    project_deps: vec![":lib".into()],
                    classpaths: vec![("debugCompileClasspath".into(), vec![0, 1, 2, 3]), ("releaseCompileClasspath".into(), vec![2, 0])],
                    manifests: vec![("debugRuntimeClasspath".into(), vec![0])],
                    placeholders: vec![
                        Placeholder { scope: "defaultConfig".into(), name: "appAuthority".into(), value: "com.example.app".into() },
                        Placeholder { scope: "flavor:paid".into(), name: "appAuthority".into(), value: "com.example.paid".into() },
                        Placeholder { scope: "buildType:debug".into(), name: "empty".into(), value: String::new() },
                    ],
                    res_values: vec![GeneratedField { scope: "defaultConfig".into(), kind: "string".into(), name: "api_host".into(), value: "example.com".into() }],
                    build_config_fields: vec![
                        GeneratedField { scope: "defaultConfig".into(), kind: "String".into(), name: "HOST".into(), value: "\"example.com\"".into() },
                        GeneratedField { scope: "buildType:release".into(), kind: "boolean".into(), name: "VERBOSE".into(), value: "false".into() },
                    ],
                    ..Module::default()
                },
                Module {
                    path: ":lib".into(),
                    dir: "lib".into(),
                    kind: Some("lib".into()),
                    min_sdk: Some(24),
                    target_sdk: None,
                    boot: vec!["/sdk/platforms/android-36/android.jar".into()],
                    project_deps: vec![],
                    classpaths: vec![("debugCompileClasspath".into(), vec![])],
                    manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                    ..Module::default()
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

    #[test]
    fn module_manifests_and_graph_queries() {
        let dir = std::env::temp_dir().join(format!("dittomark-manifests-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let m1 = dir.join("core-manifest.xml");
        let m2 = dir.join("missing-manifest.xml");
        std::fs::write(&m1, "<manifest/>").unwrap();

        let model = Model {
            key: "0123456789abcdef0123456789abcdef".into(),
            lib_manifests: vec![
                Artifact { coordinates: "androidx.core:core:1.13.0".into(), path: m1.clone() },
                Artifact { coordinates: "com.example:gone:1.0.0".into(), path: m2.clone() },
            ],
            modules: vec![
                Module {
                    path: ":app".into(),
                    dir: "app".into(),
                    kind: Some("app".into()),
                    min_sdk: Some(24),
                    target_sdk: Some(35),
                    project_deps: vec![":feature".into()],
                    manifests: vec![("debugRuntimeClasspath".into(), vec![0])],
                    ..Module::default()
                },
                Module {
                    path: ":feature".into(),
                    dir: "feature".into(),
                    kind: Some("lib".into()),
                    project_deps: vec![":core:ui".into()],
                    manifests: vec![("debugRuntimeClasspath".into(), vec![])],
                    ..Module::default()
                },
                Module {
                    path: ":core:ui".into(),
                    dir: "core/ui".into(),
                    kind: Some("lib".into()),
                    manifests: vec![("debugRuntimeClasspath".into(), vec![0, 1])],
                    ..Module::default()
                },
                Module {
                    path: ":legacy".into(),
                    dir: "legacy".into(),
                    ..Module::default()
                },
            ],
            ..Model::default()
        };
        let parsed = Model::parse(&model.write()).unwrap();
        assert_eq!(parsed, model);

        assert_eq!(parsed.module_for_file("core/ui/src/main/Foo.kt").map(|m| m.path.as_str()), Some(":core:ui"));
        assert_eq!(parsed.module_for_file("app/src/main/App.kt").map(|m| m.path.as_str()), Some(":app"));

        // Present manifest succeeds; empty manifest-set succeeds; missing file on disk returns None;
        // older module without any manifest-set returns None.
        assert_eq!(parsed.module_manifests("app"), Some(vec![m1.as_path()]));
        assert_eq!(parsed.module_manifests("feature"), Some(vec![]));
        assert_eq!(parsed.module_manifests("core/ui"), None);
        assert_eq!(parsed.module_manifests("legacy"), None);

        // Transitive project dependencies and main module mapping.
        let app = parsed.find_module("app").unwrap();
        let deps: Vec<&str> = parsed.transitive_project_deps(app).iter().map(|m| m.path.as_str()).collect();
        assert_eq!(deps, vec![":feature", ":core:ui"]);
        let mains: Vec<&str> = parsed.main_modules_for("core/ui").unwrap().iter().map(|m| m.path.as_str()).collect();
        assert_eq!(mains, vec![":app"]);

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
