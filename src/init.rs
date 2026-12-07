//! `dittomark init`: a starter `dittomark.toml` for a repository that already runs detekt, lint or
//! ktlint, from what the repository already has.
//!
//! It looks for (and only reads; nothing else is written):
//!
//! - detekt's YAML configuration (`config/detekt/detekt.yml`, `detekt.yml`, any `*.yml` in
//!   `config/detekt/`, `tools/detekt/`, `detekt/`, …), and the detekt release the build uses (its
//!   version catalog, or the plugin's `version`), for `[detekt] config-version`;
//! - `lint.xml` files: one in a module's directory (or the root's) is read without being named,
//!   as lint reads it, so only one elsewhere (`tools/lint/lint.xml`) that no module script names
//!   with `lintConfig` is written as `[lint] config`;
//! - `.editorconfig`: ktlint's rules are turned on, as each file's `.editorconfig` says;
//! - `minSdk`, from the modules' build scripts (a number, or `libs.versions.x.get().toInt()`),
//!   their `AndroidManifest.xml`s, else a version catalog's `minSdk` entry; when modules
//!   disagree, the highest, which reports the fewest findings;
//! - detekt, lint and ktlint baselines, told apart by content, for which it prints the
//!   `dittomark baseline --import …` command that takes them over.
//!
//! Every key it writes is one `Config::load` reads, and the file is loaded once written.

use crate::config::Config;
use std::path::Path;

/// What `init` found in a repository. Paths are relative to the root, with `/`.
#[derive(Debug, Default, PartialEq)]
pub struct Found {
    /// A Gradle build (`settings.gradle(.kts)` or `build.gradle(.kts)` at the root).
    pub gradle: bool,
    /// detekt configuration files, the one to use first.
    pub detekt_configs: Vec<String>,
    /// The detekt release the build uses, and where that is said.
    pub detekt_version: Option<(String, String)>,
    /// `buildUponDefaultConfig` as a build script sets it, and which script.
    pub build_upon_default: Option<(bool, String)>,
    /// `lint.xml` files, and for each whether dittomark reads it without being told (why, if so).
    pub lint_xmls: Vec<(String, Option<String>)>,
    pub editorconfig: bool,
    /// Each `minSdk` stated, and where.
    pub min_sdks: Vec<(u32, String)>,
    /// Existing baselines: the tool (`detekt`, `lint`, `ktlint`) and the file.
    pub baselines: Vec<(&'static str, String)>,
}

/// Directories never looked into.
const SKIP: &[&str] = &["build", "node_modules", "Pods", "DerivedData", "out", "target"];

/// Directories detekt configurations are kept in, besides the root.
const DETEKT_DIRS: &[&str] = &["config/detekt", "tools/detekt", "detekt", "config", "gradle/detekt", "quality/detekt", "code-quality/detekt", "buildscripts/detekt", "build-logic/detekt"];

/// Look at the repository at `root`.
pub fn detect(root: &Path) -> Found {
    let mut files = Vec::new();
    walk(root, "", 0, &mut files);
    files.sort();
    let has = |rel: &str| files.iter().any(|f| f == rel);
    let mut found = Found { gradle: ["settings.gradle.kts", "settings.gradle", "build.gradle.kts", "build.gradle"].iter().any(|f| has(f)), editorconfig: has(".editorconfig"), ..Found::default() };

    // Build scripts: the modules' (which dittomark reads for lint's options) and build logic's.
    let logic_dirs: Vec<&str> = files
        .iter()
        .filter_map(|f| f.strip_suffix("/settings.gradle.kts").or_else(|| f.strip_suffix("/settings.gradle")))
        .chain(["buildSrc", "build-logic"])
        .collect();
    let in_logic = |f: &str| logic_dirs.iter().any(|d| f.starts_with(&format!("{d}/")));
    let scripts: Vec<(&String, String)> = files
        .iter()
        .filter(|f| f.ends_with(".gradle.kts") || f.ends_with(".gradle"))
        .filter_map(|f| Some((f, strip_line_comments(&std::fs::read_to_string(root.join(f)).ok()?))))
        .collect();
    let module_scripts = || scripts.iter().filter(|(f, _)| (f.ends_with("build.gradle.kts") || f.ends_with("build.gradle")) && !in_logic(f));
    let catalogs = crate::catalog::Catalog::read_all(root);

    // detekt.
    let mut detekt: Vec<String> = Vec::new();
    for name in ["config/detekt/detekt.yml", "config/detekt/detekt.yaml", "detekt.yml", "detekt.yaml", "config/detekt.yml", "detekt-config.yml", "tools/detekt/detekt.yml", "detekt/detekt.yml"] {
        if has(name) {
            detekt.push(name.to_string());
        }
    }
    for f in &files {
        let (dir, name) = f.rsplit_once('/').unwrap_or(("", f));
        let yaml = name.ends_with(".yml") || name.ends_with(".yaml");
        let detekt_dir = DETEKT_DIRS.contains(&dir) && (dir != "config" || name.contains("detekt"));
        if yaml && (detekt_dir || (dir.is_empty() && name.contains("detekt"))) && !detekt.contains(f) && !f.contains('"') {
            detekt.push(f.clone());
        }
    }
    found.detekt_configs = detekt;
    found.detekt_version = detekt_version(&catalogs, &scripts);
    found.build_upon_default = scripts.iter().find_map(|(f, text)| build_upon_default(text).map(|b| (b, f.to_string())));

    // lint.xml.
    let module_dirs: Vec<&str> = files.iter().filter_map(|f| f.strip_suffix("build.gradle.kts").or_else(|| f.strip_suffix("build.gradle"))).map(|d| d.trim_end_matches('/')).collect();
    for f in files.iter().filter(|f| *f == "lint.xml" || f.ends_with("/lint.xml")) {
        let dir = f.strip_suffix("lint.xml").unwrap_or("").trim_end_matches('/');
        let read = if found.gradle && (dir.is_empty() || module_dirs.contains(&dir)) && !in_logic(f) {
            Some(if dir.is_empty() { "at the root, is read for every module".to_string() } else { "in a module's directory, is read for that module".to_string() })
        } else if let Some((script, _)) = module_scripts().find(|(_, text)| text.contains("lintConfig") && names_file(text, f)) {
            Some(format!("named as lintConfig by {script}, is read from there"))
        } else {
            None
        };
        found.lint_xmls.push((f.clone(), read));
    }

    // minSdk.
    let mut sdks: Vec<(u32, String)> = Vec::new();
    for (f, text) in module_scripts() {
        for v in min_sdks_in_script(text, &catalogs) {
            sdks.push((v, f.to_string()));
        }
    }
    for f in files.iter().filter(|f| f.ends_with("AndroidManifest.xml")) {
        if let Some(v) = std::fs::read_to_string(root.join(f)).ok().and_then(|t| manifest_min_sdk(&t)) {
            sdks.push((v, f.clone()));
        }
    }
    if sdks.is_empty() {
        for c in &catalogs {
            if let Some(e) = c.versions.iter().find(|e| e.alias.replace(['-', '_', '.'], "").to_ascii_lowercase().ends_with("minsdk")) {
                if let Some(v) = e.version.named().and_then(|v| v.parse().ok()) {
                    sdks.push((v, format!("{} ({})", c.path, e.alias)));
                }
            }
        }
    }
    found.min_sdks = sdks;

    // Baselines.
    for f in files.iter().filter(|f| f.ends_with(".xml") && f.rsplit('/').next().is_some_and(|n| n.contains("baseline"))) {
        if let Some(tool) = baseline_kind(&root.join(f)) {
            found.baselines.push((tool, f.clone()));
        }
    }
    found
}

/// The repository's files, relative to `root`: not in hidden or build directories, and not below
/// a source set's own directory (`app/src/main/java/…`), where nothing `init` looks for is.
fn walk(dir: &Path, rel: &str, depth: usize, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        let Ok(ty) = e.file_type() else { continue };
        let child = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
        if ty.is_dir() {
            // `app/src/main` is listed (its manifest), what is in its directories is not.
            if name.starts_with('.') || SKIP.contains(&name.as_str()) || depth >= 8 || rel.contains("/src/") || rel.starts_with("src/") {
                continue;
            }
            walk(&e.path(), &child, depth + 1, out);
        } else if ty.is_file() {
            out.push(child);
        }
    }
}

/// A script with its `//` line comments blanked (not inside strings).
fn strip_line_comments(text: &str) -> String {
    text.lines()
        .map(|l| {
            let mut quote = false;
            let b = l.as_bytes();
            for i in 0..b.len() {
                match b[i] {
                    b'"' => quote = !quote,
                    b'/' if !quote && b.get(i + 1) == Some(&b'/') => return &l[..i],
                    _ => {}
                }
            }
            l
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Whether a script names the file `rel` (by its last two path components, or its whole path).
fn names_file(text: &str, rel: &str) -> bool {
    let tail: Vec<&str> = rel.rsplit('/').take(2).collect();
    let tail = if tail.len() == 2 { format!("{}/{}", tail[1], tail[0]) } else { rel.to_string() };
    text.contains(&tail)
}

/// The words after `key` in `text`, at each place `key` stands as a whole word: what follows
/// (` = 24`, `(24)`, ` 24`, `.set(24)`) with the punctuation skipped.
fn values_of<'t>(text: &'t str, key: &str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find(key) {
        let start = from + at;
        let end = start + key.len();
        from = end;
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
        if word(before) || word(after) {
            continue;
        }
        let rest = text[end..].trim_start_matches(|c: char| c == ' ' || c == '\t');
        let rest = rest.strip_prefix(".set").unwrap_or(rest);
        let rest = rest.trim_start_matches([' ', '\t', '=', '(']);
        let len = rest.find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '(' | ')' | '"'))).unwrap_or(rest.len());
        out.push(rest[..len].trim_end_matches(')').trim_matches('"'));
    }
    out
}

/// The `minSdk` levels a build script states: numbers, or a version catalog's entry.
fn min_sdks_in_script(text: &str, catalogs: &[crate::catalog::Catalog]) -> Vec<u32> {
    let mut out = Vec::new();
    for key in ["minSdk", "minSdkVersion"] {
        for v in values_of(text, key) {
            if let Ok(n) = v.parse() {
                out.push(n);
            } else if let Some(n) = catalog_number(v, catalogs) {
                out.push(n);
            }
        }
    }
    out
}

/// `libs.versions.min.sdk.get().toInt()`: the number the catalog `libs` gives `min-sdk`.
fn catalog_number(expr: &str, catalogs: &[crate::catalog::Catalog]) -> Option<u32> {
    let (name, rest) = expr.split_once(".versions.")?;
    let alias = rest.split(".get(").next()?;
    let c = catalogs.iter().find(|c| c.name == name)?;
    c.version(alias)?.version.named()?.parse().ok()
}

/// `<uses-sdk android:minSdkVersion="21">` in a manifest.
fn manifest_min_sdk(text: &str) -> Option<u32> {
    let at = text.find("<uses-sdk")?;
    let tag = &text[at..at + text[at..].find('>')?];
    let v = tag.split("android:minSdkVersion").nth(1)?;
    v.trim_start().strip_prefix('=')?.trim_start().trim_matches(|c| c == '"' || c == '\'').split(['"', '\'']).next()?.trim().parse().ok()
}

/// `buildUponDefaultConfig = true` (or `.set(false)`, or Groovy's `buildUponDefaultConfig true`).
fn build_upon_default(text: &str) -> Option<bool> {
    values_of(text, "buildUponDefaultConfig").into_iter().find_map(|v| match v {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    })
}

/// The detekt release the build uses: the version catalog's detekt plugin (or `detekt` version),
/// else a plugin applied with `version "…"` in a script.
fn detekt_version(catalogs: &[crate::catalog::Catalog], scripts: &[(&String, String)]) -> Option<(String, String)> {
    const IDS: [&str; 2] = ["io.gitlab.arturbosch.detekt", "dev.detekt"];
    for c in catalogs {
        let plugin = c.plugins.iter().find(|p| IDS.contains(&p.id.as_str())).and_then(|p| c.resolve(p.version.as_ref()?)?.named());
        let version = plugin.or_else(|| c.version("detekt").and_then(|e| e.version.named()));
        if let Some(v) = version {
            return Some((v.to_string(), c.path.clone()));
        }
    }
    for (f, text) in scripts {
        for id in IDS {
            for quote in ['"', '\''] {
                let applied = format!("{quote}{id}{quote}");
                let Some(at) = text.find(&applied) else { continue };
                let rest = text[at + applied.len()..].trim_start_matches(')').trim_start();
                if let Some(v) = rest.strip_prefix("version").map(|r| r.trim_start().trim_start_matches('(').trim_start()) {
                    if let Some(v) = v.strip_prefix(['"', '\'']).and_then(|v| v.split(['"', '\'']).next()) {
                        return Some((v.to_string(), f.to_string()));
                    }
                }
            }
        }
    }
    None
}

/// Whose baseline a file is, by its root element: detekt's `<SmellBaseline>`, lint's `<issues>`,
/// ktlint's `<baseline>`.
fn baseline_kind(path: &Path) -> Option<&'static str> {
    let mut head = vec![0u8; 1024];
    let n = std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut head)).ok()?;
    let head = String::from_utf8_lossy(&head[..n]);
    [("<SmellBaseline", "detekt"), ("<issues", "lint"), ("<baseline", "ktlint")].into_iter().find(|(tag, _)| head.contains(tag)).map(|(_, tool)| tool)
}

/// The `minSdk` to write: the one value stated, or the highest of several (lint checks each
/// module with its own; the highest reports the fewest findings), and whether they differ.
pub fn min_sdk(found: &Found) -> Option<(u32, bool)> {
    let max = found.min_sdks.iter().map(|(v, _)| *v).max()?;
    Some((max, found.min_sdks.iter().any(|(v, _)| *v != max)))
}

/// The `dittomark.toml` text for what was found, with a comment on each choice.
pub fn render(found: &Found) -> String {
    let mut s = String::new();
    s.push_str(
        "# dittomark.toml, written by `dittomark init` from what this repository already has. Every key
# is described in dittomark's README; the command-line options of `dittomark check --help` override
# them for one run.

# Which files are checked, relative to this directory. By default every Kotlin, XML and Gradle file
# (build/ and hidden directories are skipped). To narrow it, name directories rather than file
# types, so that lint still sees resources, manifests and build scripts:
# include = [\"*/src/**\"]
# exclude = [\"**/generated/**\"]

# dittomark's own baseline: the findings it holds are not reported again. `dittomark baseline`
# writes it (see below for taking over detekt's, lint's and ktlint's).
baseline = \"dittomark-baseline.txt\"
",
    );

    s.push_str("\n[detekt]\n");
    match found.detekt_configs.split_first() {
        Some((first, rest)) => {
            s.push_str(&format!("# Found {first}: detekt's rules read their settings from it, unchanged.\nconfig = \"{first}\"\n"));
            if !rest.is_empty() {
                s.push_str(&format!(
                    "# Also found: {}. If your build passes several files to one detekt run, list them in order\n# (later files win): config = [\"{first}\", \"{}\"]. If it runs detekt again over other files with\n# one of them, give that run a [[detekt.sets]] table (README: \"A separate detekt configuration\").\n",
                    rest.join(", "),
                    rest[0]
                ));
            }
        }
        None => s.push_str("# No detekt configuration found: detekt's rules run with detekt's defaults. To use one:\n# config = \"config/detekt/detekt.yml\"\n"),
    }
    match &found.build_upon_default {
        Some((b, f)) => s.push_str(&format!(
            "# {f} sets buildUponDefaultConfig = {b}:\n# {}.\nbuild-upon-default-config = {b}\n",
            if *b { "rules on by default stay on unless the configuration turns them off" } else { "only the rules the configuration turns on are on" }
        )),
        None => s.push_str("# detekt's buildUponDefaultConfig, if your build sets it (dittomark's default is true: rules on by\n# default stay on unless the configuration turns them off):\n# build-upon-default-config = false\n"),
    }
    let supported: Vec<&str> = crate::rules::detekt_versions::DetektVersion::ALL.iter().map(|v| v.name()).collect();
    match &found.detekt_version {
        Some((v, f)) if supported.contains(&v.as_str()) => {
            s.push_str(&format!("# The build uses detekt {v} ({f}):\n# that release's rule sets and default-active rules.\nconfig-version = \"{v}\"\n"));
        }
        Some((v, f)) => s.push_str(&format!(
            "# The build uses detekt {v} ({f}). dittomark follows detekt {}; it also reads configurations\n# written for {}. `check` warns about each rule the configuration places in a rule set it is not in.\n",
            crate::rules::detekt_versions::DetektVersion::default().name(),
            supported.join(", ")
        )),
        None => {}
    }

    s.push_str("\n[lint]\n");
    let mut wrote_config = false;
    for (f, read) in &found.lint_xmls {
        match read {
            Some(why) => s.push_str(&format!("# Found {f}, which, {why}: no key needed.\n")),
            None if !wrote_config => {
                s.push_str(&format!("# Found {f}: its severities and ignored paths apply to every module, as with\n# lintConfig.\nconfig = \"{f}\"\n"));
                wrote_config = true;
            }
            None => s.push_str(&format!("# Also found {f}; only one `config` is read for every module.\n")),
        }
    }
    if found.lint_xmls.is_empty() {
        s.push_str("# No lint.xml found. A lint.xml in a module's directory is read without a key; one elsewhere:\n# config = \"tools/lint/lint.xml\"\n");
    }
    match min_sdk(found) {
        Some((v, false)) => {
            let at: Vec<&str> = found.min_sdks.iter().map(|(_, f)| f.as_str()).collect();
            s.push_str(&format!("# minSdk {v}, from {}: the API level lint's checks compare with.\nmin-sdk = {v}\n", list(&at)));
        }
        Some((v, true)) => {
            s.push_str("# The modules state different minSdk levels:\n");
            for (n, f) in &found.min_sdks {
                s.push_str(&format!("#   {n}  {f}\n"));
            }
            s.push_str(&format!("# This is the highest, which reports the fewest findings; lint checks each module with its own.\nmin-sdk = {v}\n"));
        }
        None => s.push_str("# No minSdk found in the build scripts or manifests. lint's checks that depend on it need it:\n# min-sdk = 24\n"),
    }

    s.push_str("\n[ktlint]\n");
    if found.editorconfig {
        s.push_str("# Found .editorconfig: ktlint's rules run, each file as its .editorconfig says (ktlint_* properties,\n# ktlint_code_style). `dittomark fix` applies ktlint's fixers.\nenabled = true\n");
    } else {
        s.push_str("# No .editorconfig found: ktlint's rules are off. To run them, with ktlint's defaults:\n# enabled = true\n");
    }

    s.push_str(
        "
[types]
# The rules that need library types read .dittomark/model, which `dittomark model` asks Gradle for.
# Without it they run with library types unknown, which only means fewer findings. For a fast,
# syntax-only gate:
# enabled = false
# For a CI gate that wants them whole (exit 2 when the model is missing or out of date):
# require-model = true
",
    );
    s
}

fn list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] if rest.len() < 3 => format!("{} and {last}", rest.join(", ")),
        _ => format!("{}, … ({} files)", items[..2].join(", "), items.len()),
    }
}

/// `dittomark init [ROOT] [--force]`: write `ROOT/dittomark.toml`, load it, and say what was found
/// and what to run next. `shown_root` is ROOT as the user gave it (for the commands printed),
/// `None` for the current directory.
pub fn command(root: &Path, shown_root: Option<&str>, force: bool, quiet: bool) -> Result<i32, String> {
    if !root.is_dir() {
        return Err(format!("{}: not a directory", root.display()));
    }
    let root = crate::paths::canonical(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let target = root.join("dittomark.toml");
    if target.exists() && !force {
        return Err(format!("{} already exists; not overwritten (pass --force to replace it)", target.display()));
    }
    let found = detect(&root);
    std::fs::write(&target, render(&found)).map_err(|e| format!("{}: {e}", target.display()))?;
    // What was written must load, or it is no start at all.
    let cfg = Config::load(root.clone(), &target).map_err(|e| format!("wrote {}, but it does not load: {e}", target.display()))?;
    if quiet {
        return Ok(0);
    }
    let mut out = format!("dittomark: wrote {}\n", target.display());
    let mut said = |what: String| out.push_str(&format!("  {what}\n"));
    if let Some(c) = found.detekt_configs.first() {
        said(format!("detekt configuration: {c}"));
    }
    if let Some((v, _)) = &found.detekt_version {
        said(format!("detekt version: {v}"));
    }
    for (f, read) in &found.lint_xmls {
        said(format!("lint.xml: {f}{}", if read.is_some() { " (read without a key)" } else { "" }));
    }
    if let Some((v, differ)) = min_sdk(&found) {
        said(format!("minSdk: {v}{}", if differ { " (the highest of several; see the file)" } else { "" }));
    }
    if found.editorconfig {
        said(".editorconfig: ktlint's rules on".to_string());
    }
    for w in &cfg.warnings {
        out.push_str(&format!("dittomark: warning: {w}\n"));
    }
    let root_arg = shown_root.map(|r| format!(" {}", crate::model::gradle::quote(r))).unwrap_or_default();
    out.push_str("\nNext:\n");
    if !found.baselines.is_empty() {
        out.push_str("  # take over the existing baselines (");
        let kinds: Vec<String> = found.baselines.iter().map(|(tool, f)| format!("{tool}: {f}")).collect();
        out.push_str(&kinds.join(", "));
        out.push_str(")\n");
        let imports: String = found.baselines.iter().map(|(_, f)| format!(" --import {}", crate::model::gradle::quote(f))).collect();
        out.push_str(&format!("  dittomark baseline{root_arg}{imports}\n"));
    }
    if found.gradle {
        out.push_str("  # once, and again when the build changes: the libraries, for the rules that need types\n");
        out.push_str(&format!("  dittomark model{root_arg}\n"));
    }
    out.push_str("  # the whole project, then only what a branch changed\n");
    out.push_str(&format!("  dittomark check{root_arg}\n"));
    out.push_str(&format!("  dittomark check{root_arg} --changed-since origin/main\n"));
    print!("{out}");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_follow_their_keys_in_every_form() {
        assert_eq!(values_of("minSdk = 24\nminSdkVersion(21)\nminSdkVersion 19\nminSdk.set(26)", "minSdk"), ["24", "26"]);
        assert_eq!(values_of("minSdk = 24\nminSdkVersion(21)\nminSdkVersion 19\n", "minSdkVersion"), ["21", "19"]);
        assert_eq!(values_of("android.defaultConfig.minSdk = 23", "minSdk"), ["23"]);
        // The accessor's own `minSdk` gives nothing that reads as a number.
        assert_eq!(values_of("minSdk = libs.versions.minSdk.get().toInt()", "minSdk"), ["libs.versions.minSdk.get().toInt(", ".get().toInt("]);
        assert_eq!(values_of("minSdkPreview = \"S\"", "minSdk"), Vec::<&str>::new());
        assert_eq!(build_upon_default("detekt {\n    buildUponDefaultConfig = true\n}"), Some(true));
        assert_eq!(build_upon_default("detekt {\n    buildUponDefaultConfig.set(false)\n}"), Some(false));
        assert_eq!(build_upon_default("detekt {\n    buildUponDefaultConfig true\n}"), Some(true));
    }

    #[test]
    fn line_comments_are_not_read() {
        assert_eq!(strip_line_comments("minSdk = 21 // was 19\n// minSdk = 19\nurl = \"http://x\""), "minSdk = 21 \n\nurl = \"http://x\"");
    }

    #[test]
    fn a_manifest_states_min_sdk_in_uses_sdk() {
        assert_eq!(manifest_min_sdk("<manifest><uses-sdk android:minSdkVersion=\"21\" android:targetSdkVersion=\"34\"/></manifest>"), Some(21));
        assert_eq!(manifest_min_sdk("<manifest><uses-sdk android:targetSdkVersion=\"34\"/></manifest>"), None);
        assert_eq!(manifest_min_sdk("<manifest/>"), None);
    }
}
