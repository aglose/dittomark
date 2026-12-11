//! `[detekt] rule-sources`: the project's own detekt rule modules, found where the build adds
//! them to detekt's plugins: `detektPlugins(project(":tests:detekt-rules"))`, Groovy's
//! `detektPlugins project(':rules')`, `add("detektPlugins", project(mapOf("path" to ":x")))` (Element
//! X's convention plugin), or a type-safe accessor `detektPlugins(projects.tests.detektRules)`.
//! A published rule jar (`detektPlugins("group:name:1.0")`) or `files(…)` is not a source.

use std::path::Path;

/// What one build file adds to `detektPlugins`: a Gradle project path (`:tests:detekt-rules`) or
/// a type-safe accessor (`projects.tests.detektRules`).
fn added_projects(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut from = 0;
    while let Some(i) = text[from..].find("detektPlugins").map(|i| i + from) {
        from = i + "detektPlugins".len();
        // A word of its own (not `myDetektPluginsHelper`).
        if i > 0 && (bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_') {
            continue;
        }
        if bytes.get(from).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_') {
            continue;
        }
        // The statement: up to the parenthesis that closes the call `detektPlugins` is in (or its
        // own argument list), or the end of the line outside parentheses (Groovy).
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
        let stmt = &text[from..end];
        if let Some(p) = stmt.find("projects.") {
            let chain: String = stmt[p..].chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '.').collect();
            let chain = chain.trim_end_matches('.').to_string();
            if chain.len() > "projects.".len() && !out.contains(&chain) {
                out.push(chain);
            }
            continue;
        }
        let Some(p) = stmt.find("project(") else { continue };
        // The first string literal after `project(` that is a project path.
        let rest = &stmt[p + "project(".len()..];
        let mut quoted = rest.split(['"', '\'']).skip(1).step_by(2);
        if let Some(path) = quoted.find(|s| s.starts_with(':')) {
            if !out.iter().any(|o| o == path) {
                out.push(path.to_string());
            }
        }
    }
    out
}

/// `detekt-rules` / `detekt_rules` as a type-safe project accessor's segment: `detektRules`.
fn accessor_segment(name: &str) -> String {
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

/// The directory of a project, relative to the root: the path's directory under the build that
/// adds it (the nearest `settings.gradle(.kts)` above the file, else the root), where it holds a
/// build script; for an accessor, the one module directory whose accessor it is.
fn project_dir(root: &Path, project: &str, adder: &str, modules: &[&str], settings_dirs: &[&str]) -> Option<String> {
    let has_script = |d: &str| ["build.gradle.kts", "build.gradle"].iter().any(|s| root.join(d).join(s).is_file());
    if let Some(chain) = project.strip_prefix("projects.") {
        let found: Vec<&&str> = modules.iter().filter(|m| !m.is_empty() && m.split('/').map(accessor_segment).collect::<Vec<_>>().join(".") == chain).collect();
        return (found.len() == 1).then(|| found[0].to_string());
    }
    let rel = project.trim_start_matches(':').replace(':', "/");
    if rel.is_empty() {
        return None;
    }
    let mut bases: Vec<&str> = settings_dirs.iter().copied().filter(|d| d.is_empty() || adder.starts_with(&format!("{d}/"))).collect();
    bases.sort_by_key(|d| std::cmp::Reverse(d.len()));
    bases.push("");
    bases.into_iter().map(|b| if b.is_empty() { rel.clone() } else { format!("{b}/{rel}") }).find(|d| has_script(d))
}

/// The rule modules the build adds to `detektPlugins`, each with the first file that adds it, and
/// the projects whose directory was not found.
#[allow(clippy::type_complexity)]
pub(super) fn detect(root: &Path, files: &[String], build_texts: &[(String, String)], modules: &[&str]) -> (Vec<(String, String)>, Vec<(String, String)>) {
    let settings_dirs: Vec<&str> = files
        .iter()
        .filter_map(|f| {
            let name = f.rsplit('/').next()?;
            matches!(name, "settings.gradle.kts" | "settings.gradle").then(|| f.rsplit_once('/').map_or("", |(d, _)| d))
        })
        .collect();
    let (mut found, mut unresolved): (Vec<(String, String)>, Vec<(String, String)>) = (Vec::new(), Vec::new());
    for (f, text) in build_texts {
        for p in added_projects(text) {
            match project_dir(root, &p, f, modules, &settings_dirs) {
                Some(d) => {
                    if !found.iter().any(|(x, _)| *x == d) {
                        found.push((d, f.clone()));
                    }
                }
                None => {
                    if !unresolved.iter().any(|(x, _)| *x == p) {
                        unresolved.push((p, f.clone()));
                    }
                }
            }
        }
    }
    (found, unresolved)
}

/// The `rule-sources` lines of `[detekt]`.
pub(super) fn render(found: &[(String, String)], unresolved: &[(String, String)]) -> String {
    let mut s = String::new();
    if !found.is_empty() {
        s.push_str("# The build's own detekt rules, added to detektPlugins as projects:\n");
        for (d, f) in found {
            s.push_str(&format!("#   {d} (by {f})\n"));
        }
        s.push_str(&format!(
            "# greenlight reads them from source and runs the rules it admits (`greenlight rules --sources`\n# lists each with its status). Keep the others in the detekt run and import its report\n# (`greenlight rules --sources --not-running --format detekt-yml` writes its configuration).\nrule-sources = [{}]\n",
            found.iter().map(|(d, _)| format!("\"{d}\"")).collect::<Vec<_>>().join(", ")
        ));
    }
    for (p, f) in unresolved {
        s.push_str(&format!("# {f} adds the project {p} to detektPlugins, whose directory init did not find; if it\n# holds detekt rules, name it: rule-sources = [\"path/to/it\"]\n"));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_added_to_detekt_plugins_are_read_in_every_form() {
        assert_eq!(added_projects("dependencies {\n    detektPlugins(project(\":tests:detekt-rules\"))\n}\n"), [":tests:detekt-rules"]);
        assert_eq!(added_projects("dependencies {\n    detektPlugins project(':rules')\n    implementation project(':other')\n}\n"), [":rules"]);
        assert_eq!(added_projects("dependencies.add(\"detektPlugins\", dependencies.project(mapOf(\"path\" to \":tests:detekt-rules\")))\n"), [":tests:detekt-rules"]);
        assert_eq!(added_projects("dependencies { \"detektPlugins\"(project(path = \":x\")) }"), [":x"]);
        assert_eq!(added_projects("add(\n    \"detektPlugins\",\n    project(\":multi\"),\n)\n"), [":multi"]);
        assert_eq!(added_projects("detektPlugins(projects.tests.detektRules)\n"), ["projects.tests.detektRules"]);
        // Not a project: a published jar, files, a catalog alias; nor another configuration's project.
        assert!(added_projects("detektPlugins(\"io.nlopez:compose:0.4\")\ndetektPlugins(files(tasks.jar))\ndetektPlugins(libs.detekt.compose)\nimplementation(project(\":a\"))\n").is_empty());
        assert!(added_projects("val myDetektPlugins = project(\":a\")\n").is_empty());
    }

    #[test]
    fn accessors_are_camel_case() {
        assert_eq!(accessor_segment("detekt-rules"), "detektRules");
        assert_eq!(accessor_segment("detekt_custom_rules"), "detektCustomRules");
    }
}
