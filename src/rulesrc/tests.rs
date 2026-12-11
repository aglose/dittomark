//! Tests of discovery, activation, warnings and the hand-off, on sources in memory.

use super::discover::inventory_of;
use super::index::ModuleIndex;
use super::*;
use crate::config::Config;
use std::path::PathBuf;

fn module(files: &[(&str, &str)]) -> SourceModule {
    module_with(files, &[])
}

fn module_with(files: &[(&str, &str)], services: &[&str]) -> SourceModule {
    let mut problems = Vec::new();
    let idx = ModuleIndex::from_sources(files.iter().map(|(p, s)| (p.to_string(), s.as_bytes().to_vec())).collect(), &mut problems);
    assert!(problems.is_empty(), "{problems:?}");
    let services: Vec<(String, String)> = services.iter().map(|s| { let (file, class) = s.split_once(':').unwrap(); (file.to_string(), class.to_string()) }).collect();
    inventory_of("rules", &idx, &services)
}

fn ids(m: &SourceModule) -> Vec<(String, String, &'static str)> {
    m.rule_sets.iter().flat_map(|s| s.rules.iter().map(move |r| (s.shown_id(), r.shown_id(), r.api.name()))).collect()
}

fn triple(set: &str, id: &str, api: &'static str) -> (String, String, &'static str) {
    (set.to_string(), id.to_string(), api)
}

fn config(detekt_yml: &str) -> Config {
    let mut cfg = Config::new(PathBuf::from("/nonexistent"));
    cfg.detekt = crate::yaml::parse(detekt_yml);
    cfg
}

const V2_PROVIDER: &str = r#"package io.element.android.detektrules

import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider

class ElementRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("ElementXRules")
    override fun instance(): RuleSet = RuleSet(id = ruleSetId, rules = listOf(::RunCatchingRule, ::ByPreferencesDataStoreRule))
}
"#;

const V2_RULES: &str = r#"package io.element.android.detektrules

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleName
import dev.detekt.api.config

class RunCatchingRule(config: Config) : Rule(config, "Avoid `runCatching`") {
    override val ruleName = RuleName("RunCatchingNotAllowed")
    private val allowed: List<String> by config(listOf("a", "b"))
}

class ByPreferencesDataStoreRule(config: Config) : Rule(config, "Use the preferences factory") {
    private val threshold: Int by config(3)
}

class Unregistered(config: Config) : Rule(config, "never registered")
"#;

#[test]
fn v2_ids_come_from_the_class_name_or_rule_name() {
    let m = module(&[("rules/src/main/kotlin/P.kt", V2_PROVIDER), ("rules/src/main/kotlin/R.kt", V2_RULES)]);
    assert_eq!(ids(&m), [triple("ElementXRules", "RunCatchingNotAllowed", "2.x"), triple("ElementXRules", "ByPreferencesDataStoreRule", "2.x")]);
    let set = &m.rule_sets[0];
    assert_eq!(set.provider, "ElementRuleSetProvider");
    assert_eq!(set.registration, Registration::NotFound);
    let run = &set.rules[0];
    assert_eq!(run.id_from, IdFrom::RuleName);
    assert_eq!(run.description.as_deref(), Some("Avoid `runCatching`"));
    assert_eq!(run.options.len(), 1);
    assert_eq!(run.options[0].key.as_deref(), Some("allowed"));
    assert_eq!(run.options[0].default, OptionDefault::List(vec!["a".into(), "b".into()]));
    assert_eq!(set.rules[1].id_from, IdFrom::ClassName);
    assert_eq!(set.rules[1].options[0].default, OptionDefault::Int(3));
    assert_eq!(m.unregistered.iter().map(|(c, _)| c.as_str()).collect::<Vec<_>>(), ["Unregistered"]);
}

#[test]
fn a_services_file_or_auto_service_registers_the_provider() {
    let m = module_with(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)], &["dev.detekt.api.RuleSetProvider:io.element.android.detektrules.ElementRuleSetProvider"]);
    assert_eq!(m.rule_sets[0].registration, Registration::Services);
    // Measured on alpha.7 (`PROBE-FINDINGS.md` section 10): a 2.x provider in 1.x's file is not loaded.
    let m = module_with(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)], &["io.gitlab.arturbosch.detekt.api.RuleSetProvider:io.element.android.detektrules.ElementRuleSetProvider"]);
    assert_eq!(m.rule_sets[0].registration, Registration::OtherApi);
    let auto = V2_PROVIDER.replace("class ElementRuleSetProvider", "@AutoService(RuleSetProvider::class)\nclass ElementRuleSetProvider");
    let m = module(&[("rules/P.kt", &auto), ("rules/R.kt", V2_RULES)]);
    assert_eq!(m.rule_sets[0].registration, Registration::AutoService);
}

#[test]
fn v2_provider_map_keys_are_the_ids() {
    let provider = r#"package p
import dev.detekt.api.*
class Provider : RuleSetProvider {
    override val ruleSetId: RuleSetId = RuleSetId(SET_ID)
    override fun instance(): RuleSet = RuleSet(ruleSetId, mapOf(
        RuleName("First") to ::A,
        RuleName("Second") to { config -> B(config, shared) },
    ))
    private val shared = Any()
}
const val SET_ID = "my" + "Set"
class A(config: Config) : Rule(config, "a")
class B(config: Config, val extra: Any) : Rule(config, "b")
"#;
    let m = module(&[("rules/P.kt", provider)]);
    assert_eq!(ids(&m), [triple("mySet", "First", "2.x"), triple("mySet", "Second", "2.x")]);
    assert!(m.rule_sets[0].rules.iter().all(|r| r.id_from == IdFrom::ProviderKey));
}

const V1_MODULE: &str = r#"package com.example.rules

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.RuleSet
import io.gitlab.arturbosch.detekt.api.RuleSetProvider
import io.gitlab.arturbosch.detekt.api.Severity

class CommonRuleSetProvider : RuleSetProvider {
    override val ruleSetId: String = RULE_SET
    override fun instance(config: Config) = RuleSet(ruleSetId, listOf(ByName(config), Literal(config), Constant(config), Derived(config), Overridden(config)))

    companion object {
        const val RULE_SET = "CommonRules"
    }
}

class ByName(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue(javaClass.simpleName, Severity.Defect, "by name", Debt.FIVE_MINS)
    private val limit = valueOrDefault("limit", 10)
}

class Literal(config: Config) : Rule(config) {
    override val issue = Issue(id = "LiteralId", severity = Severity.Style, description = "literal", debt = Debt.FIVE_MINS)
}

class Constant(config: Config) : Rule(config) {
    override val issue = Issue(ID, Severity.Style, "constant", Debt.FIVE_MINS)
    override val defaultRuleIdAliases: Set<String> = setOf("OldName")
    companion object {
        private const val ID = "ConstantId"
    }
}

abstract class Base(config: Config, private val id: String) : Rule(config) {
    override val issue = Issue(id, Severity.Warning, "base", Debt.FIVE_MINS)
}

class Derived(config: Config) : Base(config, "FromSubclass")

class Overridden(config: Config) : Rule(config) {
    override val issue = Issue(javaClass.simpleName, Severity.Style, "x", Debt.FIVE_MINS)
    override val ruleId = "OtherId"
}
"#;

#[test]
fn v1_ids_come_from_the_issue_or_rule_id() {
    let m = module(&[("rules/R.kt", V1_MODULE)]);
    assert_eq!(
        ids(&m),
        [
            triple("CommonRules", "ByName", "1.x"),
            triple("CommonRules", "LiteralId", "1.x"),
            triple("CommonRules", "ConstantId", "1.x"),
            triple("CommonRules", "FromSubclass", "1.x"),
            triple("CommonRules", "OtherId", "1.x"),
        ]
    );
    let rules = &m.rule_sets[0].rules;
    assert_eq!(rules.iter().map(|r| r.id_from).collect::<Vec<_>>(), [IdFrom::IssueClassName, IdFrom::IssueLiteral, IdFrom::IssueLiteral, IdFrom::IssueLiteral, IdFrom::RuleId]);
    assert_eq!(rules[0].issue_severity.as_deref(), Some("Defect"));
    assert_eq!(rules[0].options[0].key.as_deref(), Some("limit"));
    assert_eq!(rules[0].options[0].read, OptionRead::ValueOrDefault);
    assert_eq!(rules[0].options[0].default, OptionDefault::Int(10));
    assert_eq!(rules[2].default_aliases, Some(vec!["OldName".to_string()]));
    assert!(m.unregistered.is_empty(), "the abstract base is not a rule detekt runs");
}

#[test]
fn an_id_that_is_not_a_constant_is_not_guessed() {
    let src = r#"package p
import io.gitlab.arturbosch.detekt.api.*
class Provider : RuleSetProvider {
    override val ruleSetId: String = computeId()
    override fun instance(config: Config) = RuleSet(ruleSetId, listOf(Dynamic(config)))
}
class Dynamic(config: Config) : Rule(config) {
    override val issue = Issue(System.getenv("X"), Severity.Style, "d", Debt.FIVE_MINS)
}
"#;
    let m = module(&[("rules/R.kt", src)]);
    let set = &m.rule_sets[0];
    assert_eq!(set.id, None);
    assert!(set.id_problem.as_deref().unwrap().contains("not a constant"), "{:?}", set.id_problem);
    assert_eq!(set.rules[0].id, None);
    assert_eq!(set.rules[0].shown_id(), "?Dynamic");
    assert!(set.rules[0].id_problem.as_deref().unwrap().contains("System.getenv"), "{:?}", set.rules[0].id_problem);
}

#[test]
fn type_resolution_markers_are_blockers() {
    let src = r#"package p
import dev.detekt.api.*
class Provider : RuleSetProvider {
    override val ruleSetId = RuleSetId("typed")
    override fun instance() = RuleSet(ruleSetId, listOf(::Typed, ::Plain))
}
class Typed(config: Config) : Rule(config, "t"), RequiresAnalysisApi
class Plain(config: Config) : Rule(config, "p")
"#;
    let m = module(&[("rules/R.kt", src)]);
    let rules = &m.rule_sets[0].rules;
    assert_eq!(rules[0].blockers.len(), 1);
    assert_eq!(rules[0].blockers[0].construct, "RequiresAnalysisApi");
    assert_eq!(rules[0].blockers[0].reason, "needs type resolution");
    assert_eq!(rules[0].blockers[0].loc.line, 7);
    assert!(rules[1].blockers.is_empty());
}

fn sources(m: SourceModule, cfg: &Config) -> RuleSources {
    RuleSources::of(Inventory { modules: vec![m] }, cfg, &[])
}

#[test]
fn a_rule_is_off_unless_the_configuration_turns_it_on() {
    // Measured (`PROBE-FINDINGS.md` section 6): `ProbeNoBundledEntry` does not run.
    let m = module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]);
    let cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: true\n");
    let s = sources(m, &cfg);
    assert_eq!(s.rows[0].activation, Activation::On);
    assert_eq!(s.rows[0].status, Status::NotRun(NOT_IN_THIS_RELEASE.to_string()));
    assert!(s.rows[0].needs_jvm() && s.rows[0].fails_strict());
    assert_eq!(s.rows[1].activation, Activation::Off("not turned on in the detekt configuration"));
    assert!(!s.rows[1].needs_jvm() && !s.rows[1].fails_strict());
}

#[test]
fn the_modules_config_yml_counts_only_when_building_upon_the_default_configuration() {
    let mut m = module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]);
    m.config_yml = Some(("rules/src/main/resources/config/config.yml".into(), crate::yaml::parse("ElementXRules:\n  ByPreferencesDataStoreRule:\n    active: true\n")));
    let mut cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: true\n");
    cfg.detekt_defaults = false;
    let s = sources(m.clone(), &cfg);
    assert_eq!(s.rows[1].activation, Activation::Off("not turned on in the detekt configuration"));
    cfg.detekt_defaults = true;
    let s = sources(m.clone(), &cfg);
    assert_eq!(s.rows[1].activation, Activation::On);
    // The project's configuration wins over the module's.
    let mut cfg = config("ElementXRules:\n  ByPreferencesDataStoreRule:\n    active: false\n");
    cfg.detekt_defaults = true;
    assert_eq!(sources(m.clone(), &cfg).rows[1].activation, Activation::Off("turned off in the detekt configuration (`active: false`)"));
    // A rule set's `active: false` turns its rules off.
    let cfg = config("ElementXRules:\n  active: false\n  RunCatchingNotAllowed:\n    active: true\n");
    assert_eq!(sources(m, &cfg).rows[0].activation, Activation::Off("its rule set is off (`active: false`)"));
}

#[test]
fn rule_sources_off_and_native_rules_take_a_rule_out_of_the_hand_off() {
    let m = module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]);
    let mut cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: true\n  ByPreferencesDataStoreRule:\n    active: true\n");
    cfg.rule_sources_off = vec!["RunCatchingNotAllowed".into()];
    let s = sources(m.clone(), &cfg);
    assert_eq!(s.rows[0].status, Status::KeptOut);
    // Kept out of greenlight, still on in detekt: the JVM run keeps it, strict mode does not fail.
    assert!(s.rows[0].needs_jvm() && !s.rows[0].fails_strict());
    let meta = crate::rules::RuleMeta { id: "ByPreferencesDataStoreRule", origin: crate::rules::Origin::Custom, set: "ElementXRules", default_active: true, severity: crate::rules::Severity::Warning, default_excludes: &[], aliases: &[] };
    let s = RuleSources::of(Inventory { modules: vec![m] }, &cfg, &[&meta]);
    assert_eq!(s.rows[1].status, Status::Native);
    assert!(!s.rows[1].needs_jvm() && !s.rows[1].fails_strict());
}

#[test]
fn an_unknown_id_is_handed_off_and_fails_strict_mode() {
    let src = r#"package p
import dev.detekt.api.*
class Provider : RuleSetProvider {
    override val ruleSetId = RuleSetId(System.getenv("SET")!!)
    override fun instance() = RuleSet(ruleSetId, listOf(::A))
}
class A(config: Config) : Rule(config, "a")
"#;
    let mut cfg = config("{}");
    cfg.require_rule_sources = true;
    let s = sources(module(&[("rules/R.kt", src)]), &cfg);
    assert!(matches!(s.rows[0].activation, Activation::Unknown(_)));
    assert!(s.rows[0].needs_jvm() && s.rows[0].fails_strict());
    let err = s.strict_failure(&cfg).expect("strict mode fails");
    assert!(err.starts_with("require-rule-sources: 1 active source rule is not run"), "{err}");
    // The hand-off cannot write a rule it has no id for, and says so.
    let yml = handoff::detekt_yml(&s, &cfg);
    assert!(yml.contains("# NOT WRITTEN, add by hand: ?Provider > A (rules/R.kt:7)"), "{yml}");
}

#[test]
fn strict_mode_is_off_by_default_and_passes_when_nothing_active_is_left_out() {
    let m = module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]);
    let cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: true\n");
    assert_eq!(sources(m.clone(), &cfg).strict_failure(&cfg), None);
    let mut cfg = config("{}");
    cfg.require_rule_sources = true;
    assert_eq!(sources(m.clone(), &cfg).strict_failure(&cfg), None);
    let mut cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: true\n");
    cfg.require_rule_sources = true;
    let err = sources(m, &cfg).strict_failure(&cfg).unwrap();
    assert!(err.contains("ElementXRules > RunCatchingNotAllowed (rules/R.kt:10): source execution arrives in v0.3.0"), "{err}");
}

#[test]
fn every_active_rule_is_said_not_to_run() {
    let m = module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]);
    let cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: true\n  Missing:\n    active: true\n");
    let s = sources(m, &cfg);
    let w = s.warnings(&cfg);
    assert_eq!(w.len(), 2, "{w:?}");
    assert!(w[0].starts_with("rule sources: ElementXRules > RunCatchingNotAllowed (rules/R.kt:10) is on but does not run: source execution arrives in v0.3.0"), "{w:?}");
    assert!(w[1].contains("Missing under `ElementXRules` is on, but the provider ElementRuleSetProvider"), "{w:?}");
    let text = render_text(&s, false);
    let squashed: Vec<String> = text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    assert!(squashed.contains(&"ElementXRules RunCatchingNotAllowed 2.x not run: source execution arrives in v0.3.0 -".to_string()), "{text}");
    assert!(squashed.contains(&"ElementXRules ByPreferencesDataStoreRule 2.x off: not turned on in the detekt configuration -".to_string()), "{text}");
    assert!(text.contains("1 active rule is not run here: keep it in the detekt run"), "{text}");
    let only = render_text(&s, true);
    assert!(only.contains("RunCatchingNotAllowed") && !only.contains("ByPreferencesDataStoreRule  2.x"), "{only}");
    let json = render_json(&s, false);
    assert!(json.contains("\"id\":\"RunCatchingNotAllowed\"") && json.contains("\"status\":\"not-run\"") && json.contains("\"runs\":false"), "{json}");
}

#[test]
fn the_hand_off_turns_on_exactly_the_rules_that_do_not_run_with_their_settings() {
    let mut m = module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]);
    m.config_yml = Some(("rules/config.yml".into(), crate::yaml::parse("ElementXRules:\n  RunCatchingNotAllowed:\n    active: false\n    allowed: ['x']\n")));
    let mut cfg = config("ElementXRules:\n  severity: warning\n  RunCatchingNotAllowed:\n    active: true\n    excludes: ['**/test/**']\n");
    cfg.detekt_defaults = true;
    let s = sources(m, &cfg);
    let yml = handoff::detekt_yml(&s, &cfg);
    let parsed = crate::yaml::parse(&yml);
    let set = parsed.get("ElementXRules").expect(&yml);
    assert_eq!(set.get("active").and_then(|a| a.as_bool()), Some(true));
    assert_eq!(set.get("severity").and_then(|a| a.as_str()), Some("warning"));
    let rule = set.get("RunCatchingNotAllowed").expect(&yml);
    assert_eq!(rule.get("active").and_then(|a| a.as_bool()), Some(true));
    assert_eq!(rule.get("allowed").map(|a| a.as_str_list()), Some(vec!["x".to_string()]));
    assert_eq!(rule.get("excludes").map(|a| a.as_str_list()), Some(vec!["**/test/**".to_string()]));
    assert!(set.get("ByPreferencesDataStoreRule").is_none(), "{yml}");
    assert!(yml.contains("[import]") && yml.contains(handoff::REPORT_PATH), "{yml}");
    // As detekt reads it: `active` a boolean, not the string `'true'`; globs quoted.
    assert!(yml.contains("\nElementXRules:\n  active: true\n  severity: warning\n  RunCatchingNotAllowed:\n    active: true\n"), "{yml}");
    assert!(yml.contains("    excludes: ['**/test/**']\n") && yml.contains("    allowed: [x]\n"), "{yml}");
}

#[test]
fn the_source_subset_lists_each_table_with_what_is_pending() {
    let text = render_subset();
    // Every table has proven rows (the language's by the conformance programs run through the
    // real lowering), and execution is on: no "not in this release" line.
    for t in ["language: ", "stdlib: ", "psi: ", "detekt-api: "] {
        let line = text.lines().find(|l| l.starts_with(t)).unwrap_or_else(|| panic!("{t}: {text}"));
        let n: usize = line[t.len()..].split_whitespace().next().unwrap().parse().unwrap();
        assert!(n > 0, "{line}");
    }
    assert!(!text.contains(NOT_IN_THIS_RELEASE), "{text}");
}

#[test]
fn all_rules_turns_on_an_unnamed_rule_in_1x_only() {
    // Measured (`PROBE-FINDINGS.md` section 8): `CfgNotConfigured` runs under 1.23.8's
    // `--all-rules`, not under 2.0.0-alpha's.
    let mut cfg = config("CommonRules:\n  active: true\n");
    cfg.detekt_defaults = false;
    cfg.detekt_all_rules = true;
    let s = sources(module(&[("rules/R.kt", V1_MODULE)]), &cfg);
    assert!(s.rows.iter().all(|r| r.activation == Activation::On), "{:?}", s.rows);
    let mut cfg = config("ElementXRules:\n  RunCatchingNotAllowed:\n    active: false\n");
    cfg.detekt_defaults = false;
    cfg.detekt_all_rules = true;
    let s = sources(module(&[("rules/P.kt", V2_PROVIDER), ("rules/R.kt", V2_RULES)]), &cfg);
    assert!(matches!(s.rows[0].activation, Activation::Unknown(_)), "not measured: {:?}", s.rows[0]);
    assert!(matches!(s.rows[1].activation, Activation::Off(_)), "{:?}", s.rows[1]);
}

#[test]
fn a_module_without_a_provider_beside_one_with_is_helper_code() {
    let dir = std::env::temp_dir().join(format!("greenlight-rulesrc-helper-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("rules")).unwrap();
    std::fs::create_dir_all(dir.join("shared")).unwrap();
    std::fs::create_dir_all(dir.join("empty")).unwrap();
    std::fs::write(dir.join("rules/P.kt"), V2_PROVIDER).unwrap();
    std::fs::write(dir.join("rules/R.kt"), V2_RULES).unwrap();
    std::fs::write(dir.join("shared/H.kt"), "package h\nfun helper() = 1\n").unwrap();
    let inv = discover::discover(&dir, &["rules".into(), "shared".into(), "empty".into(), "missing".into()]);
    assert_eq!(inv.rule_count(), 2);
    assert!(inv.modules[1].problems.is_empty(), "{:?}", inv.modules[1].problems);
    assert_eq!(inv.modules[1].notes, ["shared: provides no rule set; read as helper code of the other rule sources"]);
    assert_eq!(inv.modules[2].problems, ["empty: no Kotlin file"]);
    assert_eq!(inv.modules[3].problems, ["missing: no such directory"]);
    // Alone, a module without a provider is a problem.
    let alone = discover::discover(&dir, &["shared".into()]);
    assert_eq!(alone.modules[0].problems, ["shared: no class implements RuleSetProvider"]);
    let _ = std::fs::remove_dir_all(&dir);
}
