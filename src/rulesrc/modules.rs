//! The modules a rule module depends on inside the checked project (v0.3.0, cross-module helpers).
//!
//! A rule module often keeps shared helpers in a sibling module (`implementation(project(":shared"))`).
//! greenlight lowers each rule module's Kotlin sources alone, so a name imported from that sibling
//! was refused `unknown-class` / `unknown-member`. This reads the module's build script for what
//! it depends on **inside the checked root**, and `discover` loads those sources beside the
//! module's own as helper code (no provider or rule of theirs is registered).
//!
//! What is followed, and only this (anything else is left alone, and a name from it stays refused):
//!
//! - `implementation` / `api` / `compileOnly` / `compileOnlyApi` (and a Kotlin multiplatform
//!   source set's, `commonMainImplementation`) on `project(":a:b")`, `project(path = ":a")`,
//!   `project(mapOf("path" to ":a"))`, Groovy's `project(':a')`, and a type-safe accessor
//!   `projects.a.b`; test, runtime-only and every other configuration is not followed.
//! - a project path is a directory under the nearest `settings.gradle(.kts)` above the build script
//!   (else the root), unless that settings file moves it with `project(":a").projectDir = file("x")`;
//!   it must hold a build script or a `src` directory.
//! - a source directory the build adds outside the module (`kotlin.srcDir("../shared/src/main/kotlin")`),
//!   by a string literal path (`file("…")`, `"$rootDir/…"` too).
//! - the helper module's own project dependencies, the same way (bounded: depth and count).
//!
//! Never followed: external coordinates (`group:name:version`, version catalog aliases),
//! `files(…)`, an included build's substitution, anything that resolves outside the checked
//! root (also through a symlink), the project root itself, a directory that holds the module or
//! sits inside it.

use std::collections::{HashSet, VecDeque};
use std::path::Path;

/// The deepest chain of helper modules followed (helper of a helper of a helper).
const MAX_DEPTH: usize = 6;
/// The most helper directories one module reads.
const MAX_HELPERS: usize = 24;

/// A helper directory a rule module reads, relative to the project root, and why.
#[derive(Clone, PartialEq, Debug)]
pub struct Helper {
    pub dir: String,
    /// `implementation(project(":shared")) in detekt2/build.gradle.kts`.
    pub via: String,
}

/// What `helpers_of` found: the helpers, and what could not be followed (for a note).
#[derive(Default, Debug)]
pub struct Helpers {
    pub found: Vec<Helper>,
    pub unresolved: Vec<String>,
}

/// The type-safe accessor segment of a project directory name: `detekt-rules` -> `detektRules`.
pub fn accessor_segment(name: &str) -> String {
    let mut out = String::new();
    let mut upper = false;
    for c in name.chars() {
        if c == '-' || c == '_' {
            upper = true;
        } else if upper {
            out.extend(c.to_uppercase());
            upper = false;
        } else {
            out.push(c);
        }
    }
    out
}

/// The script with its comments blanked (newlines kept), so a commented-out dependency is not one.
pub fn strip_comments(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    let mut quote: Option<u8> = None;
    let mut raw = false;
    while i < b.len() {
        let c = b[i];
        if let Some(q) = quote {
            if raw {
                if b[i..].starts_with(b"\"\"\"") {
                    out.push_str("\"\"\"");
                    i += 3;
                    quote = None;
                    raw = false;
                    continue;
                }
            } else if c == b'\\' && i + 1 < b.len() {
                out.push_str(&text[i..i + 1]);
                i += 1;
                let l = text[i..].chars().next().map_or(1, |c| c.len_utf8());
                out.push_str(&text[i..i + l]);
                i += l;
                continue;
            } else if c == q || c == b'\n' {
                quote = None;
            }
            let l = text[i..].chars().next().map_or(1, |c| c.len_utf8());
            out.push_str(&text[i..i + l]);
            i += l;
            continue;
        }
        if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                out.push(' ');
                i += 1;
            }
            continue;
        }
        if b[i..].starts_with(b"/*") {
            while i < b.len() && !b[i..].starts_with(b"*/") {
                out.push(if b[i] == b'\n' { '\n' } else { ' ' });
                i += 1;
            }
            if i < b.len() {
                out.push_str("  ");
                i += 2;
            }
            continue;
        }
        if b[i..].starts_with(b"\"\"\"") {
            out.push_str("\"\"\"");
            i += 3;
            quote = Some(b'"');
            raw = true;
            continue;
        }
        if c == b'"' || c == b'\'' {
            quote = Some(c);
        }
        let l = text[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&text[i..i + l]);
        i += l;
    }
    out
}

/// The statements of a build script that start with a word `is_config` accepts (a Gradle
/// configuration, bare or quoted: `api(…)`, `"implementation"(…)`, `add("implementation", …)`), as
/// (the word, the statement after it): up to the parenthesis that closes the call the word is
/// in, or the end of the line outside parentheses (Groovy).
pub fn config_statements(text: &str, is_config: &dyn Fn(&str) -> bool) -> Vec<(String, String)> {
    config_statements_at(text, is_config).into_iter().map(|(_, w, s)| (w, s)).collect()
}

/// [`config_statements`], each with where its word starts.
fn config_statements_at(text: &str, is_config: &dyn Fn(&str) -> bool) -> Vec<(usize, String, String)> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let mut i = 0;
    while i < bytes.len() {
        if !word(bytes[i]) || (i > 0 && word(bytes[i - 1])) {
            i += 1;
            continue;
        }
        let start = i;
        while i < bytes.len() && word(bytes[i]) {
            i += 1;
        }
        let w = &text[start..i];
        if !is_config(w) {
            continue;
        }
        // `libs.detekt.api` is a member, not a configuration.
        if w == "api" && text[..start].trim_end().ends_with('.') {
            continue;
        }
        let from = i;
        let mut depth = 0i32;
        let mut end = from;
        for (k, c) in text[from..].char_indices() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth < 0 {
                        end = from + k;
                        break;
                    }
                }
                '\n' if depth <= 0 && k > 0 && !text[from..from + k].trim().is_empty() && !text[from..from + k].trim_end().ends_with(',') => {
                    end = from + k;
                    break;
                }
                _ => {}
            }
            end = from + k + c.len_utf8();
            if k > 600 {
                break;
            }
        }
        out.push((start, w.to_string(), text[from..end].to_string()));
    }
    out
}

/// The projects a statement names: a path `:a:b` or an accessor chain `projects.a.b`.
pub fn statement_projects(stmt: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut from = 0;
    while let Some(p) = stmt[from..].find("projects.").map(|p| p + from) {
        from = p + "projects.".len();
        if p > 0 && (stmt.as_bytes()[p - 1].is_ascii_alphanumeric() || stmt.as_bytes()[p - 1] == b'_' || stmt.as_bytes()[p - 1] == b'.') {
            continue;
        }
        let chain: String = stmt[p..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.').collect();
        let chain = chain.trim_end_matches('.').to_string();
        if chain.len() > "projects.".len() && !out.contains(&chain) {
            out.push(chain);
        }
    }
    let mut from = 0;
    while let Some(p) = stmt[from..].find("project(").map(|p| p + from) {
        from = p + "project(".len();
        if p > 0 && (stmt.as_bytes()[p - 1].is_ascii_alphanumeric() || stmt.as_bytes()[p - 1] == b'_') {
            continue;
        }
        // The first string literal after `project(` (up to the next one) that is a project path.
        let rest = &stmt[from..];
        let rest = &rest[..rest.find("project(").unwrap_or(rest.len())];
        if let Some(path) = rest.split(['"', '\'']).skip(1).step_by(2).find(|s| s.starts_with(':')) {
            if !out.iter().any(|o| o == path) {
                out.push(path.to_string());
            }
        }
    }
    out
}

/// Whether a Gradle configuration puts a project on a module's compile classpath.
fn compile_config(w: &str) -> bool {
    let l = w.to_ascii_lowercase();
    let base = match l.strip_suffix("implementation").or_else(|| l.strip_suffix("compileonlyapi")).or_else(|| l.strip_suffix("compileonly")).or_else(|| l.strip_suffix("api")) {
        Some(b) => b,
        None => return false,
    };
    // A Kotlin multiplatform source set's (`commonMainImplementation`), not a test's or a variant's.
    base.is_empty() || base.ends_with("main")
}

/// The string literals of a statement.
fn literals(stmt: &str) -> Vec<String> {
    stmt.split(['"', '\'']).skip(1).step_by(2).map(|s| s.to_string()).collect()
}

/// The source directories a script adds by a literal path: `kotlin.srcDir("../shared/src")`,
/// `srcDirs("a", "b")`, `srcDirs += file("c")`, `setSrcDirs(listOf("d"))`. Paths are as written
/// (relative to the module, or `$rootDir/…`: relative to the settings directory, marked `/`-first).
pub fn script_src_dirs(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _, stmt) in config_statements_at(text, &|w| matches!(w, "srcDir" | "srcDirs" | "setSrcDirs")) {
        let prefix = stmt.trim_start();
        // Not the resources' or the assets' directory.
        let from = text[..at].rfind(['\n', ';', '{']).map_or(0, |p| p + 1);
        let before = &text[from..at];
        if before.contains("resources") || before.contains("assets") || before.contains("res.") {
            continue;
        }
        if !(prefix.starts_with('(') || prefix.starts_with("+=") || prefix.starts_with('=') || prefix.starts_with('"') || prefix.starts_with('\'')) {
            continue;
        }
        for lit in literals(&stmt) {
            let lit = lit.trim().to_string();
            if lit.is_empty() || lit.contains('*') || lit.contains("$buildDir") || lit.contains("build/") || lit.starts_with("build") {
                continue;
            }
            let lit = match lit.strip_prefix("${rootDir}/").or_else(|| lit.strip_prefix("$rootDir/")).or_else(|| lit.strip_prefix("${rootProject.projectDir}/")) {
                Some(rest) => format!("/{rest}"),
                None if lit.contains('$') => continue,
                None => lit,
            };
            if !out.contains(&lit) {
                out.push(lit);
            }
        }
    }
    out
}

/// `project(":a:b").projectDir = file("x")` (and `File(settingsDir, "x")`, `File(rootDir, "x")`) of
/// a settings script: (project path, directory relative to the settings directory).
pub fn settings_project_dirs(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in strip_comments(text).lines() {
        let Some(p) = line.find(".projectDir") else { continue };
        let Some(eq) = line[p..].find('=').map(|e| e + p) else { continue };
        let head = &line[..p];
        let Some(q) = head.rfind("project(") else { continue };
        let Some(path) = head[q..].split(['"', '\'']).nth(1).filter(|s| s.starts_with(':')) else { continue };
        let tail = &line[eq + 1..];
        if tail.trim_start().starts_with('=') {
            continue;
        }
        // The last literal: `File(rootDir, "x")`, `file("x")`, `new File(settingsDir, 'x')`.
        let Some(dir) = literals(tail).pop() else { continue };
        out.push((path.to_string(), dir.trim_end_matches('/').to_string()));
    }
    out
}

fn has_build_script(dir: &Path) -> bool {
    ["build.gradle.kts", "build.gradle"].iter().any(|s| dir.join(s).is_file())
}

fn is_project(dir: &Path) -> bool {
    dir.is_dir() && (has_build_script(dir) || dir.join("src").is_dir())
}

/// `base` + `rel` with `.` and `..` resolved; `None` where it climbs above the root.
fn join_rel(base: &str, rel: &str) -> Option<String> {
    if rel.starts_with('/') {
        return None;
    }
    let mut parts: Vec<&str> = base.split('/').filter(|s| !s.is_empty() && *s != ".").collect();
    for seg in rel.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            s => parts.push(s),
        }
    }
    Some(parts.join("/"))
}

/// Whether the directory is inside the (canonical) root, links followed.
fn inside_root(root: &Path, rel: &str) -> bool {
    let (Ok(r), Ok(d)) = (root.canonicalize(), root.join(rel).canonicalize()) else { return false };
    d.starts_with(&r)
}

/// The directory (relative to the root) of the nearest ancestor of `dir`, itself included, that
/// holds one of `names`.
fn nearest(root: &Path, dir: &str, names: &[&str]) -> Option<String> {
    let mut cur = dir.trim_matches('/').trim_start_matches("./").to_string();
    if cur == "." {
        cur.clear();
    }
    loop {
        if names.iter().any(|n| root.join(&cur).join(n).is_file()) {
            return Some(cur);
        }
        if cur.is_empty() {
            return None;
        }
        cur = cur.rsplit_once('/').map_or(String::new(), |(p, _)| p.to_string());
    }
}

fn read_script(root: &Path, dir: &str) -> Option<(String, String)> {
    for name in ["build.gradle.kts", "build.gradle"] {
        let rel = if dir.is_empty() { name.to_string() } else { format!("{dir}/{name}") };
        if let Ok(text) = std::fs::read_to_string(root.join(&rel)) {
            return Some((rel, strip_comments(&text)));
        }
    }
    None
}

const SETTINGS: [&str; 2] = ["settings.gradle.kts", "settings.gradle"];

/// The directory of a project path (`:a:b`) or accessor (`projects.a.b`) named by a script in
/// `from` (the project directory), if it is a project of the checked root.
fn resolve_project(root: &Path, from: &str, project: &str) -> Option<String> {
    let settings_dir = nearest(root, from, &SETTINGS).unwrap_or_default();
    let dir = if let Some(chain) = project.strip_prefix("projects.") {
        let mut cur = settings_dir.clone();
        for seg in chain.split('.') {
            let mut hits: Vec<String> = std::fs::read_dir(root.join(&cur)).ok()?.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.') && accessor_segment(n) == seg).collect();
            hits.sort();
            if hits.len() != 1 {
                return None;
            }
            cur = join_rel(&cur, &hits[0])?;
        }
        cur
    } else {
        let rel = project.trim_start_matches(':').replace(':', "/");
        if rel.is_empty() {
            return None;
        }
        let moved = SETTINGS.iter().find_map(|s| std::fs::read_to_string(root.join(&settings_dir).join(s)).ok()).and_then(|t| settings_project_dirs(&t).into_iter().rev().find(|(p, _)| p == project).map(|(_, d)| d));
        match moved {
            Some(d) => join_rel(&settings_dir, &d)?,
            None => join_rel(&settings_dir, &rel)?,
        }
    };
    (!dir.is_empty() && is_project(&root.join(&dir)) && inside_root(root, &dir)).then_some(dir)
}

/// What the module at `module_dir` (a Gradle module directory or a source root inside one)
/// depends on inside the root: the helper directories, in the order the build lists them,
/// followed through the helpers' own build scripts.
pub fn helpers_of(root: &Path, module_dir: &str) -> Helpers {
    let module = module_dir.trim_matches('/').trim_start_matches("./");
    let module = if module == "." { "" } else { module };
    let mut out = Helpers::default();
    let Some(start) = nearest(root, module, &["build.gradle.kts", "build.gradle"]) else { return out };
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(start.clone());
    // (project directory whose script is read, depth)
    let mut queue: VecDeque<(String, usize)> = VecDeque::new();
    queue.push_back((start, 0));
    let overlaps = |d: &str| d.is_empty() || module == d || module.starts_with(&format!("{d}/")) || d.starts_with(&format!("{module}/")) || module.is_empty();
    while let Some((proj, depth)) = queue.pop_front() {
        let Some((script, text)) = read_script(root, &proj) else { continue };
        let mut wanted: Vec<(String, String)> = Vec::new(); // (directory, via)
        let add = |dir: Option<String>, what: String, wanted: &mut Vec<(String, String)>, out: &mut Helpers| match dir {
            Some(d) => wanted.push((d, format!("{what} in {script}"))),
            None => out.unresolved.push(format!("{what} in {script}: not a project of this checkout")),
        };
        for (config, stmt) in config_statements(&text, &compile_config) {
            for p in statement_projects(&stmt) {
                add(resolve_project(root, &proj, &p), format!("{config}({})", if p.starts_with(':') { format!("project(\"{p}\")") } else { p.clone() }), &mut wanted, &mut out);
            }
        }
        let settings_dir = nearest(root, &proj, &SETTINGS).unwrap_or_default();
        for lit in script_src_dirs(&text) {
            let joined = match lit.strip_prefix('/') {
                Some(rest) => join_rel(&settings_dir, rest),
                None => join_rel(&proj, &lit),
            };
            let dir = joined.filter(|d| root.join(d).is_dir() && inside_root(root, d));
            add(dir, format!("srcDir(\"{lit}\")"), &mut wanted, &mut out);
        }
        for (dir, via) in wanted {
            if overlaps(&dir) || !seen.insert(dir.clone()) {
                continue;
            }
            if out.found.len() >= MAX_HELPERS {
                out.unresolved.push(format!("{via}: more than {MAX_HELPERS} helper directories, the rest are not read"));
                break;
            }
            out.found.push(Helper { dir: dir.clone(), via });
            if depth < MAX_DEPTH && is_project(&root.join(&dir)) {
                queue.push_back((dir, depth + 1));
            }
        }
    }
    out.unresolved.sort();
    out.unresolved.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deps(text: &str) -> Vec<(String, Vec<String>)> {
        config_statements(&strip_comments(text), &compile_config).into_iter().map(|(c, s)| (c, statement_projects(&s))).filter(|(_, p)| !p.is_empty()).collect()
    }

    #[test]
    fn project_dependencies_are_read_in_every_form() {
        let d = deps("dependencies {\n  implementation(project(\":shared\"))\n  api(projects.core.util)\n  compileOnly project(':groovy')\n  \"implementation\"(project(path = \":q\"))\n  add(\"api\", project(mapOf(\"path\" to \":m\")))\n  commonMainImplementation(projects.kmp)\n}\n");
        let flat: Vec<String> = d.iter().flat_map(|(_, p)| p.clone()).collect();
        assert_eq!(flat, [":shared", "projects.core.util", ":groovy", ":q", ":m", "projects.kmp"]);
    }

    #[test]
    fn other_configurations_comments_and_coordinates_are_not_followed() {
        assert!(deps("dependencies {\n  testImplementation(project(\":t\"))\n  runtimeOnly(project(\":r\"))\n  debugImplementation(project(\":d\"))\n  detektPlugins(project(\":p\"))\n  implementation(\"g:a:1\")\n  implementation(libs.foo)\n  compileOnly(libs.detekt.api)\n  // implementation(project(\":commented\"))\n  /* api(project(\":block\")) */\n}\n").is_empty());
    }

    #[test]
    fn a_member_called_api_is_not_a_configuration() {
        assert!(deps("compileOnly(libs.detekt.api)\nimplementation(project(\":x\"))\n").iter().all(|(c, _)| c == "implementation"));
    }

    #[test]
    fn source_dirs_outside_the_module_are_read_by_literal() {
        let t = "sourceSets {\n  main {\n    kotlin.srcDir(\"../shared/src/main/kotlin\")\n    resources.srcDir(\"../res\")\n    java.srcDirs(\"$rootDir/common/src\", \"build/generated\")\n  }\n}\n";
        assert_eq!(script_src_dirs(&strip_comments(t)), ["../shared/src/main/kotlin", "/common/src"]);
    }

    #[test]
    fn settings_may_move_a_project() {
        let t = "include(\":a\")\nproject(\":a\").projectDir = file(\"../x/a\")\n// project(\":b\").projectDir = file(\"c\")\nproject(\":c\").projectDir = File(rootDir, \"libs/c\")\n";
        assert_eq!(settings_project_dirs(t), [(":a".to_string(), "../x/a".to_string()), (":c".to_string(), "libs/c".to_string())]);
    }

    #[test]
    fn paths_stay_inside_the_root() {
        assert_eq!(join_rel("a/b", "../c").as_deref(), Some("a/c"));
        assert_eq!(join_rel("a", "../../c"), None);
        assert_eq!(join_rel("", "x/./y").as_deref(), Some("x/y"));
        assert_eq!(join_rel("a", "/etc"), None);
    }

    fn tree(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("gl-rulesrc-modules-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (p, t) in files {
            let path = root.join(p);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, t).unwrap();
        }
        root.canonicalize().unwrap()
    }

    #[test]
    fn helpers_follow_project_dependencies_transitively_inside_the_root() {
        let root = tree(
            "follow",
            &[
                ("settings.gradle.kts", "include(\":rules\", \":shared\", \":shared:inner\", \":detekt-extra\")\n"),
                ("rules/build.gradle.kts", "dependencies {\n  compileOnly(libs.detekt.api)\n  implementation(project(\":shared\"))\n  api(projects.detektExtra)\n  testImplementation(project(\":nope\"))\n  implementation(project(\":missing\"))\n}\n"),
                ("rules/src/main/kotlin/R.kt", "class R\n"),
                ("shared/build.gradle.kts", "dependencies { api(project(\":shared:inner\")) }\n"),
                ("shared/src/main/kotlin/S.kt", "class S\n"),
                ("shared/inner/build.gradle.kts", "dependencies { implementation(project(\":rules\")) }\n"),
                ("shared/inner/src/main/kotlin/I.kt", "class I\n"),
                ("detekt-extra/build.gradle.kts", ""),
                ("detekt-extra/src/main/kotlin/E.kt", "class E\n"),
                ("nope/build.gradle.kts", ""),
            ],
        );
        let h = helpers_of(&root, "rules");
        std::fs::remove_dir_all(&root).ok();
        let dirs: Vec<&str> = h.found.iter().map(|h| h.dir.as_str()).collect();
        assert_eq!(dirs, ["shared", "detekt-extra", "shared/inner"], "{h:?}");
        assert_eq!(h.found[0].via, "implementation(project(\":shared\")) in rules/build.gradle.kts");
        assert_eq!(h.found[1].via, "api(projects.detektExtra) in rules/build.gradle.kts");
        assert_eq!(h.unresolved, ["implementation(project(\":missing\")) in rules/build.gradle.kts: not a project of this checkout"]);
    }

    #[test]
    fn a_source_root_finds_its_modules_script_and_a_projects_dir_override_is_followed() {
        let root = tree(
            "srcroot",
            &[
                ("settings.gradle", "include ':rules'\ninclude ':common'\nproject(':common').projectDir = new File(settingsDir, 'libs/common')\n"),
                ("rules/build.gradle", "dependencies {\n    implementation project(':common')\n}\nsourceSets.main.kotlin.srcDir '../extra/src'\n"),
                ("rules/src/main/kotlin/R.kt", "class R\n"),
                ("libs/common/build.gradle", ""),
                ("libs/common/src/main/kotlin/C.kt", "class C\n"),
                ("extra/src/X.kt", "class X\n"),
            ],
        );
        let h = helpers_of(&root, "rules/src/main/kotlin");
        std::fs::remove_dir_all(&root).ok();
        let dirs: Vec<&str> = h.found.iter().map(|h| h.dir.as_str()).collect();
        assert_eq!(dirs, ["libs/common", "extra/src"], "{h:?}");
    }

    #[test]
    fn nothing_outside_the_root_and_not_the_root_or_the_module_itself() {
        let root = tree(
            "escape",
            &[
                ("settings.gradle.kts", ""),
                ("m/build.gradle.kts", "dependencies { implementation(project(\":\")) }\nsourceSets { main { kotlin.srcDir(\"../../outside\"); kotlin.srcDir(\"..\"); kotlin.srcDir(\"src/main/extra\") } }\n"),
                ("m/src/main/extra/A.kt", "class A\n"),
            ],
        );
        let h = helpers_of(&root, "m");
        std::fs::remove_dir_all(&root).ok();
        assert!(h.found.is_empty(), "{h:?}");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_out_of_the_root_is_not_followed() {
        let outside = tree("link-out", &[("lib/build.gradle.kts", ""), ("lib/src/L.kt", "class L\n")]);
        let root = tree("link", &[("settings.gradle.kts", ""), ("m/build.gradle.kts", "dependencies { implementation(project(\":lib\")) }\n")]);
        std::os::unix::fs::symlink(outside.join("lib"), root.join("lib")).unwrap();
        let h = helpers_of(&root, "m");
        std::fs::remove_dir_all(&root).ok();
        std::fs::remove_dir_all(&outside).ok();
        assert!(h.found.is_empty(), "{h:?}");
    }
}
