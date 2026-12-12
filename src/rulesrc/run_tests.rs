//! `run.rs` against fixtures and hand-built files: where findings are placed, which rules are
//! registered and how they are configured. (What a rule reports is the evaluator's side: the
//! end-to-end cases of `tests/rulesrc.rs`.)

use super::*;
use crate::kotlin::KtWorkspace;
use std::path::PathBuf;

fn parsed(src: &str) -> (KtWorkspace, Vec<u8>) {
    let mut ws = KtWorkspace::default();
    ws.parse(src.as_bytes());
    (ws, src.as_bytes().to_vec())
}

#[test]
fn an_entity_offset_counts_utf16_units() {
    let (ws, src) = parsed("val s = \"é😀x\"\n");
    let f = KtFile::new("A.kt", &src, &ws.lexed, &ws.tree);
    let v = PsiView::build(&f, ApiGen::V2);
    // `val s = "` is 9 units, `é` 1, `😀` 2: the `x` is the unit 12, at the byte 9 + 2 + 4.
    assert_eq!(offset_of(&v, src.len(), 0, 0), Ok(0));
    assert_eq!(offset_of(&v, src.len(), 0, 9), Ok(9));
    assert_eq!(offset_of(&v, src.len(), 0, 10), Ok(11));
    assert_eq!(offset_of(&v, src.len(), 0, 12), Ok(15));
    assert!(offset_of(&v, src.len(), 0, 11).is_err(), "between the halves of a surrogate pair");
    assert!(offset_of(&v, src.len(), 0, 500).is_err(), "past the end");
}

#[test]
fn a_byte_order_mark_is_not_a_unit_of_the_psi_text() {
    let (ws, src) = parsed("\u{feff}val a = 1\n");
    let f = KtFile::new("A.kt", &src, &ws.lexed, &ws.tree);
    let v = PsiView::build(&f, ApiGen::V2);
    // The text starts after the mark: its unit 4 is the `a`, at the byte 3 + 4.
    assert_eq!(offset_of(&v, src.len(), 3, 4), Ok(7));
}

#[test]
fn an_element_that_is_not_in_the_file_is_not_placed() {
    let (ws, src) = parsed("class A\n");
    let f = KtFile::new("A.kt", &src, &ws.lexed, &ws.tree);
    let v = PsiView::build(&f, ApiGen::V2);
    let cx = FileCx { f: &f, view: &v };
    let at = |element| Reported { id: None, at: ReportAt::Element { element, offset: 0 }, signature: None, message: "m".into() };
    let e = to_raw_checked(&cx, 0, &at(9999)).err().unwrap();
    assert!(e.contains("not an element of the file"), "{e}");
    assert!(to_raw(&cx, 0, &at(9999)).is_none());
    let sig = Reported { signature: Some(9999), ..at(0) };
    assert!(to_raw_checked(&cx, 0, &sig).err().unwrap().contains("signature element"));
}

fn fixture(case: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/rulesrc").join(case)
}

use std::path::Path;

/// `case`'s rule module with every rule admitted (by hand: lowering and admission are the
/// evaluator's side), and the sources as `check` sees them with the case's configuration.
fn registered(case: &str, rules: &str, config: &str) -> (Config, Registry, RuleSources) {
    let root = fixture(case);
    let mut cfg = Config::new(root.clone());
    cfg.rule_sources = vec![rules.to_string()];
    cfg.detekt_enabled = true;
    cfg.load_detekt_configs(&[root.join(config)]).unwrap();
    let mut loaded = super::super::load::load(&root, &cfg.rule_sources);
    let entry = crate::rulesrc::ir::RuleEntry { class: 0, factory: crate::rulesrc::ir::Factory::Ctor(0), visits: Box::new([]), hooks: Box::new([]), throws: None };
    for m in &mut loaded.modules {
        for s in &mut m.sets {
            for r in &mut s.rules {
                r.admission = crate::rulesrc::spec::Admission::Admitted;
                r.entry = Some(entry.clone());
            }
        }
    }
    let loaded = Arc::new(loaded);
    let mut sources = RuleSources::load(&cfg, &[]);
    sources.admit(&loaded);
    let mut registry = Registry { kt: Vec::new(), checks: Vec::new() };
    register(&cfg, &mut registry, &sources, &loaded);
    (cfg, registry, sources)
}

fn metas(registry: &Registry) -> Vec<&'static RuleMeta> {
    registry.kt.iter().map(|r| r.meta()).collect()
}

#[test]
fn every_rule_of_an_admitted_module_is_registered_as_a_source_rule() {
    let (cfg, registry, sources) = registered("v2-module", "rules", "detekt.yml");
    assert!(sources.rows.iter().all(|r| r.status == Status::Runs), "{:?}", sources.rows);
    let metas = metas(&registry);
    assert_eq!(metas.len(), 5);
    for m in &metas {
        assert!(is_source_meta(m) && m.origin == Origin::Custom && m.set == "V2Rules", "{}", m.id);
        assert_eq!(m.severity, Severity::Error, "a 2.x rule reports as an error by default");
        // `detekt.yml` turns the set and every rule on.
        assert!(m.default_active, "{}", m.id);
        assert!(cfg.rule_state(m).active, "{}", m.id);
    }
}

#[test]
fn a_1x_rule_is_a_warning_and_keeps_its_default_aliases() {
    let (cfg, registry, _) = registered("v1-module", "rules", "detekt.yml");
    let metas = metas(&registry);
    assert!(metas.iter().all(|m| m.severity == Severity::Warning && m.set == "V1Rules"));
    let aliased = metas.iter().find(|m| !m.aliases.is_empty()).expect("a rule with defaultRuleIdAliases");
    assert_eq!(aliased.aliases, ["OldClassNames"]);
    // `@Suppress("OldClassNames")` names it, as in detekt, with no `aliases:` configured.
    assert_eq!(cfg.rule_state(aliased).aliases, ["OldClassNames"]);
}

#[test]
fn a_rule_the_configuration_leaves_off_is_registered_and_not_active() {
    let (cfg, registry, sources) = registered("suppress-config", "rules", "detekt.yml");
    let find = |id: &str| metas(&registry).into_iter().find(|m| m.id == id).unwrap_or_else(|| panic!("{id} is not registered"));
    assert!(!cfg.rule_state(find("TurnedOff")).active);
    assert!(!cfg.rule_state(find("NotConfigured")).active);
    assert!(cfg.rule_state(find("Plain")).active);
    assert!(sources.rows.iter().any(|r| matches!(r.status, Status::Off(_))));
}

#[test]
fn a_provider_only_the_other_generation_lists_is_not_loaded() {
    let (_, registry, sources) = registered("aws-toolkit-jetbrains", "detekt-rules", "check/detekt.yml");
    assert!(registry.kt.is_empty(), "detekt 2.x loads nothing from the 1.x services file");
    assert!(sources.rows.iter().all(|r| matches!(r.status, Status::Off(why) if why.contains("other detekt API generation"))), "{:?}", sources.rows);
}

#[test]
fn nothing_is_registered_with_detekt_off() {
    let (mut cfg, _, sources) = registered("v1-module", "rules", "detekt.yml");
    cfg.detekt_enabled = false;
    let loaded = Arc::new(Loaded::default());
    let mut registry = Registry { kt: Vec::new(), checks: Vec::new() };
    register(&cfg, &mut registry, &sources, &loaded);
    assert!(registry.kt.is_empty());
}

#[test]
fn a_detekt_baseline_entry_covers_a_source_rule_and_no_other_custom_one() {
    let (_, registry, _) = registered("v1-module", "rules", "detekt.yml");
    let m = registry.kt[0].meta();
    assert!(origin_is(m, Origin::Detekt) && origin_is(m, Origin::Custom) && !origin_is(m, Origin::Lint));
    assert!(detekt_semantics(m));
    let pack: &'static RuleMeta = Box::leak(Box::new(RuleMeta { id: "Pack", origin: Origin::Custom, set: "team", default_active: false, severity: Severity::Error, default_excludes: &[], aliases: &[] }));
    assert!(!origin_is(pack, Origin::Detekt) && !detekt_semantics(pack));
}
