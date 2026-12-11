//! Lint checks that come in jars: the `lint.jar`s libraries ship in their AARs, and the lint
//! checks a project adds itself (`lintChecks`, `lintPublish`).
//!
//! greenlight runs no jar. It has ported most library checks (the `LIBRARY_CHECKS` modules of
//! `rules::lint`), and says which of a jar's issues it covers (`model --lint-jars`). lint runs a
//! library check only where a `lint.jar` on the module's classpath has it, and a library adds
//! and drops issues from one release to the next (`NonObservableLocale` is in Compose UI's
//! lint.jar from 1.11 on): with a model that says which lint.jars each module has, a library
//! check's finding is kept only where one of them has its issue id (`gate`). A project's own
//! lint checks are listed, once per run, as not run.

use crate::config::Config;
use crate::engine::{Finding, SourceFile};
use crate::model::{Model, Module};
use crate::rules::{Origin, RuleMeta};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The `rules::lint` modules whose issues libraries ship in their `lint.jar`s (each module's
/// header names the registries), not lint's own. Checked against the issue ids read from the 33
/// library lint.jars of Element X's model and the 26 of the AARs `tools/ci/lint-classpath.sh`
/// pins (`model --lint-jars`): each id greenlight knows is in one of these modules.
pub const LIBRARY_CHECKS: &[&str] = &[
    "accompanist_permissions",
    "autoboxing_state_value_property",
    "composable_flow_operator",
    "composable_state_flow_value",
    "compose_coroutine_creation",
    "compose_retain",
    "frequently_changing_value",
    "mutable_collection_mutable_state",
    "opaque_unit_key",
    "produce_state",
    "remember_in_composition",
    "unremembered_state",
    "androidx_activity_fragment",
    "androidx_annotation_experimental",
    "androidx_appcompat",
    "androidx_lifecycle",
    "androidx_navigation",
    "androidx_recyclerview",
    "androidx_startup",
    "androidx_uiautomator",
    "androidx_webkit",
    "androidx_work",
    "coil",
    "compose_animation",
    "compose_foundation",
    "compose_material",
    "compose_runtime",
    "compose_saveable",
    "compose_stability",
    "compose_ui",
    "timber",
];

/// The ids of the issues of `LIBRARY_CHECKS`.
pub fn library_issue_ids() -> HashSet<&'static str> {
    crate::rules::lint::modules().into_iter().filter(|(m, _, _)| LIBRARY_CHECKS.contains(m)).flat_map(|(_, issues, _)| issues.iter().map(|i| i.id)).collect()
}

/// What a lint check jar holds, as read (see `classpath::lint_jar_ids`).
#[derive(Default)]
pub struct JarIds {
    /// The ids its classes create issues with, sorted.
    pub issues: Vec<String>,
    /// Every string constant shaped like an issue id.
    pub names: HashSet<String>,
}

/// Read each jar once.
#[derive(Default)]
pub struct Jars {
    read: HashMap<PathBuf, Option<JarIds>>,
}

impl Jars {
    pub fn get(&mut self, path: &Path) -> Option<&JarIds> {
        self.read
            .entry(path.to_path_buf())
            .or_insert_with(|| crate::classpath::lint_jar_ids(path).map(|(issues, names)| JarIds { issues, names }))
            .as_ref()
    }
}

/// Whether a lint issue is ported, ported but needs types (the model's libraries), or not ported.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Coverage {
    Ported,
    NeedsTypes,
    NotPorted,
}

/// Every lint issue greenlight knows of and how it is covered (under the default
/// configuration), by id and by alias.
pub fn lint_coverage() -> HashMap<&'static str, Coverage> {
    let mut registry = crate::rules::Registry::all();
    let metas = registry.metas();
    let defaults = Config::new(PathBuf::from("."));
    let all_on = vec![true; metas.len()];
    let mut at = registry.kt.len();
    for c in registry.checks.iter_mut() {
        let n = c.issues().len();
        c.configure(&defaults.rule_config(metas[at]).with_issues(c.issues(), &all_on[at..at + n]));
        at += n;
    }
    let typed = registry.typed();
    let mut out = HashMap::new();
    for (meta, implemented) in crate::rules::lint::known() {
        out.insert(meta.id, if implemented { Coverage::Ported } else { Coverage::NotPorted });
    }
    let mut at = registry.kt.len();
    for c in &registry.checks {
        for (i, m) in c.issues().iter().enumerate() {
            if m.origin == Origin::Lint {
                let cov = if typed[at + i] || c.reads_classpath() { Coverage::NeedsTypes } else { Coverage::Ported };
                out.insert(m.id, cov);
                for a in m.aliases {
                    out.entry(a).or_insert(cov);
                }
            }
        }
        at += c.issues().len();
    }
    for (id, _) in crate::rules::lint::unported() {
        out.insert(id, Coverage::NotPorted);
    }
    out
}

/// One line per coverage kind: `ported 3: A, B, C`.
pub fn coverage_lines(ids: &[String], coverage: &HashMap<&'static str, Coverage>) -> Vec<String> {
    let mut groups: [(&str, Vec<&str>); 3] = [("ported", Vec::new()), ("needs types", Vec::new()), ("not ported", Vec::new())];
    for id in ids {
        let g = match coverage.get(id.as_str()) {
            Some(Coverage::Ported) => 0,
            Some(Coverage::NeedsTypes) => 1,
            _ => 2,
        };
        groups[g].1.push(id);
    }
    groups.iter().filter(|(_, v)| !v.is_empty()).map(|(name, v)| format!("{name} {}: {}", v.len(), v.join(", "))).collect()
}

/// The project's own lint checks, as its model says: per module, what `lintChecks` /
/// `lintPublish` adds, and the issue ids found for it (from an external jar's classes, or from a
/// project's Kotlin sources).
pub struct OwnChecks {
    pub module: String,
    pub configuration: String,
    /// `:lint-rules` or `group:name:version`.
    pub what: String,
    pub ids: Vec<String>,
    /// Where the ids were read: the jar, or the project's directory.
    pub from: Option<String>,
}

pub fn own_checks(model: &Model, root: &Path, jars: &mut Jars) -> Vec<OwnChecks> {
    let mut out = Vec::new();
    for md in &model.modules {
        for (conf, kind, dep) in &md.declared {
            if conf == "detektPlugins" {
                continue;
            }
            let (ids, from) = if kind == "project" {
                match model.modules.iter().find(|m| &m.path == dep) {
                    Some(m) => {
                        let dir = if Path::new(&m.dir).is_absolute() { PathBuf::from(&m.dir) } else { root.join(&m.dir) };
                        (source_issue_ids(&dir), Some(m.dir.clone()))
                    }
                    None => (Vec::new(), None),
                }
            } else {
                match md.lint_check_jars.iter().find(|a| &a.coordinates == dep) {
                    Some(a) => (jars.get(&a.path).map(|j| j.issues.clone()).unwrap_or_default(), Some(a.path.display().to_string())),
                    None => (Vec::new(), None),
                }
            };
            out.push(OwnChecks { module: md.path.clone(), configuration: conf.clone(), what: dep.clone(), ids, from });
        }
    }
    out
}

/// The issue ids a lint check project's Kotlin sources create: the `id = "…"` argument of an
/// `Issue.create(…)`, or its first string. A reading of the text, for the inventory only.
pub fn source_issue_ids(dir: &Path) -> Vec<String> {
    let mut files = Vec::new();
    collect_kt(&dir.join("src"), &mut files, 0);
    let mut ids: Vec<String> = Vec::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else { continue };
        let mut rest = text.as_str();
        while let Some(at) = rest.find("Issue.create(") {
            let call = &rest[at + "Issue.create(".len()..];
            // The arguments: up to the parenthesis that closes the call (strings with parentheses
            // in them are rare enough in an issue's first lines).
            let mut depth = 0i32;
            let end = call
                .char_indices()
                .find(|&(_, c)| {
                    match c {
                        '(' => depth += 1,
                        ')' => depth -= 1,
                        _ => {}
                    }
                    depth < 0
                })
                .map_or(call.len(), |(i, _)| i);
            let window = &call[..end];
            let named = window.find("id = \"").map(|i| &window[i + "id = \"".len()..]);
            let first = window.find('"').map(|i| &window[i + 1..]);
            if let Some(id) = named.or(first).and_then(|s| s.split('"').next()) {
                if !id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') && !ids.iter().any(|x| x == id) {
                    ids.push(id.to_string());
                }
            }
            rest = call;
        }
    }
    ids.sort();
    ids
}

fn collect_kt(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    if depth > 24 {
        return;
    }
    for e in rd.flatten() {
        let p = e.path();
        match e.file_type() {
            Ok(t) if t.is_dir() => collect_kt(&p, out, depth + 1),
            Ok(_) if p.extension().is_some_and(|x| x == "kt") => out.push(p),
            _ => {}
        }
    }
}

/// The note `check` prints once when the build adds lint checks of its own.
pub fn own_checks_note(own: &[OwnChecks]) -> Option<String> {
    if own.is_empty() {
        return None;
    }
    let mut seen: Vec<(&str, usize)> = Vec::new();
    for o in own {
        if !seen.iter().any(|(w, _)| *w == o.what) {
            seen.push((&o.what, o.ids.len()));
        }
    }
    let list: Vec<String> = seen.iter().map(|(w, n)| if *n == 0 { w.to_string() } else { format!("{w} ({n} issues)") }).collect();
    Some(format!(
        "the build adds lint checks of its own (lintChecks/lintPublish: {}); greenlight does not run them, so their issues are reported only through `[import] lint` (`greenlight model --lint-jars` lists their ids)",
        list.join(", ")
    ))
}

/// Drop a library check's finding in a module none of whose lint.jars has the issue: lint does
/// not run it there. Only where the model says which lint.jars the module has; other findings
/// pass through.
pub fn gate(cfg: &Config, files: &[SourceFile], metas: &[&'static RuleMeta], findings: Vec<Finding>) -> Vec<Finding> {
    let Some(model) = cfg.model.as_deref() else { return findings };
    if !model.modules.iter().any(|m| m.lint_jars.is_some()) {
        return findings;
    }
    let library = library_issue_ids();
    let mut jars = Jars::default();
    // Per (module, issue): whether one of the module's lint.jars has the issue.
    let mut has: HashMap<(*const Module, &'static str), bool> = HashMap::new();
    findings
        .into_iter()
        .filter(|f| {
            let meta = metas[f.rule as usize];
            if meta.origin != Origin::Lint || !library.contains(meta.id) {
                return true;
            }
            let Some(md) = model.module_for_file(&files[f.file as usize].rel) else { return true };
            let Some(ids) = &md.lint_jars else { return true };
            *has.entry((md as *const Module, meta.id)).or_insert_with(|| {
                ids.iter().any(|&i| model.lint_jars.get(i).and_then(|a| jars.get(&a.path)).is_none_or(|j| j.names.contains(meta.id) || meta.aliases.iter().any(|a| j.names.contains(*a))))
            })
        })
        .collect()
}

/// `greenlight model --lint-jars`: each library lint.jar of the model, its registries and what
/// greenlight covers of its issues; then the project's own lint checks.
pub fn print_inventory(model: &Model, root: &Path) -> String {
    let coverage = lint_coverage();
    let mut jars = Jars::default();
    let mut out = String::new();
    for art in &model.lint_jars {
        let regs = crate::model::lint_jar_registries(&art.path);
        if regs.is_empty() {
            out.push_str(&format!("{}\t{}\n", art.coordinates, art.path.display()));
        } else {
            out.push_str(&format!("{}\t{}\t{}\n", art.coordinates, regs.join(","), art.path.display()));
        }
        match jars.get(&art.path) {
            Some(j) if !j.issues.is_empty() => {
                for line in coverage_lines(&j.issues, &coverage) {
                    out.push_str(&format!("  {line}\n"));
                }
            }
            Some(_) => out.push_str("  no issue ids found in its classes\n"),
            None => out.push_str("  not readable\n"),
        }
    }
    let own = own_checks(model, root, &mut jars);
    if !own.is_empty() {
        out.push_str("\nLint checks the build adds itself (greenlight does not run them; `[import] lint` takes their findings):\n");
        for o in &own {
            out.push_str(&format!("{}\t{}\t{}", o.module, o.configuration, o.what));
            if let Some(from) = &o.from {
                out.push_str(&format!("\t{from}"));
            }
            out.push('\n');
            if o.ids.is_empty() {
                out.push_str("  no issue ids found\n");
            } else {
                for line in coverage_lines(&o.ids, &coverage) {
                    out.push_str(&format!("  {line}\n"));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_checks_are_modules_and_lints_own_are_not_among_them() {
        let modules: Vec<&str> = crate::rules::lint::modules().into_iter().map(|(m, _, _)| m).collect();
        for m in LIBRARY_CHECKS {
            assert!(modules.contains(m), "{m} is no lint check module");
        }
        let ids = library_issue_ids();
        for id in ["NonObservableLocale", "ModifierParameter", "UnrememberedMutableState", "TimberArgCount", "InvalidSetHasFixedSize"] {
            assert!(ids.contains(id), "{id}");
        }
        for id in ["NewApi", "HardcodedText", "MissingPermission", "UnusedResources"] {
            assert!(!ids.contains(id), "{id}");
        }
    }

    #[test]
    fn coverage_groups_ids() {
        let cov = lint_coverage();
        assert_eq!(cov.get("HardcodedText"), Some(&Coverage::Ported));
        assert_eq!(cov.get("TestManifestGradleConfiguration"), Some(&Coverage::NotPorted));
        let lines = coverage_lines(&["HardcodedText".into(), "NoSuchIssueAnywhere".into()], &cov);
        assert_eq!(lines, vec!["ported 1: HardcodedText".to_string(), "not ported 1: NoSuchIssueAnywhere".to_string()]);
    }

    #[test]
    fn issue_ids_are_read_from_a_lint_projects_sources() {
        let dir = std::env::temp_dir().join(format!("greenlight-lint-src-{}", std::process::id()));
        let src = dir.join("src/main/java/x");
        std::fs::create_dir_all(&src).unwrap();
        std::fs::write(
            src.join("A.kt"),
            "val A = Issue.create(\n    id = \"NamedId\",\n    briefDescription = \"x y\",\n)\nval B = Issue.create(\"PlainId\", \"brief\", \"more\")\nval C = Issue.create(id = \"Bad Id\")\n",
        )
        .unwrap();
        assert_eq!(source_issue_ids(&dir), vec!["NamedId".to_string(), "PlainId".to_string()]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
