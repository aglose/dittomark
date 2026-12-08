//! Whether a repository runs detekt with type resolution, for `init`'s `[detekt] type-resolution`.
//!
//! detekt's Gradle plugin runs with type resolution in each compilation's and each Android
//! variant's task (`detektMain`, `detektTest`, `detektDebug`, detekt 2.0's KMP `detektMainJvm`,
//! 1.23's `detektJvmMain`), and in any Detekt task the build gives a classpath; plain `detekt`,
//! detekt 2.0's `detekt<SourceSet>SourceSet` and 1.23's tasks of non-JVM KMP targets
//! (`detektMetadataMain`, `detektJsMain`) run without, and so never run the rules detekt marks as
//! needing it. Which of them the build runs is up to its CI, hooks and scripts (and the tasks its
//! own tasks depend on): those are read, as text.
//!
//! What is read: every CI configuration, hook and script file in the hidden directories CI keeps
//! them in (`.github` — workflows, composite actions, scripts —, `.gitlab`, `.circleci`, `.husky`,
//! …), CI and task-runner files by name anywhere (`.gitlab-ci.yml` and the files it includes
//! locally, `.travis.yml`, `Jenkinsfile*`, `Fastfile`, `Makefile`, `justfile`, `Taskfile.yml`,
//! `lefthook.yml`, …), shell scripts (`*.sh`, or a shebang), and the build: its scripts and its
//! build logic's sources (`buildSrc`, `build-logic`, included builds), comments left out.
//!
//! In CI's files a task counts where it is run, not where it is only named (a step's `name:`, an
//! `echo`, `-x detektMain`); in the build, where a task depends on it (`dependsOn`, `finalizedBy`).

use std::path::Path;

/// Hidden directories CI's configuration, git hooks and their scripts are kept in (`walk` skips
/// hidden directories).
const CI_DIRS: &[&str] = &[".github", ".gitlab", ".circleci", ".buildkite", ".gitea", ".forgejo", ".woodpecker", ".teamcity", ".bitrise", ".azure-pipelines", ".azuredevops", ".ci", ".husky", ".githooks", ".git-hooks", ".hooks"];
/// CI configuration and task-runner files, by name, wherever they are.
const CI_FILES: &[&str] = &[
    ".gitlab-ci.yml", ".travis.yml", ".drone.yml", ".woodpecker.yml", ".woodpecker.yaml", "bitbucket-pipelines.yml", "bitrise.yml", "azure-pipelines.yml", "appveyor.yml", ".appveyor.yml",
    "codemagic.yaml", "codemagic.yml", "cloudbuild.yaml", "cloudbuild.yml", "Fastfile", "Makefile", "makefile", "GNUmakefile", "justfile", "Justfile", ".justfile", "Taskfile.yml", "Taskfile.yaml",
    "taskfile.yml", "taskfile.yaml", "lefthook.yml", "lefthook.yaml", ".lefthook.yml", ".lefthook.yaml", ".pre-commit-config.yaml",
];
/// The extensions of configuration and script files in `CI_DIRS` (besides files without one, as
/// git hooks are): not documentation (`.md`), templates or data.
const CI_EXTENSIONS: &[&str] = &["yml", "yaml", "sh", "bash", "zsh", "groovy", "kts", "kt", "gradle", "jenkinsfile", "Jenkinsfile"];
/// The beginnings of detekt's Gradle tasks (and configurations) that do not run detekt: baselines,
/// reports, its configuration.
const DETEKT_OTHER: &[&str] = &["Baseline", "Create", "Generate", "Report", "Plugins", "Formatting", "Config"];
/// detekt 1.23's Kotlin Multiplatform targets that are not JVM ones: their tasks
/// (`detekt<Target><Compilation>`) get no classpath. (detekt 2.0 gives them only `…SourceSet` tasks.)
const NON_JVM_TARGETS: &[&str] = &["Metadata", "Js", "Wasm", "Ios", "Macos", "Linux", "Mingw", "Tvos", "Watchos", "AndroidNative", "Native"];
/// The most of a block or an argument list that is looked into.
const SPAN_LIMIT: usize = 64 * 1024;
/// Directories never looked into.
const SKIP: &[&str] = &["build", "node_modules", "Pods", "DerivedData", "out", "target", ".gradle", ".git", ".idea", ".kotlin"];

/// A Detekt task the build registers (`defined`) or configures by name (`named("detektMain")`,
/// `tasks.detekt { }`; `""` for `withType`, every one), whether its block gives it a classpath, and
/// the file.
#[derive(Debug, PartialEq)]
struct Task {
    name: String,
    defined: bool,
    typed: bool,
    file: String,
}

/// What the build declares that names its tasks: its Detekt tasks, Android build types and
/// flavors, and Kotlin JVM and Android targets.
struct Build {
    tasks: Vec<Task>,
    /// Android build types and flavors, and JVM source sets: names of compilations and variants.
    variants: Vec<String>,
    /// Kotlin JVM and Android targets, and the other targets, by name.
    targets: Vec<String>,
    other_targets: Vec<String>,
}

/// The build's scripts (`walk` lists them, with their `//` comments blanked) and its build
/// logic's sources (`.kt`, `.kts`, `.gradle` under `logic_dirs`, its directories), each with
/// its comments blanked.
pub(super) fn build_texts(root: &Path, scripts: &[(&String, String)], logic_dirs: &[String]) -> Vec<(String, String)> {
    let mut build_texts: Vec<(String, String)> = scripts.iter().map(|(f, text)| (f.to_string(), strip_code_comments(text))).collect();
    let mut logic = Vec::new();
    for d in logic_dirs {
        walk_all(&root.join(d), d, 0, &mut logic);
    }
    logic.sort();
    logic.dedup();
    for f in logic {
        if (f.ends_with(".kt") || f.ends_with(".kts") || f.ends_with(".gradle")) && !f.chars().any(char::is_control) && !build_texts.iter().any(|(b, _)| *b == f) {
            if let Some(text) = read_lossy(&root.join(&f)) {
                build_texts.push((f, strip_code_comments(&text)));
            }
        }
    }
    build_texts
}

/// What runs detekt with type resolution (`runs :app:detektMain`, `gives every Detekt task a
/// classpath`), and the file that says so. `build_texts` are the build's scripts and its build
/// logic's sources, as `build_texts` gives them, `detekt_major` the
/// detekt release's major version, when known (2.0 reads a Detekt task's `libraries`, and ignores
/// its deprecated `classpath`; 1.x has only `classpath`).
pub(super) fn typed_detekt_task(root: &Path, files: &[String], build_texts: &[(String, String)], detekt_major: Option<u32>) -> Option<(String, String)> {
    let keys: &[&str] = match detekt_major {
        Some(1) => &["classpath"],
        Some(_) => &["libraries"],
        None => &["classpath", "libraries"],
    };
    let build = Build::read(build_texts, keys);
    // `withType<Detekt> { classpath… }`, or plain `detekt` given one: every run of detekt is typed.
    if let Some(t) = build.tasks.iter().find(|t| t.typed && (t.name.is_empty() || t.name == "detekt")) {
        let what = if t.name.is_empty() { "gives every Detekt task a classpath" } else { "gives detekt a classpath" };
        return Some((what.to_string(), t.file.clone()));
    }

    for (f, text) in ci_files(root, files) {
        let name = f.rsplit('/').next().unwrap_or(&f);
        let yaml = name.ends_with(".yml") || name.ends_with(".yaml");
        let groovy = name.starts_with("Jenkinsfile") || name.ends_with(".jenkinsfile") || name.ends_with(".Jenkinsfile") || name.ends_with(".groovy") || name.ends_with(".kts") || name.ends_with(".kt");
        let stripped = if groovy { strip_slash_comments(&text) } else { strip_hash_comments(&text) };
        // A matrix may hold the task under `name:` (`run: ./gradlew ${{ matrix.name }}`).
        let labels = yaml && !(text.contains("matrix.name") || (text.contains("matrix.") && (text.contains(".name }}") || text.contains(".name}}"))));
        for line in mask_heredocs(&stripped).lines().filter(|l| !labels || !is_yaml_label(l)) {
            let line = mask_echo(line);
            if let Some((written, _)) = detekt_tasks_in(&line).into_iter().find(|(_, name)| build.is_typed(name)) {
                return Some((format!("runs {written}"), f));
            }
            // detekt's command line given the libraries.
            if (line.contains("detekt-cli") || line.split_whitespace().any(|w| w == "detekt")) && (line.contains("--classpath") || line.contains(" -cp ")) {
                return Some(("runs detekt's command line with a classpath".to_string(), f));
            }
        }
    }

    // What the build's own tasks depend on (`check`'s `dependsOn("detektMain")`).
    for (f, text) in build_texts {
        for span in dependency_spans(text) {
            if let Some((written, _)) = detekt_tasks_in(span).into_iter().find(|(_, name)| build.is_typed(name)) {
                return Some((format!("makes a task depend on {written}"), f.clone()));
            }
            if span.contains("withType") && has_word(span, "Detekt") {
                return Some(("makes a task depend on every Detekt task".to_string(), f.clone()));
            }
        }
    }
    None
}

/// CI's configuration, hooks, scripts and task runners: each file and its text.
fn ci_files(root: &Path, files: &[String]) -> Vec<(String, String)> {
    let mut paths: Vec<String> = Vec::new();
    for d in CI_DIRS {
        walk_all(&root.join(d), d, 0, &mut paths);
    }
    paths.retain(|f| {
        let name = f.rsplit('/').next().unwrap_or(f);
        match name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() => CI_EXTENSIONS.contains(&ext) || CI_FILES.contains(&name),
            _ => true, // no extension: a hook, a script
        }
    });
    paths.sort();
    let is_ci = |name: &str| CI_FILES.contains(&name) || name.starts_with("Jenkinsfile") || name.ends_with(".jenkinsfile") || name.ends_with(".Jenkinsfile") || name.starts_with(".lintstagedrc") || name.starts_with("lint-staged.config");
    let mut npm = Vec::new();
    for f in files {
        let name = f.rsplit('/').next().unwrap_or(f);
        let script = name.ends_with(".sh") || name.ends_with(".bash") || (!name.contains('.') && read_lossy(&root.join(f)).is_some_and(|t| t.starts_with("#!")));
        if is_ci(name) || script {
            paths.push(f.clone());
        } else if name == "package.json" {
            npm.push(f.clone());
        }
    }
    let mut out: Vec<(String, String)> = Vec::new();
    let mut included: Vec<String> = Vec::new();
    let mut i = 0;
    while i < paths.len() {
        let f = paths[i].clone();
        i += 1;
        if f.chars().any(char::is_control) || out.iter().any(|(o, _)| *o == f) {
            continue;
        }
        let Some(text) = read_lossy(&root.join(&f)) else { continue };
        // In .github, workflows, actions and scripts: not issue forms, templates or settings.
        let name = f.rsplit('/').next().unwrap_or(&f);
        let script = name.ends_with(".sh") || name.ends_with(".bash") || name.ends_with(".zsh") || text.starts_with("#!");
        if f.starts_with(".github/") && !f.starts_with(".github/workflows/") && !f.starts_with(".github/actions/") && !script {
            continue;
        }
        // GitLab's local includes (`- local: ci/x.yml`, `include: [a.yml, b.yml]`), wherever they are.
        if f.ends_with(".gitlab-ci.yml") || f.starts_with(".gitlab/") || included.contains(&f) {
            for line in text.lines() {
                let line = line.trim().trim_start_matches("- ").trim_start_matches("include:").trim().trim_start_matches("local:").trim();
                for item in line.trim_start_matches('[').trim_end_matches(']').split(',') {
                    let item = item.trim().trim_start_matches("local:").trim().trim_matches(['"', '\'']).trim_start_matches('/');
                    if (item.ends_with(".yml") || item.ends_with(".yaml")) && !item.contains("..") && !item.contains("://") && root.join(item).is_file() {
                        paths.push(item.to_string());
                        included.push(item.to_string());
                    }
                }
            }
        }
        out.push((f, text));
    }
    // npm's scripts and lint-staged's commands.
    for f in npm {
        let Some(text) = read_lossy(&root.join(&f)) else { continue };
        let mut commands = String::new();
        for key in ["\"scripts\"", "\"lint-staged\""] {
            if let Some(i) = text.find(key) {
                if let Some(j) = text[i..].find('{') {
                    commands.push_str(balanced(&text[i + j..], b'{', b'}'));
                    commands.push('\n');
                }
            }
        }
        if !commands.is_empty() {
            out.push((f, commands));
        }
    }
    out
}

/// Whether `text` has `word` as a whole word (`Detekt`, not `DetektCreateBaselineTask`).
fn has_word(text: &str, word: &str) -> bool {
    let b = text.as_bytes();
    text.match_indices(word).any(|(i, _)| {
        let w = |c: Option<&u8>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_');
        !w(i.checked_sub(1).map(|j| &b[j])) && !w(b.get(i + word.len()))
    })
}

/// Shell (and YAML `run:`) text with the bodies of the here-documents `cat` prints blanked
/// (`cat <<EOF` … `EOF`): help text, not commands.
fn mask_heredocs(text: &str) -> String {
    let mut out = Vec::new();
    let mut end: Option<String> = None;
    for line in text.lines() {
        if let Some(word) = &end {
            if line.trim() == word {
                end = None;
            }
            out.push(String::new());
            continue;
        }
        if let Some(i) = line.find("<<") {
            if line[..i].split_whitespace().any(|w| w == "cat") {
                let word: String = line[i + 2..].trim_start_matches('-').trim_start().trim_start_matches(['\'', '"']).chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
                if !word.is_empty() {
                    end = Some(word);
                }
            }
        }
        out.push(line.to_string());
    }
    out.join("\n")
}

impl Build {
    /// `keys`: what gives a Detekt task its classpath (`classpath`, `libraries`).
    fn read(texts: &[(String, String)], keys: &[&str]) -> Build {
        let mut build = Build { tasks: Vec::new(), variants: Vec::new(), targets: vec!["jvm".to_string(), "android".to_string()], other_targets: Vec::new() };
        for (f, text) in texts {
            build.tasks.extend(detekt_tasks_declared(text, f, keys));
            build.variants.extend(declared_variants(text));
            let (jvm, other) = declared_targets(text);
            build.targets.extend(jvm);
            build.other_targets.extend(other);
        }
        // An aggregate the build registers (`tasks.register("detektFull") { … }`), not a Detekt
        // task itself: typed if its file names a typed detekt task, as Element X's `detektFull`
        // does through a helper (`dependOnDetektTasks("detektDebug", "detektDebugUnitTest")`).
        let mut aggregates = Vec::new();
        for (f, text) in texts {
            for name in aggregates_registered(text) {
                if build.tasks.iter().chain(&aggregates).any(|t| t.name == name) {
                    continue;
                }
                if task_literals(text).iter().any(|n| *n != name && build.is_typed(n)) {
                    aggregates.push(Task { name, defined: true, typed: true, file: f.clone() });
                }
            }
        }
        build.tasks.extend(aggregates);
        build
    }

    /// Whether the detekt task `name` (`detektMain`) runs with type resolution.
    fn is_typed(&self, name: &str) -> bool {
        // `"detekt${variant.name.capitalize()}"`: a variant's.
        if name == "detekt$" {
            return true;
        }
        // One the build registers: typed if it, or a block that configures it, gives it a classpath.
        if self.tasks.iter().any(|t| t.typed && t.name == name) {
            return true;
        }
        if self.tasks.iter().any(|t| t.defined && t.name == name) {
            return false;
        }
        let Some(rest) = name.strip_prefix("detekt") else { return false };
        if rest.is_empty() || DETEKT_OTHER.iter().any(|p| rest.starts_with(p)) || rest.ends_with("SourceSet") {
            return false;
        }
        let target_of = |t: &str| rest.strip_prefix(t).is_some_and(|r| r.starts_with(|c: char| c.is_ascii_uppercase() || c.is_ascii_digit()));
        if NON_JVM_TARGETS.iter().any(|t| target_of(t)) || self.other_targets.iter().any(|t| target_of(&capitalized(t))) {
            return false;
        }
        let words = camel_words(rest);
        words.iter().any(|w| ["Main", "Test", "Debug", "Release", "Fixtures"].contains(w))
            || self.variants.iter().any(|v| rest.contains(&capitalized(v)))
            // detekt 2.0's KMP compilations: `detekt<Compilation><Target>` (`detektDevDesktop`).
            || (words.len() > 1 && self.targets.iter().any(|t| rest.ends_with(&capitalized(t))))
    }
}

fn camel_words(s: &str) -> Vec<&str> {
    let mut words = Vec::new();
    let mut start = 0;
    for (i, c) in s.char_indices().skip(1) {
        if c.is_ascii_uppercase() {
            words.push(&s[start..i]);
            start = i;
        }
    }
    words.push(&s[start..]);
    words
}

fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_ascii_uppercase().to_string() + c.as_str()).unwrap_or_default()
}

/// The detekt tasks a line runs (`detektMain`, `:core:detektMain`, `tasks.detektMain`): each as
/// written (with its project path) and its name (`detekt$` for one a template names,
/// `"detekt${variant.name…}"`). Not a file or a package (`detekt.yml`, `detekt-cli`,
/// `io.gitlab.arturbosch.detekt`), nor one excluded (`-x detektMain`).
fn detekt_tasks_in(line: &str) -> Vec<(String, String)> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = line[from..].find("detekt") {
        let start = from + i;
        let after = start + "detekt".len();
        from = after;
        if start > 0 {
            let p = b[start - 1];
            if p.is_ascii_alphanumeric() || b"_-/\\".contains(&p) || (p == b'.' && !line[..start].ends_with("tasks.")) {
                continue;
            }
        }
        let end = after + b[after..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        let next = b.get(end).copied();
        let path = start - b[..start].iter().rev().take_while(|c| c.is_ascii_alphanumeric() || b":-_".contains(c)).count();
        let path = if b[path..start].starts_with(b":") { path } else { start };
        // A file (`detekt.yml`, `detekt-cli`, `detekt/`), unless a task path (`:detektMain/`, as
        // in `sed 's/$/:detektMain/'`).
        if (matches!(next, Some(b'.' | b'-')) || (next == Some(b'/') && path == start)) && !line[..start].ends_with("tasks.") {
            continue;
        }
        let template = next == Some(b'$') || (end == after && matches!(next, Some(b'"' | b'\'')) && line[end + 1..].trim_start().starts_with('+'));
        let before = line[..path].trim_end().trim_end_matches(['"', '\'']);
        if before.ends_with(" -x") || before.ends_with("--exclude-task") || before.ends_with("-x=") || before == "-x" {
            continue;
        }
        let name = if template { "detekt$".to_string() } else { line[start..end].to_string() };
        out.push((line[path..end].to_string(), name));
    }
    out
}

/// A YAML line that labels rather than runs: `name:`, `description:` and the like.
fn is_yaml_label(line: &str) -> bool {
    let key = line.trim_start().trim_start_matches("- ").trim_start();
    ["name:", "description:", "title:", "summary:", "displayName:", "label:", "desc:", "id:", "if:"].iter().any(|k| key.starts_with(k))
}

/// A line with what `echo` and `printf` print blanked, to the end of their command (`;`, `&&`,
/// `||`, `|` outside quotes): not what they write to a file or a variable (`>> $GITHUB_OUTPUT`,
/// `$(echo …)`), which may be run later.
fn mask_echo(line: &str) -> String {
    let b = line.as_bytes();
    let mut out = b.to_vec();
    let mut i = 0;
    while i < b.len() {
        let word = ["echo", "printf"].into_iter().find(|w| b[i..].starts_with(w.as_bytes()));
        let boundary = |c: Option<&u8>| !c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_' || *c == b'$');
        let Some(word) = word.filter(|w| boundary(i.checked_sub(1).map(|j| &b[j])) && boundary(b.get(i + w.len()))) else {
            i += 1;
            continue;
        };
        let start = i + word.len();
        let (mut single, mut double, mut redirect) = (false, false, false);
        let mut j = start;
        while j < b.len() {
            match b[j] {
                b'\'' if !double => single = !single,
                b'"' if !single => double = !double,
                b';' | b'|' if !single && !double => break,
                b'&' if !single && !double && b.get(j + 1) == Some(&b'&') => break,
                b'>' if !single && !double => redirect = true,
                _ => {}
            }
            j += 1;
        }
        let captured = line[..i].trim_end().ends_with("$(") || line[..i].ends_with('`');
        if !redirect && !captured {
            out[start..j].fill(b' ');
        }
        i = j.max(i + 1);
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// The arguments of the build's `dependsOn(…)` and `finalizedBy(…)` (and of Groovy's
/// `dependsOn …`, to the end of the line).
fn dependency_spans(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for key in ["dependsOn", "finalizedBy"] {
        for (i, _) in text.match_indices(key) {
            if i > 0 && (text.as_bytes()[i - 1].is_ascii_alphanumeric() || text.as_bytes()[i - 1] == b'_') {
                continue;
            }
            let rest = &text[i + key.len()..];
            let open = rest.len() - rest.trim_start_matches([' ', '\t']).len();
            if rest[open..].starts_with('(') {
                out.push(balanced(&rest[open..], b'(', b')'));
            } else if open > 0 {
                out.push(rest.lines().next().unwrap_or(""));
            }
        }
    }
    out
}

/// `text` from its opening bracket to the one that closes it (or to the end, at most
/// `SPAN_LIMIT` bytes).
fn balanced(text: &str, open: u8, close: u8) -> &str {
    let mut depth = 0usize;
    for (i, c) in text.bytes().enumerate().take(SPAN_LIMIT) {
        if c == open {
            depth += 1;
        } else if c == close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return &text[..=i];
            }
        }
    }
    let mut end = text.len().min(SPAN_LIMIT);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The block that follows `text`'s start in the same statement (`{ … }` on its line, or opening
/// the next), or `""`: not the next statement's.
fn block_after(text: &str) -> &str {
    let Some(j) = text.find('{') else { return "" };
    let between = &text[..j];
    let same_statement = match between.find('\n') {
        None => true,
        Some(n) => between[n..].trim().is_empty(),
    };
    if same_statement && !between.contains(['}', ';']) {
        balanced(&text[j..], b'{', b'}')
    } else {
        ""
    }
}

/// Whether a Detekt task's block gives it a classpath (1.x's `classpath`, 2.0's `libraries`), as
/// code: not in a string (`exclude("**/libraries/**")`).
fn sets_classpath(block: &str, keys: &[&str]) -> bool {
    let code = mask_strings(block);
    keys.iter().any(|key| {
        code.match_indices(key).any(|(i, _)| {
            let b = code.as_bytes();
            let before = i == 0 || !(b[i - 1].is_ascii_alphanumeric() || b[i - 1] == b'_');
            let next = code[i + key.len()..].trim_start_matches([' ', '\t']).bytes().next();
            before && matches!(next, Some(b'.' | b'=' | b'(' | b'+'))
        })
    })
}

/// The Detekt tasks a build text registers or configures.
fn detekt_tasks_declared(text: &str, file: &str, keys: &[&str]) -> Vec<Task> {
    let mut out = Vec::new();
    let line_of = |at: usize| {
        let start = text[..at].rfind('\n').map_or(0, |j| j + 1);
        let end = text[at..].find('\n').map_or(text.len(), |j| at + j);
        (&text[start..at], &text[start..end])
    };
    // By its type: `register<Detekt>("x")`, `val x by tasks.registering(Detekt::class)`,
    // `task x(type: Detekt)`, `named<Detekt>("detektMain")`, `withType<Detekt>`.
    for (at, _) in text.match_indices("Detekt") {
        let b = text.as_bytes();
        let end = at + "Detekt".len();
        if (at > 0 && (b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_')) || b.get(end).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') {
            continue;
        }
        let (before, line) = line_of(at);
        let typed = sets_classpath(block_after(&text[end..]), keys);
        let (name, defined) = if before.contains("withType") {
            (String::new(), false)
        } else if before.contains("registering") || before.contains("creating") {
            let Some(v) = before.trim_start().strip_prefix("val ") else { continue };
            (v.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("").to_string(), true)
        } else if before.contains("register") || before.contains("create") {
            match super::quoted(line).first() {
                Some(n) => (n.to_string(), true),
                None => continue,
            }
        } else if before.contains("named") || before.contains("getByName") {
            match super::quoted(line).first() {
                Some(n) => (n.to_string(), false),
                None => continue,
            }
        } else if let Some(t) = before.trim_start().strip_prefix("task ") {
            (t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).next().unwrap_or("").to_string(), true)
        } else {
            continue;
        };
        // One configured without a classpath keeps the one the plugin gives it.
        if defined || typed {
            out.push(Task { name, defined, typed, file: file.to_string() });
        }
    }
    // By name: `tasks.named("detekt") { … }`, `tasks.detekt { … }`, `getByName('detektMain')`.
    for key in ["named(", "getByName(", "tasks."] {
        for (at, _) in text.match_indices(key) {
            let rest = &text[at + key.len()..];
            let name: String = if key == "tasks." {
                rest.chars().take_while(|c| c.is_ascii_alphanumeric()).collect()
            } else {
                match rest.trim_start().strip_prefix(['"', '\'']) {
                    Some(r) => r.chars().take_while(|c| c.is_ascii_alphanumeric()).collect(),
                    None => continue,
                }
            };
            if !name.starts_with("detekt") || name.len() > 6 && !name[6..].starts_with(|c: char| c.is_ascii_uppercase()) {
                continue;
            }
            if sets_classpath(block_after(rest), keys) {
                out.push(Task { name, defined: false, typed: true, file: file.to_string() });
            }
        }
    }
    out
}

/// What a convention plugin excludes from every Detekt task (`withType<Detekt>().configureEach {
/// exclude("org/x/**") }`) and from ktlint (`configure<KtlintExtension> { filter { exclude("…") } }`,
/// `ktlint { … }`): the patterns, which are relative to a source directory, as globs
/// (`**/org/x/**`). Not an `exclude { element -> … }`, which is code.
pub(super) fn convention_excludes(text: &str) -> (Vec<String>, Vec<String>) {
    let excludes = |block: &str| -> Vec<String> {
        let mut out = Vec::new();
        for (at, _) in block.match_indices("exclude(") {
            if at > 0 && (block.as_bytes()[at - 1].is_ascii_alphanumeric() || block.as_bytes()[at - 1] == b'_') {
                continue;
            }
            let args = balanced(&block[at + "exclude".len()..], b'(', b')');
            for p in super::quoted(args) {
                if p.is_empty() || p.contains(['$', '"', '\'', '[', ']']) || p.starts_with('/') {
                    continue;
                }
                let glob = if p.starts_with("**/") { p.to_string() } else { format!("**/{p}") };
                if !out.contains(&glob) {
                    out.push(glob);
                }
            }
        }
        out
    };
    let mut detekt = Vec::new();
    for (at, _) in text.match_indices("Detekt") {
        let b = text.as_bytes();
        let end = at + "Detekt".len();
        if (at > 0 && (b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_')) || b.get(end).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_') {
            continue;
        }
        let line_start = text[..at].rfind('\n').map_or(0, |j| j + 1);
        if text[line_start..at].contains("withType") {
            detekt.extend(excludes(block_after(&text[end..])).into_iter().filter(|g| !detekt.contains(g)).collect::<Vec<_>>());
        }
    }
    let mut ktlint = Vec::new();
    for key in ["KtlintExtension>", "ktlint {"] {
        for (at, _) in text.match_indices(key) {
            let rest = &text[at + key.len() - usize::from(key.ends_with('{'))..];
            ktlint.extend(excludes(block_after(rest)).into_iter().filter(|g| !ktlint.contains(g)).collect::<Vec<_>>());
        }
    }
    (detekt, ktlint)
}

/// The minSdk levels a build logic source states: `minSdk = 24` (`minSdkVersion(24)`,
/// `minSdk.set(24)`), or a constant named for it (`const val MIN_SDK_FOSS = 24`).
pub(super) fn logic_min_sdks(text: &str) -> Vec<u32> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        let level = |after: &str| -> Option<u32> {
            let digits: String = after.trim_start_matches(|c: char| c.is_whitespace() || "=(.set".contains(c)).chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok().filter(|v| (1..=99).contains(v))
        };
        let named = t.trim_start_matches("private ").trim_start_matches("internal ");
        if let Some(rest) = named.strip_prefix("const val ").or_else(|| named.strip_prefix("val ")) {
            let (name, value) = rest.split_once('=').unwrap_or((rest, ""));
            let name = name.split(':').next().unwrap_or("").trim();
            if name.replace('_', "").to_ascii_lowercase().contains("minsdk") {
                out.extend(level(value));
            }
        } else if let Some(i) = t.find("minSdk") {
            let after = t[i + "minSdk".len()..].strip_prefix("Version").unwrap_or(&t[i + "minSdk".len()..]);
            if (i == 0 || !t.as_bytes()[i - 1].is_ascii_alphanumeric()) && after.trim_start().starts_with(['=', '(', '.']) {
                out.extend(level(after));
            }
        }
    }
    out
}

/// The detekt tasks a script registers without a type (`tasks.register("detektFull")`,
/// `val detektAll by tasks.registering { … }`, Groovy's `task detektAll { … }`).
fn aggregates_registered(text: &str) -> Vec<String> {
    let is_detekt = |n: &str| n.len() > 6 && n.starts_with("detekt") && n[6..].starts_with(|c: char| c.is_ascii_uppercase());
    let ident = |s: &str| s.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect::<String>();
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        for key in ["register(", "create("] {
            for (at, _) in line.match_indices(key) {
                let b = line.as_bytes();
                if at > 0 && (b[at - 1].is_ascii_alphanumeric() || b[at - 1] == b'_') {
                    continue;
                }
                let rest = line[at + key.len()..].trim_start();
                let Some(r) = rest.strip_prefix(['"', '\'']) else { continue };
                let name = ident(r);
                // `register("detektAll", Detekt::class)` is a Detekt task: read by its type.
                if is_detekt(&name) && r[name.len()..].starts_with(['"', '\'']) && !has_word(&r[name.len()..], "Detekt") {
                    out.push(name);
                }
            }
        }
        if let Some(v) = t.strip_prefix("val ").filter(|v| v.contains(" by tasks.registering") && !has_word(v, "Detekt")) {
            out.push(ident(v));
        }
        if let Some(v) = t.strip_prefix("task ").filter(|v| !v.contains("type:")) {
            out.push(ident(v));
        }
    }
    out.retain(|n| is_detekt(n));
    out
}

/// The detekt task names a script writes as strings (`"detektDebug"`), but not one it only
/// configures (`named("detektMain") { … }`) outside a `dependsOn(…)`.
fn task_literals(text: &str) -> Vec<String> {
    let spans: Vec<(usize, usize)> = dependency_spans(text).iter().map(|s| {
        let start = s.as_ptr() as usize - text.as_ptr() as usize;
        (start, start + s.len())
    }).collect();
    let mut out = Vec::new();
    for (at, _) in text.match_indices("detekt") {
        let b = text.as_bytes();
        if at == 0 || !matches!(b[at - 1], b'"' | b'\'') {
            continue;
        }
        let name: String = text[at..].chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        if b.get(at + name.len()) != Some(&b[at - 1]) {
            continue;
        }
        let before = text[..at - 1].trim_end();
        let line = &before[before.rfind('\n').map_or(0, |j| j + 1)..];
        let configures = before.ends_with('(') && (line.contains("named") || line.contains("getByName"));
        if configures && !spans.iter().any(|(s, e)| (*s..*e).contains(&at)) {
            continue;
        }
        out.push(name);
    }
    out
}

/// The Android build types and flavors a script declares (`create("staging")`,
/// `buildTypes.create("staging")`, Groovy's `staging { … }` in `buildTypes { … }`), whose
/// variants' detekt tasks run with type resolution.
fn declared_variants(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    // `val benchmark by sourceSets.creating`
    for key in ["sourceSets.creating", "sourceSets.registering"] {
        for (i, _) in text.match_indices(key) {
            let head = text[..i].trim_end().strip_suffix("by").map(str::trim_end).unwrap_or("");
            let ident = &head[head.len() - head.bytes().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count()..];
            if text[..i].trim_end().ends_with("by") && !ident.is_empty() {
                out.push(ident.to_string());
            }
        }
    }
    for key in ["buildTypes", "productFlavors", "sourceSets"] {
        for (i, _) in text.match_indices(key) {
            let rest = text[i + key.len()..].trim_start();
            if let Some(call) = rest.strip_prefix('.') {
                if ["create(", "register(", "maybeCreate(", "getByName("].iter().any(|c| call.starts_with(c)) {
                    if let Some(n) = super::quoted(call.lines().next().unwrap_or("")).first() {
                        out.push(n.to_string());
                    }
                }
                continue;
            }
            if !rest.starts_with('{') {
                continue;
            }
            let body = balanced(rest, b'{', b'}');
            let inner = body.strip_prefix('{').unwrap_or(body);
            let inner = inner.strip_suffix('}').unwrap_or(inner);
            for call in ["create(", "register(", "maybeCreate(", "getByName("] {
                for (j, _) in inner.match_indices(call) {
                    if let Some(n) = super::quoted(inner[j..].lines().next().unwrap_or("")).first() {
                        out.push(n.to_string());
                    }
                }
            }
            // Groovy: `staging {` at the block's own level.
            let mut depth = 0usize;
            for (j, c) in inner.bytes().enumerate() {
                match c {
                    b'{' => {
                        if depth == 0 {
                            let head = inner[..j].trim_end();
                            let ident = &head[head.len() - head.bytes().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count()..];
                            if ident.starts_with(|c: char| c.is_ascii_lowercase()) && !["all", "configureEach", "named", "matching", "getByName", "create", "register", "maybeCreate", "dependencies", "kotlin", "java", "resources", "getting", "creating", "languageSettings", "configure"].contains(&ident) {
                                out.push(ident.to_string());
                            }
                        }
                        depth += 1;
                    }
                    b'}' => depth = depth.saturating_sub(1),
                    _ => {}
                }
            }
        }
    }
    out.retain(|v| !v.is_empty() && v.is_ascii());
    out
}

/// The Kotlin targets a script declares by name: the JVM and Android ones (`jvm("desktop")`),
/// whose compilations' detekt 2.0 tasks (`detektMainDesktop`, `detektDevDesktop`) run with type
/// resolution, and the others (`js("web")`), whose detekt 1.23 tasks (`detektWebMain`) do not.
fn declared_targets(text: &str) -> (Vec<String>, Vec<String>) {
    const OTHER: &[&str] = &["js", "wasm", "ios", "macos", "linux", "mingw", "tvos", "watchos", "androidNative"];
    let (mut jvm, mut other) = (Vec::new(), Vec::new());
    for (i, _) in text.match_indices('(') {
        let head = &text[..i];
        let ident = &head[head.len() - head.bytes().rev().take_while(|c| c.is_ascii_alphanumeric() || *c == b'_').count()..];
        let Some(r) = text[i + 1..].trim_start().strip_prefix(['"', '\'']) else { continue };
        let name: String = r.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
        if name.is_empty() {
            continue;
        }
        if ident == "jvm" || ident == "androidTarget" {
            jvm.push(name);
        } else if OTHER.iter().any(|o| ident.starts_with(o)) && !ident.contains("Main") && !ident.contains("Test") {
            other.push(name);
        }
    }
    (jvm, other)
}

/// Every file below `dir` (`rel` from the root), hidden directories included, but not build
/// output, dependencies or symbolic links.
fn walk_all(dir: &Path, rel: &str, depth: usize, out: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let Ok(name) = e.file_name().into_string() else { continue };
        let Ok(ty) = e.file_type() else { continue };
        let child = format!("{rel}/{name}");
        if ty.is_dir() {
            if depth < 32 && !SKIP.contains(&name.as_str()) {
                walk_all(&e.path(), &child, depth + 1, out);
            }
        } else if ty.is_file() {
            out.push(child);
        }
    }
}

/// A file's text, if it is not too big to be a script or configuration (bytes that are not UTF-8
/// replaced).
fn read_lossy(path: &Path) -> Option<String> {
    if std::fs::metadata(path).ok()?.len() > 1 << 20 {
        return None;
    }
    Some(String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned())
}

/// Kotlin or Groovy with its comments (`//`, `/* */`) blanked, not those in strings
/// (`"src/**/*.kt"`), lines kept.
fn strip_code_comments(text: &str) -> String {
    scan_code(text, false)
}

/// Kotlin or Groovy with the contents of its strings blanked (their quotes kept).
fn mask_strings(text: &str) -> String {
    scan_code(text, true)
}

fn scan_code(text: &str, mask: bool) -> String {
    let b = text.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'/' && b.get(i + 1) == Some(&b'/') {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if c == b'/' && b.get(i + 1) == Some(&b'*') {
            i += 2;
            while i < b.len() && !(b[i] == b'*' && b.get(i + 1) == Some(&b'/')) {
                if b[i] == b'\n' {
                    out.push(b'\n');
                }
                i += 1;
            }
            i = (i + 2).min(b.len());
            out.push(b' ');
        } else if c == b'"' || c == b'\'' {
            let triple = b[i..].starts_with(b"\"\"\"") || b[i..].starts_with(b"'''");
            let q = if triple { &b[i..i + 3] } else { &b[i..i + 1] };
            out.extend_from_slice(q);
            i += q.len();
            while i < b.len() && !b[i..].starts_with(q) && (triple || b[i] != b'\n') {
                if b[i] == b'\\' && !triple && i + 1 < b.len() && b[i + 1] != b'\n' {
                    out.extend_from_slice(if mask { b"  " } else { &b[i..i + 2] });
                    i += 2;
                    continue;
                }
                out.push(if mask && b[i] != b'\n' { b' ' } else { b[i] });
                i += 1;
            }
            if b[i..].starts_with(q) {
                out.extend_from_slice(q);
                i += q.len();
            }
        } else {
            out.push(c);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

/// Whether a quote at `i` opens a string: at the start of a token, not an apostrophe (`detekt's`).
fn opens_quote(b: &[u8], i: usize) -> bool {
    i == 0 || b[i - 1].is_ascii_whitespace() || b"=:([{,$".contains(&b[i - 1])
}

/// A YAML, shell, make or Ruby file with its `#` comments blanked (one that starts a line or
/// follows a space, not inside quotes).
fn strip_hash_comments(text: &str) -> String {
    strip_line_comments_where(text, |b, i| b[i] == b'#' && (i == 0 || b[i - 1].is_ascii_whitespace()))
}

/// A Groovy (Jenkinsfile) or Kotlin file with its `//` comments blanked: not inside quotes, single
/// or double, nor a URL's (`https://`).
fn strip_slash_comments(text: &str) -> String {
    strip_line_comments_where(text, |b, i| b[i] == b'/' && b.get(i + 1) == Some(&b'/') && (i == 0 || b[i - 1].is_ascii_whitespace()))
}

fn strip_line_comments_where(text: &str, starts: impl Fn(&[u8], usize) -> bool) -> String {
    text.lines()
        .map(|l| {
            let (mut single, mut double) = (false, false);
            let b = l.as_bytes();
            for i in 0..b.len() {
                match b[i] {
                    b'\'' if !double && (single || opens_quote(b, i)) => single = !single,
                    b'"' if !single && (double || opens_quote(b, i)) => double = !double,
                    _ if !single && !double && starts(b, i) => return &l[..i],
                    _ => {}
                }
            }
            l
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build(text: &str) -> Build {
        Build::read(&[("build.gradle.kts".to_string(), strip_code_comments(text))], &["classpath", "libraries"])
    }

    #[test]
    fn typed_detekt_tasks_are_a_compilations_or_a_variants() {
        let b = build("android {\n  buildTypes {\n    create(\"staging\") { }\n  }\n  productFlavors { register(\"prod\") }\n}\nkotlin { jvm(\"desktop\") }\n");
        // detekt 1.x and 2.0's JVM and Android tasks, 1.23's KMP JVM targets, 2.0's KMP
        // compilations (compilation, then target), variants of declared build types and flavors.
        for name in [
            "detektMain", "detektTest", "detektDebug", "detektRelease", "detektDebugUnitTest", "detektTestFixtures", "detektJvmMain", "detektAndroidDebug", "detektMainJvm", "detektTestJvm", "detektMainAndroid",
            "detektHostTestAndroid", "detektStaging", "detektProdBenchmark", "detektDevDesktop", "detekt$",
        ] {
            assert!(b.is_typed(name), "{name}");
        }
        // Plain detekt, 2.0's source-set tasks, 1.23's non-JVM KMP targets, the plugin's other
        // tasks, and names that are not tasks of its.
        for name in [
            "detekt", "detektCommonMainSourceSet", "detektMetadataMain", "detektJsMain", "detektIosArm64Main", "detektWasmJsTest", "detektBaselineMain", "detektGenerateConfig", "detektReportMerge",
            "detektPlugins", "detektAll", "detektBenchmark", "detektCheck", "detektDesktop",
        ] {
            assert!(!b.is_typed(name), "{name}");
        }
    }

    #[test]
    fn the_builds_own_detekt_tasks_run_with_type_resolution_when_given_a_classpath() {
        let b = build("tasks.register<Detekt>(\"detektAll\") {\n    classpath.setFrom(files())\n}\ntasks.register<Detekt>(\"detektMainFast\") { source(files()) }\nval detektLibs by tasks.registering(Detekt::class) {\n    libraries.from(x)\n}\ntask detektGroovy(type: Detekt) {\n    classpath = files()\n}\n");
        assert!(b.is_typed("detektAll") && b.is_typed("detektLibs") && b.is_typed("detektGroovy"));
        assert!(!b.is_typed("detektMainFast"));
        // Configuring one of the plugin's leaves it as the plugin made it.
        let b = build("tasks.named<Detekt>(\"detektMain\") { exclude(\"**/generated/**\") }\ntasks.named<Detekt>(\"detekt\") { jvmTarget = \"17\" }\n");
        assert!(b.is_typed("detektMain") && !b.is_typed("detekt"));
        assert!(b.tasks.is_empty(), "{:?}", b.tasks);
        // Every Detekt task, or plain detekt, given a classpath, by type or by name.
        for text in [
            "tasks.withType(Detekt).configureEach {\n    it.classpath.from(x)\n}\n",
            "tasks.withType<io.gitlab.arturbosch.detekt.Detekt>().configureEach { libraries.setFrom(x) }\n",
            "tasks.detekt {\n    classpath.setFrom(sourceSets.main.get().compileClasspath)\n}\n",
            "tasks.named('detekt').configure {\n    classpath.setFrom(sourceSets.main.compileClasspath)\n}\n",
        ] {
            assert!(build(text).tasks.iter().any(|t| t.typed && (t.name.is_empty() || t.name == "detekt")), "{text}");
        }
        // Not a classpath: one in a string or a comment, or another task's.
        for text in [
            "tasks.withType<Detekt>().configureEach { exclude(\"**/libraries/**\") }\n",
            "tasks.withType<Detekt>().configureEach {\n    /* no classpath = slow */ jvmTarget = \"17\"\n}\n",
            "import io.gitlab.arturbosch.detekt.Detekt\ntasks.register<PreviewServerPrepare>(\"x\") { classpath.from(y) }\n",
        ] {
            assert!(!build(text).tasks.iter().any(|t| t.typed), "{text}");
        }
    }

    #[test]
    fn tasks_are_read_where_they_run() {
        let tasks = |line: &str| detekt_tasks_in(line).into_iter().map(|(w, n)| format!("{w}={n}")).collect::<Vec<_>>();
        assert_eq!(tasks("./gradlew detekt :core:detektMain --continue"), ["detekt=detekt", ":core:detektMain=detektMain"]);
        assert_eq!(tasks("check { dependsOn(tasks.detektMain) }"), ["detektMain=detektMain"]);
        assert_eq!(tasks("dependsOn(\"detekt${variant.name.capitalize()}\")"), ["detekt=detekt$"]);
        assert_eq!(tasks("dependsOn(\"detekt\" + variant.name.capitalize())"), ["detekt=detekt$"]);
        // Files, packages, identifiers and excluded tasks are not run.
        assert!(tasks("config/detekt.yml detekt-cli io.gitlab.arturbosch.detekt mydetektMain build/reports/detekt/").is_empty());
        assert_eq!(tasks("./gradlew build -x detektMain --exclude-task detektTest"), Vec::<String>::new());
        assert_eq!(mask_echo("./gradlew detekt || { echo \"run ./gradlew detektMain\"; exit 1; }"), format!("./gradlew detekt || {{ echo{}; exit 1; }}", " ".repeat(" \"run ./gradlew detektMain\"".len())));
        assert!(is_yaml_label("  - name: detektMain is too slow") && !is_yaml_label("    run: ./gradlew detektMain"));
        assert_eq!(dependency_spans("check { dependsOn(\"detektMain\", tasks.named(\"lint\")) }\ncheck.dependsOn 'detektTest'\nmustRunAfterdependsOn(x)\n"), ["(\"detektMain\", tasks.named(\"lint\"))", " 'detektTest'"]);
        assert_eq!(declared_variants("android {\n  buildTypes {\n    create(\"staging\") { }\n    getByName(\"release\") { }\n  }\n  productFlavors { register(\"prod\") }\n}"), ["staging", "release", "prod"]);
        assert_eq!(declared_variants("android {\n  buildTypes {\n    staging {\n      minifyEnabled true\n    }\n    all { }\n  }\n}"), ["staging"]);
        assert_eq!(declared_variants("android { buildTypes.create(\"qa\") { initWith(buildTypes.getByName(\"debug\")) } }"), ["qa", "debug"]);
        // Unclosed blocks, at the end of the file or of a multibyte character: no panic.
        for text in ["android {\n  buildTypes {", "android { buildTypes { release { x(\"{{\") } } }\nprintln(\"ü\"+ü", "buildTypes", "buildTypes {ü"] {
            let _ = declared_variants(text);
            let _ = detekt_tasks_declared(text, "f", &["classpath"]);
            let _ = dependency_spans(text);
        }
    }

    #[test]
    fn third_review_round() {
        // A bare reference to detekt, then another task's block: not detekt's.
        for text in ["check.dependsOn tasks.detekt\ntasks.register('runTool', JavaExec) {\n    classpath = sourceSets.main.runtimeClasspath\n}\n", "val d = tasks.named(\"detekt\")\ntasks.register<JavaExec>(\"run\") { classpath = x }\n"] {
            assert!(build(text).tasks.is_empty(), "{text}");
        }
        // But a block that opens the next line is the statement's.
        assert!(build("tasks.withType<Detekt>().configureEach\n{\n    libraries.from(x)\n}\n").tasks.iter().any(|t| t.typed));
        // detekt 2.0 ignores the deprecated classpath; 1.x has no libraries.
        let text = strip_code_comments("tasks.withType<Detekt>().configureEach { classpath.setFrom(x) }\n");
        assert!(!Build::read(&[("b".to_string(), text.clone())], &["libraries"]).tasks.iter().any(|t| t.typed));
        assert!(Build::read(&[("b".to_string(), text)], &["classpath"]).tasks.iter().any(|t| t.typed));
        // Registered without a classpath, given one by name.
        assert!(build("val detektAll by tasks.registering(Detekt::class) { setSource(files(\"src\")) }\ntasks.named<Detekt>(\"detektAll\") { classpath.setFrom(x) }\n").is_typed("detektAll"));
        // A JVM source set's task; a named non-JVM KMP target's (1.23).
        let b = build("sourceSets { create(\"benchmark\") }\nval jmh by sourceSets.creating\nkotlin { js(\"web\") { browser() } }\n");
        assert!(b.is_typed("detektBenchmark") && b.is_typed("detektJmh") && !b.is_typed("detektWebMain"));
        assert!(has_word("withType<Detekt>()", "Detekt") && !has_word("withType<DetektCreateBaselineTask>()", "Detekt"));
        // echo's text, to the end of its command outside quotes; not what it writes for later.
        assert_eq!(mask_echo("x || { echo \"failed; run detektMain\"; exit 1; }"), format!("x || {{ echo{}; exit 1; }}", " ".repeat(" \"failed; run detektMain\"".len())));
        let out = "echo \"tasks=$(ls | sed 's/$/:detektMain/')\" >> \"$GITHUB_OUTPUT\"";
        assert_eq!(mask_echo(out), out);
        assert_eq!(mask_heredocs("cat <<'MSG'\nrun ./gradlew detektMain\nMSG\n./gradlew detekt\nbash <<EOF\n./gradlew detektTest\nEOF"), "cat <<'MSG'\n\n\n./gradlew detekt\nbash <<EOF\n./gradlew detektTest\nEOF");
    }

    #[test]
    fn comments_are_not_read() {
        assert_eq!(strip_hash_comments("run: ./gradlew detekt # not detektMain\n# detektTest\nname: \"a # b\" x#y\n- name: Run detekt's checks # detektMain"), "run: ./gradlew detekt \n\nname: \"a # b\" x#y\n- name: Run detekt's checks ");
        assert_eq!(strip_slash_comments("sh 'curl https://x.org/a; ./gradlew detektMain' // detektTest\n// all"), "sh 'curl https://x.org/a; ./gradlew detektMain' \n");
        assert_eq!(strip_code_comments("a /* dependsOn(\"detektMain\")\n */ b // c\ninclude(\"src/**/*.kt\") // d"), "a \n  b \ninclude(\"src/**/*.kt\") ");
        assert_eq!(mask_strings("exclude(\"**/libraries/**\") + 'x' + \"\"\"a\nb\"\"\""), format!("exclude(\"{}\") + ' ' + \"\"\" \n \"\"\"", " ".repeat("**/libraries/**".len())));
    }

    #[test]
    fn a_convention_plugins_excludes_and_min_sdk() {
        let text = strip_code_comments("tasks.withType<Detekt>().configureEach {\n    exclude(\"org/x/**\", \"**/Gen.kt\")\n    exclude { it.file.path.contains(\"build\") }\n    // exclude(\"commented/**\")\n}\ntasks.named<Detekt>(\"detektMain\") { exclude(\"only/main/**\") }\nextensions.configure<KtlintExtension> {\n    filter { exclude(\"**/A.kt\") }\n}\nktlint {\n    filter { exclude(\"b/**\") }\n}\nsourceSets { exclude(\"not/a/tool/**\") }\n");
        assert_eq!(convention_excludes(&text), (vec!["**/org/x/**".to_string(), "**/Gen.kt".to_string()], vec!["**/A.kt".to_string(), "**/b/**".to_string()]));
        assert_eq!(logic_min_sdks("object Versions {\n    private const val MIN_SDK_FOSS = 24\n    const val minSdkEnterprise: Int = 33\n    const val TARGET_SDK = 35\n}\nandroid { defaultConfig { minSdk = 23; minSdkPreview = \"x\" } }\nminSdkVersion(21)\nminSdk.set(26)\nminSdk = Versions.minSdk(project)\n"), [24, 33, 23, 21, 26]);
    }

    #[test]
    fn an_aggregate_over_typed_tasks_is_typed() {
        // Element X: `detektFull` depends, through a helper, on each module's typed task.
        let element_x = "val detektFull = tasks.register(\"detektFull\") {\n    group = \"verification\"\n}\nfun dependOnDetektTasks(vararg names: String) {\n    detektFull.configure { dependsOn(tasks.named { it in names }) }\n}\npluginManager.withPlugin(\"com.android.library\") {\n    dependOnDetektTasks(\"detektDebug\", \"detektDebugUnitTest\")\n}\n";
        assert!(build(element_x).is_typed("detektFull"));
        assert!(build("val detektAll by tasks.registering {\n    dependsOn(\"detektMain\")\n}\n").is_typed("detektAll"));
        assert!(build("task detektAll {\n    dependsOn 'detektRelease'\n}\n").is_typed("detektAll"));
        assert!(build("tasks.register(\"detektAll\") { dependsOn(tasks.named(\"detektMain\")) }\n").is_typed("detektAll"));
        // Over untyped tasks, or naming a typed one only to configure it: not typed.
        assert!(!build("tasks.register(\"detektAll\") { dependsOn(\"detekt\", \"detektBaselineMain\") }\n").is_typed("detektAll"));
        assert!(!build("tasks.register(\"detektAll\") { dependsOn(\"detekt\") }\ntasks.named<Detekt>(\"detektMain\") { exclude(\"x\") }\n").is_typed("detektAll"));
        assert!(!build("tasks.register(\"detektAll\", Detekt::class) { source(\"detektMain\") }\n").is_typed("detektAll"));
        assert_eq!(aggregates_registered("tasks.register(\"detektFull\")\ntasks.register<Detekt>(\"detektX\")\ntask detektY(type: Detekt) {}\nval detektZ by tasks.registering\nfoo.register(\"lint\")\n"), ["detektFull", "detektZ"]);
    }
}
