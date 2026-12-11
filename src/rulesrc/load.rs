//! Loading: discovery, lowering and admission of the rule modules of a run, once per run.
//! **Frozen interface (E0); owner: P-lower.** Frozen: `Loaded`, `LoadedModule`, `SetLoad`,
//! `RuleLoad`, `load`.
//!
//! `load` reads every module (`discover::discover_indexed`: one parse per file), lowers it
//! (`lower::lower`) and admits each provider and rule (`admit`). The result is shared by the
//! main run and its `[[detekt.sets]]` runs (`run::Session::loaded`) and by every worker thread
//! (it holds no `Rc`). `loaded.rules[m][s][r]` is the rule `inventory.modules[m].rule_sets[s]
//! .rules[r]`.

#![allow(dead_code)]

use super::admit;
use super::allow::Table;
use super::index::ModuleIndex;
use super::ir::RuleEntry;
use super::lower::{self, Lowered};
use super::spec::{Admission, ApiGen, Inventory, Refusal, RuleSetSpec, RuleSpec, SourceModule};
use std::path::Path;

/// Every module of a run, read, lowered and admitted.
#[derive(Debug, Default)]
pub struct Loaded {
    pub inventory: Inventory,
    /// By module, as `inventory.modules`.
    pub modules: Vec<LoadedModule>,
}

#[derive(Debug, Default)]
pub struct LoadedModule {
    pub lowered: Lowered,
    /// By rule set, as the inventory module's `rule_sets`.
    pub sets: Vec<SetLoad>,
}

#[derive(Debug)]
pub struct SetLoad {
    pub provider: Admission,
    /// By rule, as the set's `rules`.
    pub rules: Vec<RuleLoad>,
}

#[derive(Debug)]
pub struct RuleLoad {
    pub admission: Admission,
    /// What runs, for an admitted rule.
    pub entry: Option<RuleEntry>,
}

impl RuleLoad {
    pub fn admitted(&self) -> bool {
        matches!(self.admission, Admission::Admitted) && self.entry.is_some()
    }

    pub fn refusal(&self) -> Option<&Refusal> {
        match &self.admission {
            Admission::Refused(r) => Some(r),
            Admission::Admitted => None,
        }
    }
}

impl Loaded {
    pub fn rule(&self, module: usize, set: usize, rule: usize) -> Option<&RuleLoad> {
        self.modules.get(module)?.sets.get(set)?.rules.get(rule)
    }
}

/// Read, lower and admit the modules `dirs` (relative to `root`).
pub fn load(root: &Path, dirs: &[String]) -> Loaded {
    let (inventory, indexes) = super::discover::discover_indexed(root, dirs);
    let table = Table::global();
    let modules = inventory.modules.iter().zip(&indexes).map(|(m, idx)| load_module(m, idx.as_ref(), table)).collect();
    Loaded { inventory, modules }
}

/// The generation of a module: its rule sets', when they agree.
fn module_gen(m: &SourceModule) -> Option<ApiGen> {
    let mut gens = m.rule_sets.iter().map(|s| s.api);
    let first = gens.next()?;
    gens.all(|g| g == first).then_some(first)
}

fn load_module(m: &SourceModule, idx: Option<&ModuleIndex>, table: &Table) -> LoadedModule {
    let gen = module_gen(m);
    let lowered = match idx {
        Some(idx) => lower::lower(gen, idx),
        None => Lowered::default(),
    };
    let sets = m.rule_sets.iter().map(|s| load_set(&lowered, idx, s, table)).collect();
    LoadedModule { lowered, sets }
}

/// The index class a spec names: by simple name in the file of its location.
fn index_class(idx: &ModuleIndex, name: &str, file: &str) -> Option<u32> {
    (0..idx.classes.len() as u32).find(|&ci| {
        let c = idx.class(ci);
        c.name == name && idx.file(c.file).rel == file
    })
}

fn load_set(lowered: &Lowered, idx: Option<&ModuleIndex>, set: &RuleSetSpec, table: &Table) -> SetLoad {
    let p = &lowered.program;
    let class = |name: &str, file: &str| idx.and_then(|idx| index_class(idx, name, file)).and_then(|ci| lowered.class_of(ci));
    let provider = match class(&set.provider, &set.loc.file) {
        Some(c) => admit::admit_provider(p, table, c, set.api),
        None => Admission::Refused(Refusal::not_implemented(set.loc.clone())),
    };
    let rules = set.rules.iter().map(|r: &RuleSpec| {
        let (admission, entry) = match class(&r.class, &r.loc.file) {
            Some(c) => admit::admit_rule(p, table, c, r.api),
            None => (Admission::Refused(Refusal::not_implemented(r.loc.clone())), None),
        };
        RuleLoad { admission, entry }
    });
    SetLoad { provider, rules: rules.collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rulesrc::spec::RefusalKind;

    #[test]
    fn the_e0_load_reads_the_inventory_and_refuses_every_rule() {
        let root = std::env::temp_dir().join(format!("gl-rulesrc-load-{}", std::process::id()));
        let dir = root.join("rules/src/main/kotlin");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("P.kt"),
            "import dev.detekt.api.*\nclass P : RuleSetProvider {\n  override val ruleSetId = RuleSetId(\"team\")\n  override fun instance() = RuleSet(ruleSetId, listOf(::NoFoo))\n}\nclass NoFoo(config: Config) : Rule(config, \"d\")\n",
        )
        .unwrap();
        let l = load(&root, &["rules".to_string()]);
        std::fs::remove_dir_all(&root).ok();
        assert_eq!(l.inventory.rule_count(), 1, "{:?}", l.inventory);
        assert_eq!(l.modules.len(), 1);
        let r = l.rule(0, 0, 0).unwrap();
        assert!(!r.admitted());
        assert_eq!(r.refusal().unwrap().kind, RefusalKind::NotImplemented);
        assert!(l.rule(0, 0, 1).is_none());
    }
}
