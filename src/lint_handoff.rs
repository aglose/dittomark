//! The lint hand-off: the lint issues greenlight checks itself under this configuration, as a
//! skip list for the Gradle lint run of a second CI job (`greenlight rules --lint-handoff`).
//!
//! It is a skip list, not a `checkOnly` list: lint keeps its own defaults, the project's
//! `lint.xml` and `lint { }` for everything else, the project's own lint checks included. What
//! real lint does with it was measured (docs/TWO-TIER-CI-PLAN.md, WP3; AGP 8.13 to 9.6):
//!
//! - A `disable` from an init script beats `lint.xml`, `lintConfig`, `checkOnly` and `enable`
//!   for that id, and leaves every other id's severity as it was.
//! - An id the module's lint does not know (a library's check whose `lint.jar` the module does not
//!   have) makes lint report `UnknownIssueId` at the module's build file. So the checks of the
//!   libraries' lint.jars are skipped only in the modules the model says have them, as greenlight
//!   reports them only there (`lintjars::gate`), and stay with lint when no model says.
//! - `androidComponents.finalizeDsl` runs after the module's own `android { lint { } }` and
//!   survives a `disable.clear()` there; `afterEvaluate` is too late on AGP 9.6.
//!   `gradle.lifecycle.beforeProject` works under Isolated Projects.
//!
//! An id stays with lint whenever greenlight would not report it everywhere lint would: a check
//! that is off, one that needs types when they are off or there are no libraries to read (no
//! model, no `--classpath`), one held in modules whose model is out of date, and the minSdk checks
//! while minSdk is not known.

use crate::engine::{Engine, MIN_SDK_CHECKS};
use crate::rules::{Origin, RuleMeta};
use std::collections::BTreeMap;

/// What `--lint-handoff` prints.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    /// A Gradle init script (`./gradlew lintDebug -I FILE`), the default.
    InitScript,
    /// An `android { lint { } }` block to paste into a module's `build.gradle.kts`.
    GradleKts,
    /// The ids skipped in every module, one per line.
    Ids,
}

impl Format {
    /// `--format`'s value; `lint-xml` is refused with the reason.
    pub fn parse(s: &str) -> Result<Format, String> {
        match s {
            "init-script" => Ok(Format::InitScript),
            "gradle-kts" => Ok(Format::GradleKts),
            "ids" => Ok(Format::Ids),
            "lint-xml" => Err("--lint-handoff --format lint-xml is not offered: lint.xml settings beat the lint { } block, and a lint.xml set as lintConfig takes the place of the project's own; use init-script or gradle-kts".into()),
            _ => Err(format!("--lint-handoff takes --format init-script, gradle-kts or ids, not `{s}`")),
        }
    }
}

/// `--keep-typed`, `--keep ID,...`.
#[derive(Default, Clone, Debug)]
pub struct Options {
    /// Leave the checks that need types in the lint run: its report fills the places they are
    /// silent (`docs/KNOWN-GAPS.md`).
    pub keep_typed: bool,
    /// Leave these ids in the lint run.
    pub keep: Vec<String>,
}

/// The skip list.
#[derive(Default, Debug, PartialEq)]
pub struct Handoff {
    /// Skipped in every module, sorted.
    pub ids: Vec<&'static str>,
    /// Per Gradle project path: the checks of the libraries' lint.jars skipped there too.
    pub by_module: Vec<(String, Vec<&'static str>)>,
    /// What stays with lint and why, for the output's comments.
    pub notes: Vec<String>,
}

/// The lint issues `check` runs under the engine's configuration, as a skip list.
pub fn plan(engine: &Engine, opts: &Options) -> Handoff {
    let cfg = &engine.cfg;
    // Whether a rule needs types: a part in the second pass, or the libraries read outside it
    // (as `baseline --import` counts them).
    let mut typed = engine.registry.typed();
    let mut at = engine.registry.kt.len();
    for c in &engine.registry.checks {
        let n = c.issues().len();
        if c.reads_classpath() {
            typed[at..at + n].iter_mut().for_each(|t| *t = true);
        }
        at += n;
    }
    let library = crate::lintjars::library_issue_ids();
    let min_sdk_unknown = !cfg.min_sdk_known && cfg.model.as_deref().is_none_or(|m| m.modules.iter().any(|md| md.kind.is_some() && md.min_sdk.is_none()));
    let mut core: BTreeMap<&'static str, ()> = BTreeMap::new();
    let mut lib: BTreeMap<&'static str, &'static RuleMeta> = BTreeMap::new();
    let (mut kept, mut kept_typed, mut stale, mut min_sdk) = (Vec::new(), 0usize, 0usize, Vec::new());
    // Without the libraries the checks that need types find less (`CommitPrefEdits` misses
    // `getSharedPreferences(..).edit()`): they stay with lint, as with --keep-typed.
    let no_libraries = cfg.classpath.is_empty() && cfg.model.is_none();
    for (i, &m) in engine.metas.iter().enumerate() {
        if m.origin != Origin::Lint || !engine.states[i].active {
            continue;
        }
        let t = typed.get(i).copied().unwrap_or(false);
        if t && !cfg.types_enabled {
            // A check reading the libraries outside the second pass stays on without types when
            // there is no classpath to drop; it is no less typed.
        } else if opts.keep.iter().any(|k| k == m.id) {
            kept.push(m.id);
        } else if t && (opts.keep_typed || no_libraries) {
            kept_typed += 1;
        } else if engine.stale_held_rule(i) {
            stale += 1;
        } else if min_sdk_unknown && MIN_SDK_CHECKS.contains(&m.id) {
            min_sdk.push(m.id);
        } else if library.contains(m.id) {
            lib.insert(m.id, m);
        } else {
            core.insert(m.id, ());
        }
    }
    let mut notes = Vec::new();
    if !cfg.types_enabled {
        notes.push("Types are off (--no-types or [types] enabled = false): the checks that need them stay with lint.".into());
    } else if opts.keep_typed {
        notes.push(format!("--keep-typed: the {kept_typed} active checks that need types stay with lint too."));
    } else if kept_typed > 0 {
        notes.push(format!("No .greenlight/model and no --classpath: the {kept_typed} active checks that need the libraries' types find less without them, so they stay with lint. Run `greenlight model` to hand them off too."));
    }
    let unknown: Vec<&str> = opts.keep.iter().map(String::as_str).filter(|k| !kept.contains(k)).collect();
    if !kept.is_empty() {
        notes.push(format!("--keep: {} stay with lint.", kept.join(", ")));
    }
    if !unknown.is_empty() {
        notes.push(format!("--keep: {} not active in greenlight here, so with lint anyway.", unknown.join(", ")));
    }
    if stale > 0 {
        notes.push(format!("The model is out of date for some modules: {stale} checks held there stay with lint. Run `greenlight model`."));
    }
    if !min_sdk.is_empty() {
        notes.push(format!("minSdk is not known for every Android module (from [lint] min-sdk or the model): {} stay with lint.", min_sdk.join(", ")));
    }
    if !cfg.lint_include.is_empty() || !cfg.lint_exclude.is_empty() || !cfg.include.is_empty() || !cfg.exclude.is_empty() {
        notes.push("greenlight.toml or the command line narrows the files greenlight checks (include / exclude): lint skips these issues in the files left out too.".into());
    }
    let mut by_module = Vec::new();
    let model = cfg.model.as_deref().filter(|m| m.modules.iter().any(|md| md.lint_jars.is_some()));
    match model {
        None if !lib.is_empty() => notes.push(format!(
            "{} checks of libraries' lint.jars stay with lint: no model says which modules have those lint.jars, and lint reports UnknownIssueId for an id it does not know. Run `greenlight model`.",
            lib.len()
        )),
        None => {}
        Some(model) => {
            let mut jars = crate::lintjars::Jars::default();
            let mut unknown = 0;
            for md in &model.modules {
                let Some(ids) = &md.lint_jars else {
                    unknown += 1;
                    continue;
                };
                // As `lintjars::gate` keeps a finding: a lint.jar of the module has the id (or one
                // that cannot be read).
                let have: Vec<&'static str> = lib
                    .iter()
                    .filter(|(id, m)| ids.iter().any(|&j| model.lint_jars.get(j).and_then(|a| jars.get(&a.path)).is_none_or(|jar| jar.names.contains(**id) || m.aliases.iter().any(|a| jar.names.contains(*a)))))
                    .map(|(id, _)| *id)
                    .collect();
                if !have.is_empty() {
                    by_module.push((md.path.clone(), have));
                }
            }
            if unknown > 0 && !lib.is_empty() {
                notes.push(format!("The model does not say which lint.jars {unknown} modules have: the checks of libraries' lint.jars stay with lint there."));
            }
        }
    }
    by_module.sort();
    Handoff { ids: core.into_keys().collect(), by_module, notes }
}

/// Where lint writes a module's XML report for `lintDebug`.
const REPORT: &str = "build/reports/lint-results-debug.xml";

/// The comment the init script and the Gradle snippet open with, one line each.
fn preamble(h: &Handoff, format: Format) -> Vec<String> {
    let per_module = h.by_module.iter().map(|(_, ids)| ids.len()).sum::<usize>();
    let (flag, run) = match format {
        Format::InitScript => ("init-script", "./gradlew lintDebug -I greenlight-lint.init.gradle"),
        _ => ("gradle-kts", "./gradlew lintDebug"),
    };
    let what = if per_module > 0 {
        format!("{} ids, and {per_module} checks of libraries' lint.jars in the modules that have them", h.ids.len())
    } else {
        format!("{} ids", h.ids.len())
    };
    let mut paras = vec![
        format!("greenlight {} lint hand-off: `greenlight rules --lint-handoff --format {flag}`.", env!("CARGO_PKG_VERSION")),
        format!(
            "Disables the lint issues greenlight checks itself under this configuration ({what}), so lint runs only the others, as the project's lint.xml and lint {{ }} decide. Sets abortOnError = false: greenlight gates the report. A lint baseline the build sets stays in effect (AGP cannot unset it): take it over with `greenlight baseline --import lint-baseline.xml` and remove it from the build."
        ),
        format!("  {run}"),
        format!("Each Android module writes {REPORT} (a com.android.lint module build/reports/lint-results.xml), with absolute paths. Read them back in the same job:"),
        format!("  greenlight check . --imported-only --require-imports --import-lint '**/{REPORT}'"),
        "or name each one in greenlight.toml:".into(),
        format!("  [import]\n  lint = [\"app/{REPORT}\"]\n  required = true"),
        "The ids are lint 9.6's. A lint that does not know one reports UnknownIssueId (a warning) at the module's build file.".into(),
    ];
    paras.extend(h.notes.iter().map(|n| format!("Note: {n}")));
    let mut l = Vec::new();
    for (i, p) in paras.iter().enumerate() {
        if i > 0 {
            l.push(String::new());
        }
        if p.starts_with("  ") {
            l.extend(p.lines().map(str::to_string));
        } else {
            wrap(p, 96, &mut l);
        }
    }
    l
}

/// `text` in lines of at most `width` columns, broken at spaces.
fn wrap(text: &str, width: usize, out: &mut Vec<String>) {
    let mut line = String::new();
    for word in text.split(' ') {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    out.push(line);
}

fn groovy(s: &str) -> String {
    format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
}

fn kotlin(s: &str) -> String {
    format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\"").replace('$', "\\$"))
}

/// The hand-off in `format`.
pub fn render(h: &Handoff, format: Format) -> String {
    let mut out = String::new();
    match format {
        Format::Ids => {
            for id in &h.ids {
                out.push_str(id);
                out.push('\n');
            }
        }
        Format::InitScript => {
            for l in preamble(h, format) {
                out.push_str(if l.is_empty() { "//" } else { "// " });
                out.push_str(&l);
                out.push('\n');
            }
            out.push_str("\ndef greenlightSkip = [\n");
            for id in &h.ids {
                out.push_str(&format!("    {},\n", groovy(id)));
            }
            out.push_str("]\n// Per Gradle project: the checks of libraries' lint.jars greenlight checks there.\n");
            if h.by_module.is_empty() {
                out.push_str("def greenlightSkipIn = [:]\n");
            } else {
                out.push_str("def greenlightSkipIn = [\n");
                for (path, ids) in &h.by_module {
                    let ids: Vec<String> = ids.iter().map(|i| groovy(i)).collect();
                    out.push_str(&format!("    {}: [{}],\n", groovy(path), ids.join(", ")));
                }
                out.push_str("]\n");
            }
            out.push_str(INIT_BODY);
        }
        Format::GradleKts => {
            for l in preamble(h, format) {
                out.push_str(if l.is_empty() { "//" } else { "// " });
                out.push_str(&l);
                out.push('\n');
            }
            out.push_str("//\n// In each Android module's build.gradle.kts (a com.android.lint module: the lint { } block alone).\n");
            out.push_str("// A module that gets its lint options from a convention plugin needs them there instead.\n");
            for (path, ids) in &h.by_module {
                let ids: Vec<String> = ids.iter().map(|i| kotlin(i)).collect();
                out.push_str(&format!("// In {path} also: disable += listOf({})\n", ids.join(", ")));
            }
            out.push_str("android {\n    lint {\n        disable += listOf(\n");
            for id in &h.ids {
                out.push_str(&format!("            {},\n", kotlin(id)));
            }
            out.push_str("        )\n        abortOnError = false\n    }\n}\n");
        }
    }
    out
}

/// The init script after its lists: the hooks as measured (docs/TWO-TIER-CI-PLAN.md, WP3).
const INIT_BODY: &str = "\
def greenlightLint = { Project p ->
    def ids = greenlightSkip + (greenlightSkipIn[p.path] ?: [])
    // Android modules: finalizeDsl runs after the module's own android { lint { } }, and survives
    // a disable.clear() there (afterEvaluate is too late on AGP 9).
    ['com.android.application', 'com.android.library', 'com.android.dynamic-feature', 'com.android.test'].each { plugin ->
        p.plugins.withId(plugin) {
            p.extensions.getByName('androidComponents').finalizeDsl { dsl ->
                dsl.lint.disable.addAll(ids)
                dsl.lint.abortOnError = false
            }
        }
    }
    // JVM modules with the com.android.lint plugin: no androidComponents; the extension is lint.
    p.plugins.withId('com.android.lint') {
        p.afterEvaluate {
            def options = p.extensions.getByName('lint')
            options.disable.addAll(ids)
            options.abortOnError = false
        }
    }
}
// Gradle 8.8+: beforeProject touches only the project it runs for, as Isolated Projects requires.
if (gradle.metaClass.respondsTo(gradle, 'getLifecycle') || gradle.hasProperty('lifecycle')) {
    gradle.lifecycle.beforeProject(greenlightLint)
} else {
    gradle.allprojects(greenlightLint)
}
";

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Handoff {
        Handoff {
            ids: vec!["DefaultLocale", "HardcodedText"],
            by_module: vec![(":app".into(), vec!["ModifierNodeInspectableProperties"])],
            notes: vec!["--keep: NewApi stay with lint.".into()],
        }
    }

    #[test]
    fn ids_are_one_per_line() {
        assert_eq!(render(&sample(), Format::Ids), "DefaultLocale\nHardcodedText\n");
        assert_eq!(render(&Handoff::default(), Format::Ids), "");
    }

    #[test]
    fn the_init_script_lists_the_ids_and_the_modules_library_checks() {
        let s = render(&sample(), Format::InitScript);
        assert!(s.contains("def greenlightSkip = [\n    'DefaultLocale',\n    'HardcodedText',\n]\n"), "{s}");
        assert!(s.contains("def greenlightSkipIn = [\n    ':app': ['ModifierNodeInspectableProperties'],\n]\n"), "{s}");
        assert!(s.contains("// Disables the lint issues greenlight checks itself under this configuration (2 ids, and 1 checks\n// of libraries' lint.jars in the modules that have them), so lint runs only the others, as the\n"), "{s}");
        assert!(s.contains("// Note: --keep: NewApi stay with lint.\n"), "{s}");
        assert!(s.ends_with(INIT_BODY));
        let empty = render(&Handoff::default(), Format::InitScript);
        assert!(empty.contains("def greenlightSkip = [\n]\n") && empty.contains("def greenlightSkipIn = [:]\n"), "{empty}");
    }

    #[test]
    fn the_gradle_snippet_names_the_modules_library_checks_in_a_comment() {
        let s = render(&sample(), Format::GradleKts);
        assert!(s.contains("// In :app also: disable += listOf(\"ModifierNodeInspectableProperties\")\n"), "{s}");
        assert!(s.ends_with("android {\n    lint {\n        disable += listOf(\n            \"DefaultLocale\",\n            \"HardcodedText\",\n        )\n        abortOnError = false\n    }\n}\n"), "{s}");
    }

    /// A model whose `:app` has a lint.jar (unreadable, so taken to have every id, as
    /// `lintjars::gate` takes it) and whose `:lib` has none.
    fn engine(root: &std::path::Path, only: &[&str], jars: bool) -> Engine {
        use crate::model::{Artifact, Model, Module};
        let mut cfg = crate::config::Config::new(root.to_path_buf());
        cfg.only = only.iter().map(|s| s.to_string()).collect();
        let module = |path: &str, lint_jars: Option<Vec<usize>>| Module { path: path.into(), dir: path[1..].into(), kind: Some("lib".into()), min_sdk: Some(21), lint_jars, ..Default::default() };
        let model = Model {
            lint_jars: vec![Artifact { coordinates: "a:b:1".into(), path: root.join("lint.jar") }],
            modules: vec![module(":app", jars.then(|| vec![0])), module(":lib", jars.then(Vec::new))],
            ..Default::default()
        };
        cfg.model = Some(std::sync::Arc::new(model));
        Engine::new(cfg)
    }

    #[test]
    fn library_checks_are_skipped_only_where_the_model_has_their_lint_jar() {
        let root = std::env::temp_dir().join(format!("greenlight-lint-handoff-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut library: Vec<&str> = crate::lintjars::library_issue_ids().into_iter().collect();
        library.sort_unstable();
        let lib_id = library[0];
        let h = plan(&engine(&root, &["DefaultLocale", lib_id], true), &Options::default());
        assert_eq!(h.ids, ["DefaultLocale"]);
        assert_eq!(h.by_module, [(":app".to_string(), vec![lib_id])]);
        assert!(h.notes.is_empty(), "{:?}", h.notes);
        // No module's lint.jars known: the library check stays with lint everywhere.
        let h = plan(&engine(&root, &["DefaultLocale", lib_id], false), &Options::default());
        assert_eq!(h.ids, ["DefaultLocale"]);
        assert!(h.by_module.is_empty());
        assert!(h.notes[0].starts_with("1 checks of libraries' lint.jars stay with lint"), "{:?}", h.notes);
        // --keep wins over the model.
        let h = plan(&engine(&root, &["DefaultLocale", lib_id], true), &Options { keep: vec![lib_id.to_string()], ..Default::default() });
        assert!(h.by_module.is_empty());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn lint_xml_is_refused_with_the_reason() {
        assert!(Format::parse("lint-xml").unwrap_err().contains("lintConfig"));
        assert_eq!(Format::parse("ids"), Ok(Format::Ids));
        assert!(Format::parse("yaml").is_err());
    }
}
