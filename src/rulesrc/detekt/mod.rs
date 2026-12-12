//! detekt's API as the rules see it, for both generations. **Frozen interface (E0); owner:
//! P-detekt.** Frozen: `Reported`, `ReportAt` (what `run.rs` turns into the engine's `Raw`),
//! `ConfigNode`, `RuleBase` (the host part of a rule instance), `run_rule` (detekt's
//! `visitFile`), `register`. Every other host value (`Entity`, `Finding`, `CodeSmell`, `Issue`,
//! `Location`, `RuleSet`, `RuleSetId`, `RuleName`, `Config`, `Severity`, `Debt`, the
//! `config(...)` delegate) is P-detekt's to define as `HostValue`s under `detekt/`.
//!
//! Semantics to model exactly (`docs/RULESRC.md`, "detekt API shim";
//! `tools/rulesrc/PROBE-FINDINGS.md`):
//! - 2.x `Rule.visitFile(root)`: `preVisit(root); visit(root); postVisit(root)`, `visit` =
//!   `root.accept(this)`; 1.x `BaseRule.visitFile` wraps the three calls in
//!   `if (visitCondition(root))` (`active && shouldRunOnGivenFile`: greenlight's engine already
//!   decided both, so the default is `true`; an override is evaluated);
//! - `report(finding)`: records it. Suppression (`@Suppress` by id, alias or set) is the engine's
//!   for every finding; do not do it twice;
//! - `Entity.from(e, offset)`: at `e`'s PSI text range start (comments and KDoc bound to it
//!   included) plus `offset`; `Entity.atName(d)` = `from(d.nameIdentifier ?: d, d)`;
//!   `Entity.from(e, sigElement)`; `Entity.atPackageOrFirstDecl(file)`;
//! - `autoCorrect` is false (`AutoCorrectable` is refused; detekt runs without its autocorrect
//!   flag: config probe `CfgAutoCorrect`); `ruleName` (2.x) and `issue` (1.x) are
//!   evaluated, never inferred;
//! - `Config` reads `ConfigNode`; `config(default)` delegates read the property's name as the key,
//!   once per instance; 1.x lists also from a comma-separated string;
//! - 1.x: an empty message reports the issue's description; `KtFile.name` is the absolute path in
//!   1.23.8 and the base name in 2.x.

#![allow(dead_code)]

pub mod analysis;
pub mod ka_names;
mod rows;
mod values;

pub use values::*;

use super::allow::{Host, HostClass, Table};
use super::eval::Interp;
use super::ir::ClassRef;
use super::psi::PsiId;
use super::spec::ApiGen;
use super::value::{HostValue, KStr, Res, Value};
use crate::yaml::Yaml;
use std::any::Any;
use std::cell::RefCell;
use std::sync::Arc;

/// Where a finding is, as the rule's `Entity` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReportAt {
    /// `Entity.from(element, offset)`: the element's PSI start plus `offset` UTF-16 units.
    Element { element: PsiId, offset: u32 },
    /// `Entity.atName(declaration)`: its name identifier, or the declaration without one.
    Name { decl: PsiId },
    /// `Entity.from(element, Location(...))`: an explicit 1-based line and column.
    LineCol { element: PsiId, line: u32, col: u32 },
    /// `Entity.atPackageOrFirstDecl(file)`.
    PackageOrFirstDecl,
}

/// One reported finding of a rule instance on a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reported {
    /// 1.x: the `CodeSmell`'s issue id when it is not the rule's own. `None`: the rule's id.
    pub id: Option<String>,
    pub at: ReportAt,
    /// The element whose signature names the finding in a baseline, when it is not the located
    /// one (`Entity.from(element, elementForSignature)`, `atName`'s declaration).
    pub signature: Option<PsiId>,
    pub message: String,
}

/// A node of the detekt configuration as a rule's `Config` sees it: the effective YAML (project
/// configuration over the module's `config/config.yml` where detekt merges it) and the path to
/// the node (`[set]` in 1.x's `ruleSetConfig`, `[set, rule]` for a rule's own).
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigNode {
    pub root: Arc<Yaml>,
    pub path: Vec<String>,
}

impl ConfigNode {
    /// `Config.empty`.
    pub fn empty() -> ConfigNode {
        ConfigNode { root: Arc::new(Yaml::Null), path: Vec::new() }
    }

    /// The node itself (`None` when the configuration has nothing there).
    pub fn node(&self) -> Option<&Yaml> {
        let mut n: &Yaml = &self.root;
        for k in &self.path {
            n = n.get(k)?;
        }
        Some(n)
    }

    /// `subConfig(key)`.
    pub fn sub(&self, key: &str) -> ConfigNode {
        let mut path = self.path.clone();
        path.push(key.to_string());
        ConfigNode { root: self.root.clone(), path }
    }

    /// The raw value under `key`.
    pub fn get(&self, key: &str) -> Option<&Yaml> {
        self.node()?.get(key)
    }
}

/// The host part of a rule instance: what detekt's `Rule` (2.x) or `Rule` / `BaseRule` (1.x)
/// constructor stores, and the findings `report` adds. Held in `Obj::base`.
pub struct RuleBase {
    pub gen: ApiGen,
    /// 2.x: the rule's own node; 1.x: the rule set's (`ruleSetConfig`).
    pub config: ConfigNode,
    pub description: Option<KStr>,
    pub findings: RefCell<Vec<Reported>>,
}

impl HostValue for RuleBase {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::Rule)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn shared_state(&self, s: &mut dyn crate::rulesrc::value::StateSink) {
        // `report` only appends: the count says whether it changed. (The rule cannot read its
        // findings back: no row reads `findings`.)
        s.mutable_unread();
        s.data(self.findings.borrow().len() as u64);
    }
}

/// The `Config` value a rule is instantiated with (`Interp::instantiate`'s argument): 2.x the
/// rule's own node, 1.x the rule set's.
pub fn config_value(node: ConfigNode) -> Value {
    Value::Host(std::rc::Rc::new(ConfigVal { node }))
}

/// Run a rule instance (`rule`, made by its factory for this file) over the file as detekt's
/// `visitFile` does, and return what it reported: 1.x `if (visitCondition(root)) { preVisit(root);
/// visit(root); postVisit(root) }`, 2.x the three calls alone. The calls go through the instance
/// by name, so a project override runs and the default is the host row (`rows.rs`).
pub fn run_rule(cx: &mut Interp<'_>, rule: &Value) -> Res<Vec<Reported>> {
    run_rule_on(cx, rule)
}

/// `run_rule` over any host (the tests' mock).
pub fn run_rule_on(h: &mut dyn Host, rule: &Value) -> Res<Vec<Reported>> {
    let root = Value::Psi(0);
    if h.gen() == ApiGen::V1 {
        match h.call_member(rule, "visitCondition", std::slice::from_ref(&root))? {
            Value::Bool(true) => {}
            Value::Bool(false) => return Ok(Vec::new()),
            _ => return Err(h.stop(super::spec::Stop::unsupported("visitCondition did not return a Boolean"))),
        }
    }
    for hook in ["preVisit", "visit", "postVisit"] {
        h.call_member(rule, hook, std::slice::from_ref(&root))?;
    }
    match rows::base_of(rule) {
        Some(b) => match b.as_any().downcast_ref::<RuleBase>() {
            Some(rb) => Ok(rb.findings.borrow().clone()),
            None => Err(h.stop(super::spec::Stop::unsupported("a rule instance without its detekt base"))),
        },
        None => Err(h.stop(super::spec::Stop::unsupported("a rule instance without its detekt base"))),
    }
}

/// How many findings a rule instance has reported so far (`None`: not a rule instance).
pub fn findings_len(rule: &Value) -> Option<usize> {
    let b = rows::base_of(rule)?;
    b.as_any().downcast_ref::<RuleBase>().map(|rb| rb.findings.borrow().len())
}

/// Drop the findings a rule instance reported after its first `n` (a withheld node's).
pub fn truncate_findings(rule: &Value, n: usize) {
    if let Some(b) = rows::base_of(rule) {
        if let Some(rb) = b.as_any().downcast_ref::<RuleBase>() {
            rb.findings.borrow_mut().truncate(n);
        }
    }
}

/// The findings a rule instance reported after its first `n`, taken out of it.
pub fn take_findings(rule: &Value, n: usize) -> Vec<Reported> {
    match rows::base_of(rule) {
        Some(b) => match b.as_any().downcast_ref::<RuleBase>() {
            Some(rb) => {
                let mut f = rb.findings.borrow_mut();
                let n = n.min(f.len());
                f.split_off(n)
            }
            None => Vec::new(),
        },
        None => Vec::new(),
    }
}

/// Findings put back after the rule instance's others.
pub fn push_findings(rule: &Value, more: Vec<Reported>) {
    if let Some(b) = rows::base_of(rule) {
        if let Some(rb) = b.as_any().downcast_ref::<RuleBase>() {
            rb.findings.borrow_mut().extend(more);
        }
    }
}

/// Register the API's rows (constructors, members, constants) for both generations
/// (`Source::Detekt`).
pub fn register(t: &mut Table) {
    rows::register(t);
}

#[cfg(test)]
mod shim_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_base_is_a_rule_and_reads_its_config_node() {
        let b = RuleBase { gen: ApiGen::V2, config: ConfigNode::empty(), description: None, findings: RefCell::new(Vec::new()) };
        assert_eq!(b.class(), ClassRef::Host(HostClass::Rule));
        assert!(b.as_any().downcast_ref::<RuleBase>().is_some());
        assert!(b.to_kstring().is_none());
        let y = crate::yaml::parse("team:\n  NoFoo:\n    active: true\n    max: 3\n");
        let n = ConfigNode { root: Arc::new(y), path: vec!["team".into()] }.sub("NoFoo");
        assert_eq!(n.get("max").and_then(|v| v.as_i64()), Some(3));
        assert!(n.sub("missing").node().is_none());
        assert!(ConfigNode::empty().get("x").is_none());
    }
}
