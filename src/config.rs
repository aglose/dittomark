//! Configuration: `dittomark.toml`, and through it the project's existing detekt and lint settings.
//!
//! dittomark reads a detekt configuration file as it is, so a project that has one keeps it. The
//! rest (which files, where the baseline is, lint's options) is a few lines of TOML.

use crate::detekt_version::DetektVersion;
use crate::rules::{Origin, RuleMeta, Severity};
use crate::yaml::{self, Yaml};
use std::path::{Path, PathBuf};

pub struct Config {
    pub root: PathBuf,
    /// Globs of files to check, relative to the root. Empty means everything.
    pub include: Vec<String>,
    pub exclude: Vec<String>,
    pub baseline: Option<PathBuf>,
    pub detekt: Yaml,
    /// detekt's `buildUponDefaultConfig`: rules active by default stay active unless turned off.
    pub detekt_defaults: bool,
    /// Turns on every detekt rule (detekt's `allRules`), for measuring against detekt itself.
    pub detekt_all_rules: bool,
    /// `[detekt] version`: the detekt release whose default configuration applies (which rules
    /// exist, which are on by default, options' defaults). 2.0.0-alpha.7 unless stated.
    pub detekt_version: DetektVersion,
    pub detekt_enabled: bool,
    pub lint_enabled: bool,
    /// `[detekt] include` / `exclude`: the files detekt's rules look at, within the project's
    /// (detekt's `source` and `excludes`, when lint reads more of the project than detekt does).
    pub detekt_include: Vec<String>,
    pub detekt_exclude: Vec<String>,
    /// `[lint] include` / `exclude`: likewise for lint's checks.
    pub lint_include: Vec<String>,
    pub lint_exclude: Vec<String>,
    pub lint_disable: Vec<String>,
    pub lint_enable: Vec<String>,
    /// What the project's `lint.xml` says about each issue it names.
    pub lint_issues: Vec<LintIssue>,
    /// lint's `checkTestSources`: off by default, as in lint, so test source sets are skipped.
    pub lint_check_tests: bool,
    /// Reports of the real tools to take findings from (the deep tier): detekt checkstyle XML
    /// and lint XML. A report that does not exist is skipped, so a pull request without the
    /// deep job's artifact is still checked by the native rules.
    pub import_detekt: Vec<PathBuf>,
    /// Custom rule packs (YAML), loaded on every run.
    pub rule_packs: Vec<PathBuf>,
    /// Plugins (shared libraries exporting `dittomark_plugin_v1`), loaded on every run.
    pub plugins: Vec<PathBuf>,
    /// The detekt configuration's text, as read (plugins parse it with their own dittomark).
    pub detekt_text: String,
    pub import_lint: Vec<PathBuf>,
    /// Things in the configuration dittomark read but cannot honour, to be shown to the user.
    pub warnings: Vec<String>,
    /// lint's minSdkVersion: from the configuration or `--min-sdk`, else the project's
    /// `AndroidManifest.xml` (`<uses-sdk>`), else 1 with `min_sdk_known` false.
    pub min_sdk: u32,
    /// Whether `min_sdk` was stated anywhere (lint tells "not specified" from 1).
    pub min_sdk_known: bool,
    /// lint's targetSdkVersion as stated (configuration, `--target-sdk`, the manifest), if it is.
    pub target_sdk: Option<u32>,
    pub threads: usize,
    /// If set, only these rule ids run.
    pub only: Vec<String>,
    /// If set, only rules of these rule sets run (those the configuration turns on).
    pub only_sets: Vec<String>,
}

impl Config {
    pub fn new(root: PathBuf) -> Config {
        Config {
            root,
            include: Vec::new(),
            exclude: Vec::new(),
            baseline: None,
            detekt: Yaml::Null,
            detekt_defaults: true,
            detekt_all_rules: false,
            detekt_version: DetektVersion::default(),
            detekt_enabled: true,
            lint_enabled: true,
            detekt_include: Vec::new(),
            detekt_exclude: Vec::new(),
            lint_include: Vec::new(),
            lint_exclude: Vec::new(),
            lint_disable: Vec::new(),
            lint_enable: Vec::new(),
            lint_issues: Vec::new(),
            lint_check_tests: false,
            import_detekt: Vec::new(),
            rule_packs: Vec::new(),
            plugins: Vec::new(),
            detekt_text: String::new(),
            import_lint: Vec::new(),
            warnings: Vec::new(),
            min_sdk: 1,
            min_sdk_known: false,
            target_sdk: None,
            threads: 0,
            only: Vec::new(),
            only_sets: Vec::new(),
        }
    }

    /// Load `dittomark.toml` from `path`, resolving the files it names against the root.
    pub fn load(root: PathBuf, path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut cfg = Config::new(root);
        let mut section = String::new();
        // A list may run over several lines: gather them until its bracket closes.
        let mut pending = String::new();
        for (n, raw) in text.lines().enumerate() {
            let part = strip_toml_comment(raw).trim();
            if part.is_empty() {
                continue;
            }
            let joined;
            let line = if pending.is_empty() && !(part.contains("= [") && !part.ends_with(']')) && !(part.ends_with("=[")) {
                part
            } else {
                pending.push_str(part);
                pending.push(' ');
                if !part.ends_with(']') {
                    continue;
                }
                joined = std::mem::take(&mut pending);
                joined.trim()
            };
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_string();
                continue;
            }
            let Some(eq) = line.find('=') else {
                return Err(format!("{}:{}: expected `key = value`", path.display(), n + 1));
            };
            let key = line[..eq].trim();
            let value = line[eq + 1..].trim();
            match (section.as_str(), key) {
                ("", "include") => cfg.include = toml_list(value),
                ("", "exclude") => cfg.exclude = toml_list(value),
                ("", "baseline") => cfg.baseline = Some(cfg.root.join(toml_str(value))),
                ("", "plugins") => cfg.plugins = toml_list(value).iter().map(|p| cfg.root.join(p)).collect(),
                ("", "rules") => cfg.rule_packs = toml_list(value).iter().map(|p| cfg.root.join(p)).collect(),
                ("", "threads") => cfg.threads = value.parse().unwrap_or(0),
                ("detekt", "enabled") => cfg.detekt_enabled = value == "true",
                ("detekt", "config") => {
                    let paths: Vec<PathBuf> = toml_list(value).iter().map(|p| cfg.root.join(p)).collect();
                    cfg.load_detekt_configs(&paths)?;
                }
                ("detekt", "build-upon-default-config") => cfg.detekt_defaults = value == "true",
                ("detekt", "all-rules") => cfg.detekt_all_rules = value == "true",
                ("detekt", "version") => {
                    cfg.detekt_version = DetektVersion::parse(&toml_str(value)).map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))?
                }
                ("lint", "enabled") => cfg.lint_enabled = value == "true",
                ("detekt", "include") => cfg.detekt_include = toml_list(value),
                ("detekt", "exclude") => cfg.detekt_exclude = toml_list(value),
                ("lint", "include") => cfg.lint_include = toml_list(value),
                ("lint", "exclude") => cfg.lint_exclude = toml_list(value),
                ("lint", "disable") => cfg.lint_disable = toml_list(value),
                ("lint", "enable") => cfg.lint_enable = toml_list(value),
                ("lint", "min-sdk") => {
                    if let Ok(v) = value.parse() {
                        cfg.min_sdk = v;
                        cfg.min_sdk_known = true;
                    }
                }
                ("lint", "target-sdk") => cfg.target_sdk = value.parse().ok(),
                ("lint", "check-test-sources") => cfg.lint_check_tests = value == "true",
                ("import", "detekt") => cfg.import_detekt = toml_list(value).iter().map(|p| cfg.root.join(p)).collect(),
                ("import", "lint") => cfg.import_lint = toml_list(value).iter().map(|p| cfg.root.join(p)).collect(),
                ("lint", "config") => {
                    let p = cfg.root.join(toml_str(value));
                    cfg.load_lint_xml(&p)?;
                }
                _ => return Err(format!("{}:{}: unknown key `{key}` in [{section}]", path.display(), n + 1)),
            }
        }
        Ok(cfg)
    }

    /// Read detekt configuration files, merged in order as detekt merges several `--config`
    /// files: a later file's settings win over an earlier one's (see `yaml::merge`).
    pub fn load_detekt_configs(&mut self, paths: &[PathBuf]) -> Result<(), String> {
        if paths.is_empty() {
            return Err("no detekt configuration file given".into());
        }
        let mut texts = Vec::new();
        for p in paths {
            texts.push(std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?);
        }
        self.set_detekt_configs(texts);
        Ok(())
    }

    fn set_detekt_configs(&mut self, mut texts: Vec<String>) {
        if texts.len() == 1 {
            // One file: plugins are given its text as written.
            let text = texts.pop().unwrap_or_default();
            self.detekt = yaml::parse(&text);
            self.detekt_text = text;
            return;
        }
        let merged = texts.iter().fold(Yaml::Null, |acc, t| yaml::merge(acc, yaml::parse(t)));
        // Plugins take the configuration as text: give them the merged one, written back.
        self.detekt_text = yaml::to_text(&merged);
        self.detekt = merged;
    }

    /// Read a `lint.xml`: per issue, its severity (`ignore` turns it off; anything else turns it
    /// on) and the paths it is not reported in.
    pub fn load_lint_xml(&mut self, path: &Path) -> Result<(), String> {
        let src = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut doc = crate::xml::XmlDoc::default();
        doc.parse(&src);
        let f = crate::xml::XmlFile { path: "lint.xml", src: &src, doc: &doc, kind: crate::rules::XmlKind::Other };
        for e in f.elems() {
            if f.name(e) != b"issue" {
                continue;
            }
            let Some(ids) = f.attr_str(e, b"id") else { continue };
            let severity = f.attr_str(e, b"severity").map(|s| match s {
                b"ignore" | b"hide" => None,
                b"error" | b"fatal" => Some(Severity::Error),
                b"informational" | b"info" => Some(Severity::Info),
                _ => Some(Severity::Warning),
            });
            let mut ignore_paths = Vec::new();
            for c in f.children(e) {
                if f.name(c) != b"ignore" {
                    continue;
                }
                if let Some(p) = f.attr_str(c, b"path") {
                    ignore_paths.push(String::from_utf8_lossy(p).into_owned());
                } else if let Some(r) = f.attr_str(c, b"regexp") {
                    self.warnings.push(format!(
                        "{}: <ignore regexp=\"{}\"> for {} is not supported; use a path",
                        path.display(),
                        String::from_utf8_lossy(r),
                        String::from_utf8_lossy(ids)
                    ));
                }
            }
            // One element may name several issues, comma-separated.
            for id in ids.split(|&b| b == b',') {
                let id = String::from_utf8_lossy(id).trim().to_string();
                self.lint_issues.push(LintIssue { id, severity, ignore_paths: ignore_paths.clone() });
            }
        }
        Ok(())
    }

    /// Fill in the SDK levels the configuration does not state from the project's own
    /// `AndroidManifest.xml` at the root (lint's command-line layout), as lint reads `<uses-sdk>`.
    pub fn read_manifest_sdk(&mut self) {
        if self.min_sdk_known && self.target_sdk.is_some() {
            return;
        }
        let Ok(src) = std::fs::read(self.root.join("AndroidManifest.xml")) else { return };
        let mut doc = crate::xml::XmlDoc::default();
        doc.parse(&src);
        let f = crate::xml::XmlFile { path: "AndroidManifest.xml", src: &src, doc: &doc, kind: crate::rules::XmlKind::Manifest };
        let Some(root) = f.root() else { return };
        let Some(uses) = f.children(root).find(|&c| f.name(c) == b"uses-sdk") else { return };
        let level = |name: &[u8]| -> Option<u32> {
            let v = f.android(uses, name).map(|a| f.value(a))?;
            std::str::from_utf8(&v).ok()?.trim().parse().ok()
        };
        if !self.min_sdk_known {
            if let Some(m) = level(b"minSdkVersion") {
                self.min_sdk = m;
                self.min_sdk_known = true;
            }
        }
        if self.target_sdk.is_none() {
            self.target_sdk = level(b"targetSdkVersion");
        }
    }

    /// Whether detekt's own default configuration is part of the configuration in effect: it is
    /// when no detekt configuration file is given, or when one is given to build upon it.
    pub fn detekt_defaults_in_effect(&self) -> bool {
        self.detekt_defaults || self.detekt == Yaml::Null
    }

    /// The settings of one rule, resolved once before the run.
    pub fn rule_state(&self, meta: &RuleMeta) -> RuleState {
        let mut st = RuleState {
            active: meta.default_active,
            excludes: meta.default_excludes.iter().map(|s| s.to_string()).collect(),
            ..RuleState::default()
        };
        if !self.only.is_empty() {
            st.active = self.only.iter().any(|o| o == meta.id);
            if !st.active {
                return st;
            }
        }
        if !self.only_sets.is_empty() && !self.only_sets.iter().any(|s| s == meta.set) {
            st.active = false;
            return st;
        }
        match meta.origin {
            Origin::Detekt => {
                if !self.detekt_enabled {
                    st.active = false;
                    return st;
                }
                // A rule the chosen detekt release does not have never runs, not even with
                // `all-rules` or `active: true`.
                if !self.detekt_version.has_rule(meta.id) {
                    st.active = false;
                    return st;
                }
                let set = self.detekt.get(meta.set);
                let rule = set.and_then(|s| s.get(meta.id));
                // compose-rules is a detekt plugin: detekt runs its rules only where the plugin is
                // loaded, which a project says by configuring it. dittomark runs them only when the
                // configuration has a `Compose:` section (or `--only` names them).
                if meta.set == "Compose" && set.is_none() && self.only.is_empty() {
                    st.active = false;
                    return st;
                }
                let defaults = self.detekt_defaults_in_effect();
                if !defaults {
                    // detekt instantiates the rules its configuration names (`subConfigKeys`); a
                    // file that does not build upon the default configuration names only some,
                    // and `--all-rules` activates only those. Their defaults (excludes, aliases)
                    // came from the default configuration, so they are absent too.
                    st.excludes.clear();
                    if rule.is_none() {
                        st.active = false;
                        return st;
                    }
                } else {
                    st.aliases = meta.aliases.iter().map(|a| a.to_string()).collect();
                }
                if let Some(a) = rule.and_then(|r| r.get("aliases")) {
                    st.aliases = a.as_str_list();
                }
                if self.only.is_empty() {
                    st.active = if self.detekt_all_rules {
                        true
                    } else if self.detekt_defaults {
                        self.detekt_version.default_active(meta.id, meta.default_active)
                    } else {
                        false
                    };
                    if let Some(a) = rule.and_then(|r| r.get("active")).and_then(|a| a.as_bool()) {
                        st.active = a;
                    }
                    if set.and_then(|s| s.get("active")).and_then(|a| a.as_bool()) == Some(false) {
                        st.active = false;
                    }
                }
                if let Some(r) = rule {
                    if let Some(v) = r.get("excludes") {
                        st.excludes = v.as_str_list();
                    }
                    st.includes = r.get("includes").map(|v| v.as_str_list()).unwrap_or_default();
                    st.ignore_annotated = r.get("ignoreAnnotated").map(|v| v.as_str_list()).unwrap_or_default();
                    st.ignore_function = r.get("ignoreFunction").map(|v| v.as_str_list()).unwrap_or_default();
                }
            }
            Origin::Custom => {
                // Packs say whether a rule is on (`active:`); `--only` and the detekt-style
                // `@Suppress` work as for any rule.
            }
            Origin::Lint => {
                if !self.lint_enabled {
                    st.active = false;
                    return st;
                }
                if !self.lint_check_tests && !LINT_TEST_SCOPE.contains(&meta.id) {
                    st.excludes = LINT_TEST_SOURCES.iter().map(|s| s.to_string()).collect();
                }
                for issue in self.lint_issues.iter().filter(|i| i.id == meta.id || i.id == "all") {
                    match issue.severity {
                        Some(None) => {
                            if self.only.is_empty() {
                                st.active = false;
                            }
                        }
                        Some(Some(sev)) => {
                            if self.only.is_empty() {
                                st.active = true;
                            }
                            st.severity = Some(sev);
                        }
                        None => {}
                    }
                    for p in &issue.ignore_paths {
                        // lint matches the path against the file's path from the project root, or
                        // as a glob; a plain path covers everything under it.
                        if p.contains('*') || p.contains('?') {
                            st.excludes.push(p.clone());
                        } else {
                            st.excludes.push(format!("**/{p}"));
                            st.excludes.push(format!("**/{p}/**"));
                            st.excludes.push(p.clone());
                            st.excludes.push(format!("{p}/**"));
                        }
                    }
                }
                if self.only.is_empty() {
                    if self.lint_enable.iter().any(|i| i == meta.id) {
                        st.active = true;
                    }
                    if self.lint_disable.iter().any(|i| i == meta.id) {
                        st.active = false;
                    }
                }
            }
        }
        st
    }

    /// The options of one rule, for the rule itself to read.
    pub fn rule_config<'a>(&'a self, meta: &RuleMeta) -> RuleConfig<'a> {
        let node = match meta.origin {
            Origin::Detekt => self.detekt.get(meta.set).and_then(|s| s.get(meta.id)),
            Origin::Lint | Origin::Custom => None,
        };
        // The chosen release's defaults where they are not alpha.7's, which the rules default to.
        let defaults = match meta.origin {
            Origin::Detekt => {
                let d: Vec<(String, Yaml)> =
                    self.detekt_version.option_defaults(meta.id).map(|(k, v)| (k.to_string(), Yaml::Scalar(v.to_string()))).collect();
                if d.is_empty() {
                    Yaml::Null
                } else {
                    Yaml::Map(d)
                }
            }
            Origin::Lint | Origin::Custom => Yaml::Null,
        };
        RuleConfig {
            node,
            defaults,
            min_sdk: self.min_sdk,
            min_sdk_known: self.min_sdk_known,
            target_sdk: self.target_sdk,
            id: meta.id,
            issues: &[],
            enabled: &[],
            all_metas: &[],
            all_enabled: &[],
            errors: std::cell::RefCell::new(Vec::new()),
        }
    }
}

/// One `<issue>` of a `lint.xml`.
#[derive(Clone, Debug)]
pub struct LintIssue {
    pub id: String,
    /// `None`: not stated. `Some(None)`: `ignore`. `Some(Some(s))`: reported with severity `s`.
    pub severity: Option<Option<Severity>>,
    pub ignore_paths: Vec<String>,
}

/// lint issues whose scope includes `Scope.TEST_SOURCES`: lint runs their detectors on test sources
/// even when `checkTestSources` is off (`LintDriver.filterTestScanners`; the scopes in lint 9.6's
/// `Issue.create` calls). `UnusedResources` also has that scope, but only to count the references
/// test code makes; its findings are never in test sources, so it is not listed.
pub const LINT_TEST_SCOPE: &[&str] = &[
    "CheckResult",
    "IgnoreWithoutReason",
    "LintDocExample",
    "LintImplDollarEscapes",
    "LintImplTrimIndent",
    "UnspecifiedRegisterReceiverFlag",
    "UseCheckPermission",
    "UseSdkSuppress",
    "ComposableNaming",
    "ComposableLambdaParameterNaming",
    "ComposableLambdaParameterPosition",
    "CompositionLocalNaming",
    "RememberReturnType",
    "RetainUnitType",
    "RememberSaveableSaverParameter",
    "UsingMaterialAndMaterial3Libraries",
    "UnusedMaterial3ScaffoldPaddingParameter",
    "UnusedMaterialScaffoldPaddingParameter",
    "SceneEqualsHashCode",
    "ModifierParameter",
    "ModifierFactoryExtensionFunction",
    "LocalContextConfigurationRead",
    "LocalContextGetResourceValueCall",
    "LocalContextResourcesRead",
    "ReturnFromAwaitPointerEventScope",
    "SuspiciousCompositionLocalModifierRead",
    "NonObservableLocale",
    "MissingColorAlphaChannel",
    "InvalidColorHexValue",
    "InvalidLanguageTagDelimiter",
    "UnusedContentLambdaTargetStateParameter",
    "UnusedTargetStateInContentKeyLambda",
    "UnusedCrossfadeTargetStateParameter",
    "UnusedSharedTransitionModifierParameter",
    "UnusedTransitionTargetStateParameter",
    "UseOfNonLambdaOffsetOverload",
    "NoCollectCallFound",
    "PermissionLaunchedDuringComposition",
];

/// Test source sets, which lint does not check unless `checkTestSources` is on.
pub const LINT_TEST_SOURCES: &[&str] = &[
    "**/src/test/**",
    "**/src/testDebug/**",
    "**/src/testRelease/**",
    "**/src/testFixtures/**",
    "**/src/androidTest/**",
    "**/src/androidTestDebug/**",
    "**/src/commonTest/**",
    "**/src/jvmTest/**",
    "**/src/iosTest/**",
    "**/src/androidUnitTest/**",
    "**/src/androidInstrumentedTest/**",
    "**/src/androidHostTest/**",
    "**/src/androidDeviceTest/**",
];

#[derive(Default, Clone)]
pub struct RuleState {
    pub active: bool,
    /// The severity the configuration gives the rule, if it gives one.
    pub severity: Option<Severity>,
    pub excludes: Vec<String>,
    pub includes: Vec<String>,
    /// The tool's own `include` (`[detekt] include`): when not empty, a file must match one of
    /// these as well as the rule's `includes`.
    pub within: Vec<String>,
    /// detekt's `ignoreAnnotated`: findings inside a declaration carrying one of these are dropped.
    pub ignore_annotated: Vec<String>,
    /// detekt's `ignoreFunction`: findings inside a function with one of these names are dropped.
    pub ignore_function: Vec<String>,
    /// detekt: the other names `@Suppress` accepts for the rule, from its configuration's
    /// `aliases` key (detekt 2 reads them from the configuration; the default configuration's
    /// are `RuleMeta::aliases`).
    pub aliases: Vec<String>,
}

pub struct RuleConfig<'a> {
    node: Option<&'a Yaml>,
    /// Option defaults that take the place of the rule's own where the configuration gives no
    /// value: the chosen detekt release's, where they are not alpha.7's (`[detekt] version`).
    defaults: Yaml,
    /// lint's minSdkVersion (1 when not stated: see `min_sdk_known`).
    pub min_sdk: u32,
    /// Whether the minSdkVersion was stated (configuration, `--min-sdk`, the manifest).
    pub min_sdk_known: bool,
    /// The targetSdkVersion as stated, if it is; `target_sdk()` applies lint's fallback.
    pub target_sdk: Option<u32>,
    id: &'a str,
    /// For a lint check: its issues and, index for index, whether each is on.
    issues: &'a [&'static RuleMeta],
    enabled: &'a [bool],
    /// Every rule of the run and whether it is on, for `is_id_enabled`.
    all_metas: &'a [&'static RuleMeta],
    all_enabled: &'a [bool],
    errors: std::cell::RefCell<Vec<String>>,
}

impl<'a> RuleConfig<'a> {
    /// The options under one rule's node of a detekt-style YAML document (a plugin's rules read
    /// theirs this way).
    pub fn for_node(node: Option<&'a Yaml>) -> RuleConfig<'a> {
        RuleConfig { node, ..RuleConfig::empty() }
    }

    pub fn empty() -> RuleConfig<'static> {
        RuleConfig {
            node: None,
            defaults: Yaml::Null,
            min_sdk: 1,
            min_sdk_known: false,
            target_sdk: None,
            id: "",
            issues: &[],
            enabled: &[],
            all_metas: &[],
            all_enabled: &[],
            errors: std::cell::RefCell::new(Vec::new()),
        }
    }

    /// The same configuration, telling a lint check which of its issues are on.
    pub(crate) fn with_issues(mut self, issues: &'a [&'static RuleMeta], enabled: &'a [bool]) -> RuleConfig<'a> {
        self.issues = issues;
        self.enabled = enabled;
        self
    }

    /// The same configuration, able to say which of all the run's rules are on.
    pub(crate) fn with_run(mut self, metas: &'a [&'static RuleMeta], enabled: &'a [bool]) -> RuleConfig<'a> {
        self.all_metas = metas;
        self.all_enabled = enabled;
        self
    }

    /// Whether any rule or lint issue of the run, by id, is on: for a detector whose findings
    /// depend on another detector's issue (lint runs `MissingPrefixDetector`, which reports
    /// `UnusedNamespace` too, only when one of its own issues is on). `false` for an unknown id.
    pub fn is_id_enabled(&self, id: &str) -> bool {
        self.all_metas.iter().zip(self.all_enabled).any(|(m, &on)| on && m.id == id)
    }

    /// lint's `project.targetSdk`: the stated targetSdkVersion, else the minSdkVersion if that is
    /// stated, else `None` (lint's -1, "unknown").
    pub fn target_sdk(&self) -> Option<u32> {
        self.target_sdk.or(if self.min_sdk_known { Some(self.min_sdk) } else { None })
    }

    /// Whether one of a lint check's issues is on in this run (`context.isEnabled(ISSUE)` /
    /// `configuration.isEnabled(ISSUE)`); for another check's issue, as `is_id_enabled`.
    pub fn is_enabled(&self, issue: &'static RuleMeta) -> bool {
        match self.issues.iter().position(|m| std::ptr::eq(*m, issue)) {
            Some(i) => self.enabled.get(i).copied().unwrap_or(true),
            None if self.all_metas.is_empty() => true,
            None => self.is_id_enabled(issue.id),
        }
    }

    /// Say that an option's value is invalid. detekt fails the run on such a configuration
    /// (a value of the wrong type, a pattern that does not compile); so does dittomark.
    pub fn invalid(&self, key: &str, why: impl std::fmt::Display) {
        self.errors.borrow_mut().push(format!("{}: option `{key}`: {why}", self.id));
    }

    /// The errors `invalid` and the typed accessors noted.
    pub fn take_errors(&self) -> Vec<String> {
        std::mem::take(&mut *self.errors.borrow_mut())
    }

    fn get(&self, key: &str) -> Option<&Yaml> {
        match self.node.and_then(|n| n.get(key)) {
            None | Some(Yaml::Null) => self.defaults.get(key).or(self.node.and_then(|n| n.get(key))),
            v => v,
        }
    }

    pub fn int(&self, key: &str, default: i64) -> i64 {
        match self.get(key) {
            None | Some(Yaml::Null) => default,
            Some(v) => v.as_i64().unwrap_or_else(|| {
                self.invalid(key, format!("`{}` is not an integer", v.as_str().unwrap_or("(a list or map)")));
                default
            }),
        }
    }

    pub fn bool(&self, key: &str, default: bool) -> bool {
        match self.get(key) {
            None | Some(Yaml::Null) => default,
            Some(v) => v.as_bool().unwrap_or_else(|| {
                self.invalid(key, format!("`{}` is not a boolean", v.as_str().unwrap_or("(a list or map)")));
                default
            }),
        }
    }

    pub fn str(&self, key: &str, default: &str) -> String {
        self.get(key).and_then(|v| v.as_str()).unwrap_or(default).to_string()
    }

    /// A list option: a YAML list or a comma-separated string, else the default.
    pub fn list(&self, key: &str, default: &[&str]) -> Vec<String> {
        match self.get(key) {
            Some(v) => v.as_str_list(),
            None => default.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// A values-with-reason option (detekt's `valuesWithReason`): each entry's value and its
    /// reason, if it gives one. Entries are `- value: x` / `reason: y` maps, or plain strings
    /// (no reason); a comma-separated string is a list without reasons.
    pub fn values_with_reason(&self, key: &str, default: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
        match self.get(key) {
            Some(Yaml::List(items)) => items
                .iter()
                .filter_map(|i| match i {
                    Yaml::Scalar(s) => Some((s.clone(), None)),
                    Yaml::Map(_) => {
                        let value = i.get("value").and_then(|v| v.as_str())?;
                        Some((value.to_string(), i.get("reason").and_then(|r| r.as_str()).map(|r| r.to_string())))
                    }
                    _ => None,
                })
                .collect(),
            Some(v) => v.as_str_list().into_iter().map(|s| (s, None)).collect(),
            None => default.iter().map(|(v, r)| (v.to_string(), r.map(|r| r.to_string()))).collect(),
        }
    }

    /// A pattern option, compiled as `java.util.regex` would; a pattern that does not compile is
    /// an invalid option (`None`).
    pub fn regex(&self, key: &str, default: &str) -> Option<crate::regex::Regex> {
        let p = self.str(key, default);
        match crate::regex::Regex::new(&p) {
            Ok(r) => Some(r),
            Err(e) => {
                self.invalid(key, e);
                None
            }
        }
    }

    /// Whether the configuration gives the option (a release's default does not count).
    pub fn has(&self, key: &str) -> bool {
        self.node.and_then(|n| n.get(key)).is_some()
    }
}

fn strip_toml_comment(line: &str) -> &str {
    let mut in_str = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_str = !in_str,
            '#' if !in_str => return &line[..i],
            _ => {}
        }
    }
    line
}

fn toml_str(v: &str) -> String {
    v.trim().trim_matches('"').to_string()
}

fn toml_list(v: &str) -> Vec<String> {
    let v = v.trim();
    if !v.starts_with('[') {
        return vec![toml_str(v)];
    }
    v[1..v.len().saturating_sub(1)].split(',').map(toml_str).filter(|s| !s.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::detekt::{destructuring_declaration_with_too_many_entries as destructuring, one_top_level_class_or_object_per_file as one_top_level, redundant_constructor_keyword as constructor_keyword};

    #[test]
    fn detekt_config_list_merges_in_order() {
        let dir = std::env::temp_dir().join(format!("dittomark-config-{}", std::process::id()));
        let app = dir.join("app");
        std::fs::create_dir_all(&app).unwrap();
        std::fs::write(dir.join("detekt.yml"), "style:\n  MagicNumber:\n    active: true\n    ignoreNumbers: ['-1', '0']\n  MaxLineLength:\n    maxLineLength: 120\n").unwrap();
        std::fs::write(app.join("detekt.yml"), "style:\n  MagicNumber:\n    ignoreNumbers: ['2']\n").unwrap();

        std::fs::write(app.join("one.toml"), "[detekt]\nconfig = \"detekt.yml\"\n").unwrap();
        let one = Config::load(app.clone(), &app.join("one.toml")).unwrap();
        assert_eq!(one.detekt_text, "style:\n  MagicNumber:\n    ignoreNumbers: ['2']\n");

        std::fs::write(app.join("two.toml"), "[detekt]\nconfig = [\"../detekt.yml\", \"detekt.yml\"]\n").unwrap();
        let two = Config::load(app.clone(), &app.join("two.toml")).unwrap();
        let style = two.detekt.get("style").unwrap();
        assert_eq!(style.get("MagicNumber").unwrap().get("active").unwrap().as_bool(), Some(true));
        assert_eq!(style.get("MagicNumber").unwrap().get("ignoreNumbers").unwrap().as_str_list(), vec!["2"]);
        assert_eq!(style.get("MaxLineLength").unwrap().get("maxLineLength").unwrap().as_i64(), Some(120));
        // Plugins are given the merged configuration.
        assert_eq!(yaml::parse(&two.detekt_text), two.detekt);

        std::fs::write(app.join("missing.toml"), "[detekt]\nconfig = [\"detekt.yml\", \"nope.yml\"]\n").unwrap();
        assert!(Config::load(app.clone(), &app.join("missing.toml")).err().unwrap().contains("nope.yml"));
        std::fs::write(app.join("empty.toml"), "[detekt]\nconfig = []\n").unwrap();
        assert!(Config::load(app.clone(), &app.join("empty.toml")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `Config::load` of a `dittomark.toml` with this text.
    fn load(name: &str, toml: &str) -> Result<Config, String> {
        let path = std::env::temp_dir().join(format!("dittomark-config-{}-{name}.toml", std::process::id()));
        std::fs::write(&path, toml).unwrap();
        let cfg = Config::load(PathBuf::from("."), &path);
        std::fs::remove_file(&path).unwrap();
        cfg
    }

    fn with_detekt(mut cfg: Config, yaml: &str) -> Config {
        cfg.detekt = yaml::parse(yaml);
        cfg
    }

    #[test]
    fn detekt_version_is_alpha7_unless_stated() {
        assert_eq!(load("none", "[detekt]\nall-rules = false\n").unwrap().detekt_version, DetektVersion::default());
        assert_eq!(load("alpha5", "[detekt]\nversion = \"2.0.0-alpha.5\"\n").unwrap().detekt_version.name(), "2.0.0-alpha.5");
        let e = load("bad", "[detekt]\nversion = \"1.23.8\"\n").err().unwrap();
        assert!(e.ends_with(":2: detekt version `1.23.8` is not supported; supported: 2.0.0-alpha.4, 2.0.0-alpha.5, 2.0.0-alpha.6, 2.0.0-alpha.7"), "{e}");
    }

    #[test]
    fn rules_on_by_default_follow_the_release() {
        let alpha7 = Config::new(PathBuf::from("."));
        assert!(alpha7.rule_state(&constructor_keyword::META).active);
        let alpha5 = load("defaults", "[detekt]\nversion = \"2.0.0-alpha.5\"\n").unwrap();
        assert!(!alpha5.rule_state(&constructor_keyword::META).active);
        // Building upon the defaults, the project's configuration still turns it on.
        let on = with_detekt(load("on", "[detekt]\nversion = \"2.0.0-alpha.5\"\n").unwrap(), "style:\n  RedundantConstructorKeyword:\n    active: true\n");
        assert!(on.rule_state(&constructor_keyword::META).active);
        // `all-rules` turns on every rule the release has.
        let all = load("all", "[detekt]\nversion = \"2.0.0-alpha.5\"\nall-rules = true\n").unwrap();
        assert!(all.rule_state(&constructor_keyword::META).active);
    }

    #[test]
    fn rules_the_release_lacks_never_run() {
        let mut alpha7 = Config::new(PathBuf::from("."));
        alpha7.detekt_all_rules = true;
        assert!(alpha7.rule_state(&one_top_level::META).active);
        let all = load("lacks-all", "[detekt]\nversion = \"2.0.0-alpha.6\"\nall-rules = true\n").unwrap();
        assert!(!all.rule_state(&one_top_level::META).active);
        let named = with_detekt(load("lacks-named", "[detekt]\nversion = \"2.0.0-alpha.6\"\n").unwrap(), "style:\n  OneTopLevelClassOrObjectPerFile:\n    active: true\n");
        assert!(!named.rule_state(&one_top_level::META).active);
    }

    #[test]
    fn option_defaults_follow_the_release() {
        let alpha7 = Config::new(PathBuf::from("."));
        assert_eq!(alpha7.rule_config(&destructuring::META).int("maxDestructuringEntries", 5), 5);
        let alpha4 = load("option", "[detekt]\nversion = \"2.0.0-alpha.4\"\n").unwrap();
        let rc = alpha4.rule_config(&destructuring::META);
        assert_eq!(rc.int("maxDestructuringEntries", 5), 3);
        assert!(!rc.has("maxDestructuringEntries"));
        // Other rules' options of the same name are not touched.
        assert_eq!(alpha4.rule_config(&constructor_keyword::META).int("maxDestructuringEntries", 5), 5);
        // A value in the configuration wins.
        let set = with_detekt(alpha4, "style:\n  DestructuringDeclarationWithTooManyEntries:\n    maxDestructuringEntries: 4\n");
        assert_eq!(set.rule_config(&destructuring::META).int("maxDestructuringEntries", 5), 4);
    }
}
