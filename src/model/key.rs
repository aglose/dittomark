//! The model's staleness key: a hash of every file that can change what Gradle resolves.
//!
//! - `*.gradle` and `*.gradle.kts` (build, settings and script plugins) and `gradle.properties`;
//! - version catalogs (`*.versions.toml`) and lockfiles (`*.lockfile`);
//! - the wrapper's and the daemon JVM's `gradle-*.properties`;
//! - the sources of build logic: `buildSrc` and the builds `pluginManagement` includes, where
//!   convention plugins say what each module depends on.
//!
//! Names (relative to the root) and contents both count, and CR LF reads as LF, so that a
//! checkout on another machine has the same key. Build output, hidden directories and the
//! modules' own `src` trees are not walked. Not seen: files outside the root other than the
//! included build logic, and `~/.gradle`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The key of the project at `root`, 32 hex digits. A file that cannot be read counts as empty.
pub fn staleness_key(root: &Path) -> String {
    let mut hash = Fnv::new();
    for (name, path) in key_files(root) {
        let mut text = std::fs::read(&path).unwrap_or_default();
        text.retain(|&b| b != b'\r');
        hash.add(name.as_bytes());
        hash.add(&[0]);
        hash.add(&(text.len() as u64).to_le_bytes());
        hash.add(&text);
    }
    format!("{:032x}", hash.0)
}

/// The files the key is made of: name relative to the root (with `/`), and path; sorted by name.
pub fn key_files(root: &Path) -> BTreeMap<String, PathBuf> {
    let mut out = BTreeMap::new();
    let mut logic: Vec<String> = vec!["buildSrc".into()];
    let mut ext: Vec<String> = Vec::new();
    for settings in ["settings.gradle.kts", "settings.gradle"] {
        if let Ok(text) = std::fs::read_to_string(root.join(settings)) {
            let (l, e) = include_builds(&text);
            logic.extend(l);
            ext.extend(e);
        }
    }
    walk(root, "", false, &mut out);
    for dir in logic {
        let path = root.join(&dir);
        if path.is_dir() {
            walk(&path, &dir, true, &mut out);
        }
    }
    for dir in ext {
        if dir.starts_with("..") {
            let path = root.join(&dir);
            if path.is_dir() {
                walk(&path, &dir, false, &mut out);
            }
        }
    }
    out
}

fn walk(dir: &Path, rel: &str, logic: bool, out: &mut BTreeMap<String, PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let entries: Vec<_> = entries.flatten().collect();
    // A module's `src` holds sources, not build files; elsewhere `src` is just a name.
    let module = entries.iter().any(|e| {
        let n = e.file_name();
        n == "build.gradle.kts" || n == "build.gradle"
    });
    for e in entries {
        let name = e.file_name();
        let Some(name) = name.to_str() else { continue };
        let Ok(ft) = e.file_type() else { continue };
        let child = if rel.is_empty() { name.to_string() } else { format!("{rel}/{name}") };
        if ft.is_dir() {
            if name.starts_with('.') || name == "build" || name == "node_modules" {
                continue;
            }
            // Build logic's sources are build files; its tests are not.
            let skip = if logic { name.starts_with("test") && rel.ends_with("src") } else { module && name == "src" };
            if !skip {
                walk(&e.path(), &child, logic, out);
            }
        } else if is_build_file(name) || (logic && is_source(name) && child.contains("/src/")) {
            out.insert(child, e.path());
        }
    }
}

fn is_build_file(name: &str) -> bool {
    name.ends_with(".gradle")
        || name.ends_with(".gradle.kts")
        || name.ends_with(".versions.toml")
        || name.ends_with(".lockfile")
        || matches!(name, "gradle.properties" | "gradle-wrapper.properties" | "gradle-daemon-jvm.properties")
}

fn is_source(name: &str) -> bool {
    [".kt", ".kts", ".java", ".groovy"].iter().any(|x| name.ends_with(x))
}

/// Returns `(plugin_management_builds, top_level_included_builds)`.
/// `pluginManagement { includeBuild("…") }` builds are build logic; top-level `includeBuild("…")`
/// builds starting with `..` live outside the root and need their build files walked explicitly.
fn include_builds(settings: &str) -> (Vec<String>, Vec<String>) {
    let mut logic = Vec::new();
    let mut ext = Vec::new();
    let b = settings.as_bytes();
    let mut i = 0;
    let mut depth = 0u32;
    // The depth `pluginManagement`'s brace opened at, while inside it.
    let mut inside: Option<u32> = None;
    let mut pending = false;
    while i < b.len() {
        let rest = &b[i..];
        if rest.starts_with(b"//") {
            i += rest.iter().position(|&c| c == b'\n').unwrap_or(rest.len());
            continue;
        }
        if rest.starts_with(b"/*") {
            i += rest.windows(2).position(|w| w == b"*/").map(|p| p + 2).unwrap_or(rest.len());
            continue;
        }
        match b[i] {
            q @ (b'"' | b'\'') => {
                let mut j = i + 1;
                while j < b.len() && b[j] != q && b[j] != b'\n' {
                    j += if b[j] == b'\\' { 2 } else { 1 };
                }
                i = j + 1;
                continue;
            }
            b'{' => {
                depth += 1;
                if pending {
                    inside = Some(depth);
                    pending = false;
                }
            }
            b'}' => {
                if inside == Some(depth) {
                    inside = None;
                }
                depth = depth.saturating_sub(1);
            }
            c if c.is_ascii_alphabetic() => {
                let end = i + rest.iter().position(|c| !(c.is_ascii_alphanumeric() || *c == b'_')).unwrap_or(rest.len());
                match &b[i..end] {
                    b"pluginManagement" => pending = true,
                    b"includeBuild" => {
                        // `includeBuild("x")` or Groovy's `includeBuild 'x'`.
                        let after = settings[end..].trim_start().trim_start_matches('(').trim_start();
                        if let Some(q) = after.chars().next().filter(|&c| c == '"' || c == '\'') {
                            if let Some(close) = after[1..].find(q) {
                                let dir = after[1..1 + close].trim_start_matches("./").trim_end_matches('/');
                                if !dir.is_empty() && !dir.contains('$') && !Path::new(dir).is_absolute() {
                                    if inside.is_some() {
                                        logic.push(dir.to_string());
                                    } else if depth == 0 {
                                        ext.push(dir.to_string());
                                    }
                                }
                            }
                        }
                    }
                    _ => {}
                }
                i = end;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    (logic, ext)
}

/// FNV-1a, 128 bits: stable across versions and machines, and enough to notice a change.
struct Fnv(u128);

impl Fnv {
    fn new() -> Fnv {
        Fnv(0x6c62272e07bb014262b821756295c58d)
    }

    fn add(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u128).wrapping_mul(0x0000000001000000000000000000013b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("greenlight-key-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for (path, text) in files {
            let p = dir.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
        }
        dir
    }

    const PROJECT: &[(&str, &str)] = &[
        ("settings.gradle.kts", "pluginManagement {\n  repositories { includeBuild(\"logic\") }\n}\nincludeBuild(\"lib-build\")\n"),
        ("build.gradle.kts", ""),
        ("gradle.properties", "a=1\n"),
        ("gradle/libs.versions.toml", "[versions]\n"),
        ("gradle/wrapper/gradle-wrapper.properties", "distributionUrl=x\n"),
        ("app/build.gradle.kts", "plugins {}\n"),
        ("app/gradle.lockfile", "empty=\n"),
        ("app/src/main/kotlin/A.kt", "class A\n"),
        ("app/src/test/resources/fixture.gradle.kts", "x\n"),
        ("app/build/generated/x.gradle", "x\n"),
        (".gradle/config.gradle", "x\n"),
        ("local.properties", "sdk.dir=/x\n"),
        ("logic/settings.gradle.kts", ""),
        ("logic/convention/build.gradle.kts", ""),
        ("logic/convention/src/main/kotlin/Plugin.kt", "class P\n"),
        ("logic/convention/src/test/kotlin/PluginTest.kt", "class T\n"),
        ("lib-build/build.gradle.kts", ""),
        ("lib-build/src/main/kotlin/Lib.kt", "class L\n"),
        ("buildSrc/src/main/java/Deps.java", "class D {}\n"),
    ];

    #[test]
    fn the_key_covers_the_build_files() {
        let dir = tree("files", PROJECT);
        let names: Vec<String> = key_files(&dir).into_keys().collect();
        assert_eq!(
            names,
            [
                "app/build.gradle.kts",
                "app/gradle.lockfile",
                "build.gradle.kts",
                "buildSrc/src/main/java/Deps.java",
                "gradle.properties",
                "gradle/libs.versions.toml",
                "gradle/wrapper/gradle-wrapper.properties",
                "lib-build/build.gradle.kts",
                "logic/convention/build.gradle.kts",
                "logic/convention/src/main/kotlin/Plugin.kt",
                "logic/settings.gradle.kts",
                "settings.gradle.kts",
            ]
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_key_changes_with_the_build_and_only_with_it() {
        let dir = tree("changes", PROJECT);
        let key = staleness_key(&dir);
        assert_eq!(key.len(), 32);
        std::fs::write(dir.join("app/src/main/kotlin/A.kt"), "class B\n").unwrap();
        std::fs::write(dir.join("local.properties"), "sdk.dir=/y\n").unwrap();
        std::fs::write(dir.join("gradle.properties"), "a=1\r\n").unwrap();
        assert_eq!(staleness_key(&dir), key);
        for (path, text) in [
            ("app/build.gradle.kts", "plugins { }\n"),
            ("gradle/libs.versions.toml", "[versions]\nx = \"1\"\n"),
            ("logic/convention/src/main/kotlin/Plugin.kt", "class Q\n"),
            ("new/build.gradle", ""),
        ] {
            let before = staleness_key(&dir);
            let p = dir.join(path);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, text).unwrap();
            assert_ne!(staleness_key(&dir), before, "{path}");
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn plugin_builds_are_those_plugin_management_includes() {
        let s = "// includeBuild(\"no\")\npluginManagement {\n  includeBuild('./build-logic/')\n  repositories { google() }\n}\n/* includeBuild(\"no\") */\nincludeBuild(\"lib\")\n";
        assert_eq!(include_builds(s), (vec!["build-logic".into()], vec!["lib".into()]));
        assert_eq!(include_builds("pluginManagement { repositories { includeBuild \"p\" } }"), (vec!["p".into()], vec![]));
    }

    #[test]
    fn external_include_build_hashes_build_scripts_only() {
        let root = std::env::temp_dir().join(format!("greenlight-ext-key-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let app = root.join("app");
        let shared = root.join("shared");
        std::fs::create_dir_all(shared.join("src/main/kotlin")).unwrap();
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(app.join("settings.gradle.kts"), "includeBuild(\"../shared\")\n").unwrap();
        std::fs::write(shared.join("build.gradle.kts"), "plugins { kotlin(\"jvm\") }\n").unwrap();
        std::fs::write(shared.join("src/main/kotlin/Foo.kt"), "class Foo\n").unwrap();

        let k0 = staleness_key(&app);
        std::fs::write(shared.join("src/main/kotlin/Foo.kt"), "class Bar\n").unwrap();
        assert_eq!(staleness_key(&app), k0, "external non-plugin Kotlin source changes must not invalidate key");

        std::fs::write(shared.join("build.gradle.kts"), "plugins { kotlin(\"android\") }\n").unwrap();
        assert_ne!(staleness_key(&app), k0, "external build script change must invalidate key");

        let _ = std::fs::remove_dir_all(&root);
    }
}
